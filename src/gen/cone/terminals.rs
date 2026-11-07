//! Terminal & signal-pool selection + gate-shape policy
//! (`CONE-DECOMPOSITION.5`).
//!
//! How a recursion point picks an *existing* signal (or a width-adapted
//! one) instead of growing the graph: `pick_terminal` and its dep-bearing
//! variant, the dup-capped data pickers, the `make_width_adapter`
//! width-coercion helper, `try_share` for DAG reuse, the `pick_gate` /
//! structured-gate / operand-width policy, the anti-collapse guards, and
//! the `node_deps` accessor. `pick_terminal_dep_bearing`,
//! `make_width_adapter`, and `node_deps` are used by `src/gen/module.rs`
//! and `src/gen/hierarchy.rs` via the cone-root re-export, so they are
//! `pub(crate)`. Extracted verbatim from `cone.rs`; behaviour is unchanged.

use super::{ceil_log2, roll_knob};
use crate::config::Config;
use crate::gen::pool::{PoolEntry, SignalPool};
use crate::gen::Generator;
use crate::ir::{DepSet, GateOp, KnobId, Module, Node, NodeId};
use rand::Rng;
use tracing::{instrument, trace, warn};

#[instrument(level = "trace", skip(g, m, pool))]
pub(crate) fn pick_terminal(
    g: &mut Generator,
    m: &mut Module,
    pool: &mut SignalPool,
    width: u32,
    exclude: Option<NodeId>,
) -> NodeId {
    let not_excluded = |e: &&crate::gen::pool::PoolEntry| Some(e.node) != exclude;

    let with_deps: Vec<_> = pool
        .of_width(width)
        .filter(not_excluded)
        .filter(|e| !e.deps.is_empty())
        .map(|e| e.node)
        .collect();
    let any_match: Vec<_> = pool
        .of_width(width)
        .filter(not_excluded)
        .map(|e| e.node)
        .collect();

    if !with_deps.is_empty() || !any_match.is_empty() {
        if roll_knob(g, m, KnobId::TerminalReuseProb, g.cfg.terminal_reuse_prob) {
            let (tier, candidates) = if !with_deps.is_empty() {
                (1, &with_deps)
            } else {
                (2, &any_match)
            };
            let idx = g.rng.gen_range(0..candidates.len());
            let node = candidates[idx];
            if tier == 1 {
                trace!(tier, node, "pick_terminal: dep-bearing pool entry");
            } else {
                trace!(tier, node, "pick_terminal: any matching-width pool entry");
            }
            return node;
        }
        trace!(
            tier = 2,
            width,
            "pick_terminal: terminal_reuse_prob missed; emit fresh constant"
        );
        return emit_terminal_constant(g, m, pool, width);
    }

    let source: Option<(NodeId, u32, DepSet)> = pool
        .iter()
        .filter(not_excluded)
        .filter(|e| !e.deps.is_empty())
        .max_by_key(|e| e.width)
        .map(|e| (e.node, e.width, e.deps.clone()));
    if let Some((src_node, src_width, src_deps)) = source {
        if roll_knob(g, m, KnobId::ConstantProb, g.cfg.constant_prob) {
            trace!(
                tier = 3,
                width,
                "pick_terminal: constant_prob fired; emit fresh constant"
            );
            return emit_terminal_constant(g, m, pool, width);
        }
        trace!(
            tier = 3,
            src_node,
            src_width,
            target_width = width,
            "pick_terminal: width-adapter fallback"
        );
        return make_width_adapter(m, pool, src_node, src_width, src_deps, width);
    }

    warn!(
        tier = 4,
        width, "⚠️ pick_terminal: fresh-constant fallback (no reusable source)"
    );
    emit_terminal_constant(g, m, pool, width)
}

pub(crate) fn emit_terminal_constant(
    g: &mut Generator,
    m: &mut Module,
    pool: &mut SignalPool,
    width: u32,
) -> NodeId {
    let value = if width >= 128 {
        0
    } else {
        g.rng.gen::<u128>() & ((1u128 << width) - 1)
    };
    let (node_id, is_new) = m.intern_constant(width, value);
    if is_new {
        pool.add(node_id, width, DepSet::new());
    }
    node_id
}

/// Pick `count` data signals of the given `width` for the arms of an
/// N-to-1 mux, honoring `m.mux_arm_duplication_rate`. At each pick,
/// if the candidate would duplicate a signal already picked for this
/// mux, it is kept with probability `mux_arm_duplication_rate` and
/// rejected (re-pick) otherwise. Rate 0.0 → every arm distinct;
/// rate 1.0 → no constraint. Bounded retry budget (8 tries) — after
/// exhaustion the candidate is accepted, to avoid pathological
/// re-pick loops when the pool is too small to satisfy uniqueness.
pub(crate) fn pick_datas_with_dup_cap(
    g: &mut Generator,
    m: &mut Module,
    pool: &mut SignalPool,
    width: u32,
    count: usize,
    exclude: Option<NodeId>,
) -> Vec<NodeId> {
    use std::collections::HashSet;
    let rate = m.mux_arm_duplication_rate.clamp(0.0, 1.0);
    let mut picked: HashSet<NodeId> = HashSet::new();
    let mut arms: Vec<NodeId> = Vec::with_capacity(count);
    for _ in 0..count {
        let mut candidate = pick_terminal(g, m, pool, width, exclude);
        let mut tries = 0u32;
        while picked.contains(&candidate) && !g.rng.gen_bool(rate) && tries < 8 {
            candidate = pick_terminal(g, m, pool, width, exclude);
            tries += 1;
        }
        picked.insert(candidate);
        arms.push(candidate);
    }
    arms
}

/// Pick `count` operator-gate operand signals honouring
/// `m.operand_duplication_rate`. Mirrors `pick_datas_with_dup_cap`
/// but reads the operand-duplication knob instead of the mux-arm
/// knob. At rate 0.0 (default) retries duplicates up to 8 tries;
/// at rate 1.0 accepts duplicates freely.
pub(crate) fn pick_signals_with_dup_rate(
    g: &mut Generator,
    m: &mut Module,
    pool: &mut SignalPool,
    width: u32,
    count: usize,
    exclude: Option<NodeId>,
) -> Vec<NodeId> {
    use std::collections::HashSet;
    let rate = m.operand_duplication_rate.clamp(0.0, 1.0);
    let mut picked: HashSet<NodeId> = HashSet::new();
    let mut arms: Vec<NodeId> = Vec::with_capacity(count);
    for _ in 0..count {
        let mut candidate = pick_terminal(g, m, pool, width, exclude);
        let mut tries = 0u32;
        while picked.contains(&candidate) && !g.rng.gen_bool(rate) && tries < 8 {
            candidate = pick_terminal(g, m, pool, width, exclude);
            tries += 1;
        }
        picked.insert(candidate);
        arms.push(candidate);
    }
    arms
}

/// **The** admissibility test behind Rule 20's dep-bearing guarantee — one
/// predicate, read off the **node**, shared by every picker and every pre-check
/// guard that decides whether a picker will find one (decision
/// [`0125`](../../../docs/decisions/0125-a-guarantee-is-a-property-of-the-node-not-of-the-index-that-answers-for-it.md)).
///
/// **Why the recorded `DepSet` is not enough on its own.** `SignalPool` stores a
/// *copy* of each node's `DepSet` taken when the node was added, so
/// `!e.deps.is_empty()` is a statement about the **index**, not about the node.
/// Two writers falsify it, and neither is reachable from the other's file:
///
/// * `ir::compact::fold_proven_gates` rewrites a provably-exact gate into a
///   `Node::Constant` **in place** — same `NodeId`, stale record — after
///   construction is over.
/// * `ir::intern::Module::intern_gate` may return the id of a node it did **not**
///   create; the caller's `if is_new { pool.add(id, width, deps) }` then files the
///   *asked-for* gate's `DepSet` against a `Node::Constant`, **during**
///   construction.
///
/// Measured `2026-08-30` over 200 modules, one per seed, at default knobs: the
/// index named a `Node::Constant` under a non-empty `DepSet` on **4 of 298,975**
/// entries as construction left it and **6,782 of 298,975** where
/// `finalize_generated_module`'s repairs read it. Adding the variant check makes
/// the answer a property of the node, so no writer has to remember anything.
///
/// **Who deliberately does not call this.** `pick_terminal` and `try_share` read
/// the same possibly-stale field and promise nothing a stale record can break —
/// `pick_terminal` may return a constant from its own tier 2 or mint one at tier 4,
/// so a stale entry degrades a *preference*; `try_share` runs during construction
/// and its caller falls back to recursion. `0125` names both, so their absence here
/// is a decision rather than an oversight.
pub(crate) fn is_dep_bearing_source(m: &Module, e: &PoolEntry) -> bool {
    !e.deps.is_empty() && !matches!(m.nodes[e.node as usize], Node::Constant { .. })
}

/// Whether `pool` holds any entry [`pick_terminal_dep_bearing`] would admit.
///
/// This is the **guard** form of [`is_dep_bearing_source`], and it exists so a
/// pre-check cannot drift away from the picker it guards. `src/gen/hierarchy.rs`
/// asks this question before eleven of the picker's call sites; if a guard tested
/// the index while the picker tested the node, the guard could pass where the
/// picker finds nothing — turning a silent defect into the panic below, which is
/// strictly worse than the defect (`0125`, *"the picker's `panic!` and the guards
/// must agree with it"*).
pub(crate) fn pool_has_dep_bearing_source(
    m: &Module,
    pool: &SignalPool,
    exclude: Option<NodeId>,
) -> bool {
    pool.iter()
        .any(|e| Some(e.node) != exclude && is_dep_bearing_source(m, e))
}

/// Strict variant of `pick_terminal`: guaranteed to return a
/// dep-bearing node (transitively driven by a primary input or flop Q).
/// Use at positions where a constant source would make the surrounding
/// logic fold at elaboration time — mux selects, priority-encoder
/// request bits, LHS of the constant-comparand comparison, value
/// operand of the constant-shift-amount motif. See Rule 20 in
/// `book/src/structural-rules.md`.
///
/// Tiers (subset of `pick_terminal`):
/// 1. Random dep-bearing matching-width pool entry.
/// 2. Width-adapter from the widest dep-bearing pool entry of any
///    width.
///
/// **Both tiers admit through [`is_dep_bearing_source`], which reads the node.**
/// The guarantee used to be *"a `Constant`'s `DepSet` is empty, so it structurally
/// cannot return one"* — a claim about the pool's recorded copy, false wherever a
/// node had been rewritten under it (`POOL-INDEX-STALENESS`, decision `0125`).
/// Tier 2 is covered as well as tier 1 and that is not belt-and-braces: it filters
/// the *source* entry with the same predicate and would otherwise adapt **from** a
/// literal, minting a gate whose recorded deps are non-empty.
///
/// **Filtering the candidate is not sufficient, and the returned node is therefore
/// checked** (`POOL-INDEX-STALENESS.4`). Tier 2 interns through
/// [`make_width_adapter`], and `intern_gate` can return the id of a node it did not
/// create in **four** ways, not three. Three are folds and none of them can turn a
/// `Slice` / multi-operand `Concat` over a non-constant source into a constant:
/// `flatten_associative` and `fold_constants` return `None` for those ops outright,
/// and `apply_peephole`'s `Slice` / `Concat` branches each require a
/// `Node::Constant` operand — its full-width-`Slice` and single-operand-`Concat`
/// identities being unreachable for the shapes this adapter builds. **The fourth is
/// the AST-cap dedup table, and it is not excluded by any of that.**
/// `gate_instances` maps `(op, operands, width)` to a `NodeId`;
/// `ir::compact::fold_proven_gates` rewrites a node to `Node::Constant` **in place**
/// without touching that table, and `rebuild_instance_tables` runs inside
/// `compact_node_ids`, *after* the repairs. At the default `max_ast_instances = 1`
/// the dedup path is the **common** case, so a `Slice` key can resolve to a node
/// that is now a constant — this module's own stale-index class, one level down.
///
/// Measured `2026-08-31`, both tiers, both lanes: **0 of 7,671** calls returned a
/// `Node::Constant` (flat default knobs, 200 seeds — 21 tier 1 + 7 tier 2;
/// `deep-hierarchy`, 120 seeds — 3,866 + 3,777). That is evidence, not exclusion,
/// which is why the assertion below exists rather than a sentence claiming it
/// cannot happen.
///
/// Panics if the pool contains no admissible entry at all. Since
/// primary inputs are always added to the pool with non-empty deps and are never
/// rewritten in place, this is unreachable in normal generator flow.
#[instrument(level = "trace", skip(g, m, pool))]
pub(crate) fn pick_terminal_dep_bearing(
    g: &mut Generator,
    m: &mut Module,
    pool: &mut SignalPool,
    width: u32,
    exclude: Option<NodeId>,
) -> NodeId {
    let not_excluded = |e: &&PoolEntry| Some(e.node) != exclude;

    if let Some(node) = pick_pool_entry_of_width(g, pool, width, |e| {
        not_excluded(&e) && is_dep_bearing_source(m, e)
    }) {
        return node;
    }

    let source: Option<(NodeId, u32, DepSet)> = pool
        .iter()
        .filter(not_excluded)
        .filter(|e| is_dep_bearing_source(m, e))
        .max_by_key(|e| e.width)
        .map(|e| (e.node, e.width, e.deps.clone()));
    if let Some((src_node, src_width, src_deps)) = source {
        let adapted = make_width_adapter(m, pool, src_node, src_width, src_deps, width);
        // The guarantee is enforced where it is PROMISED — on the node this function
        // returns — so every caller inherits it instead of the one caller whose
        // repair happens to carry a floor. That is decision `0125`'s own argument for
        // option (i), applied to the exit rather than to the candidate set, and it
        // subsumes `repair_constant_output_roots`' result-side assertion rather than
        // duplicating it. Live in release for the reason `0125` option (vi) is: every
        // gate, census and corpus run builds `--release`, which is exactly where a
        // `debug_assert!` would be absent.
        assert!(
            !matches!(m.nodes[adapted as usize], Node::Constant { .. }),
            "pick_terminal_dep_bearing: the width adapter for {width} bits resolved to \
             a Node::Constant; intern_gate's AST-cap dedup returned a node that a \
             cleanup pass had rewritten in place (POOL-INDEX-STALENESS.4)"
        );
        return adapted;
    }

    panic!(
        "pick_terminal_dep_bearing: pool has no dep-bearing entry; \
         generator invariant violated (primary inputs should always \
         be present in the pool with non-empty deps)"
    );
}

/// A dep-bearing terminal of `width` that `admissible` also accepts, or `None` if the pool
/// holds nothing that can become one.
///
/// [`pick_terminal_dep_bearing`] filters on dependencies, and a gate can have those and still
/// hold one value, so a repair that needs something else says what it needs. Same selection
/// and same adapter as that function: only the candidates differ, and the widest admissible
/// source is tried narrowing first, since an adapter over a live source can still be constant
/// when it keeps only bits a mask cleared.
pub(crate) fn pick_terminal_dep_bearing_where(
    g: &mut Generator,
    m: &mut Module,
    pool: &mut SignalPool,
    width: u32,
    admissible: impl Fn(&Module, NodeId) -> bool,
) -> Option<NodeId> {
    let snapshot: &Module = m;
    if let Some(node) = pick_pool_entry_of_width(g, pool, width, |e| {
        is_dep_bearing_source(snapshot, e) && admissible(snapshot, e.node)
    }) {
        return Some(node);
    }
    let mut sources: Vec<(NodeId, u32, DepSet)> = pool
        .iter()
        .filter(|e| is_dep_bearing_source(m, e) && admissible(m, e.node))
        .map(|e| (e.node, e.width, e.deps.clone()))
        .collect();
    sources.sort_by_key(|(_, source_width, _)| std::cmp::Reverse(*source_width));
    for (source, source_width, deps) in sources {
        let adapted = make_width_adapter(m, pool, source, source_width, deps, width);
        if !matches!(m.nodes[adapted as usize], Node::Constant { .. }) && admissible(m, adapted) {
            return Some(adapted);
        }
    }
    None
}

/// The uniform pick both dep-bearing selectors make over the pool's
/// matching-width entries. Factored so the *selection* is one implementation and
/// only **admissibility** differs between them — the construction-time caller and
/// the post-construction one below disagree about which entries are admissible,
/// never about how one is chosen.
fn pick_pool_entry_of_width(
    g: &mut Generator,
    pool: &SignalPool,
    width: u32,
    admissible: impl Fn(&PoolEntry) -> bool,
) -> Option<NodeId> {
    let candidates: Vec<NodeId> = pool
        .of_width(width)
        .filter(|e| admissible(e))
        .map(|e| e.node)
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let idx = g.rng.gen_range(0..candidates.len());
    Some(candidates[idx])
}

/// The post-construction sibling of [`pick_terminal_dep_bearing`], for
/// `gen::module::repair_static_fold_decision_operands`
/// (`UNUSED-BITS-OF-SIGNAL.4a1a1`, decision `0124`).
///
/// **Two of the construction-time helper's guarantees lapsed once
/// `finalize_generated_module`'s cleanup passes had run, and both were properties
/// of the POOL rather than of the pick.** The first is now closed for **both**
/// entry points; the second is still this one's alone, and is why it remains a
/// separate function rather than a flag on the other.
///
/// 1. **CLOSED at `POOL-INDEX-STALENESS.3` — the stale index is no longer anyone's
///    admissibility test.** `!deps.is_empty()` was a statement about the pool's
///    recorded copy: `ir::compact::fold_proven_gates` rewrites a provably-exact
///    gate into a `Node::Constant` **in place** — same `NodeId` — and the entry
///    keeps its old, non-empty `DepSet`. Measured `2026-08-30` at seed 5, default
///    knobs: 4 of 10 repairs here were handed a node that had become a
///    `Node::Constant`, which left the gate folded — the exact defect the repair
///    exists to remove. Both this function and [`pick_terminal_dep_bearing`] now
///    admit through the one [`is_dep_bearing_source`] predicate, which reads the
///    node; decision `0125` ruled that *"what (i) removes is the need for a second
///    entry point to answer the dep-bearing question"*.
/// 2. **A pick can close a combinational loop — still this function's own.** At the builders the gate does not
///    exist yet; here the pool holds gates that *read* the gate being repaired, and
///    taking one as its operand closes a cycle — which `ir::validate` does not
///    catch, since it checks operand ids are in range and asserts nothing about
///    order or acyclicity.
///
/// **Exposure (2) is closed by taking only a LEAF ENDPOINT — a node with no
/// operands at all**, so its transitive fan-in is empty and it cannot reach
/// anything, let alone the gate. That is stronger than it needs to be, and
/// deliberately so: the obvious cheaper guard — *"take any node with a smaller
/// `NodeId`"* — rests on `operand_id < gate_id`, which
/// `ir::compact::compact_node_ids` **states as an IR invariant and which the tree
/// does not satisfy.** Measured `2026-08-30` at seed 1, default knobs, knob **off**:
/// gate 665 (`And`) reads operand 823. The false claim has its own owner,
/// `IR-NODE-ORDER-CLAIM`; this function does not rely on it.
///
/// **It never mints a node**, which is a third difference rather than an omission:
/// `make_width_adapter` appends a fresh gate, and a *gate* is not a leaf endpoint.
/// It returns `None` instead, and the caller then tries
/// [`pick_existing_source_below_gate`] before reporting a skip.
///
/// The shipped sibling repair beside the caller, `repair_constant_output_roots`,
/// had exposure (1) too and is **default-on** — it installed a `Node::Constant`
/// as a drive root on 2 of 513 output ports, which is precisely the defect it
/// exists to repair. Fixed at `POOL-INDEX-STALENESS.3` by the shared predicate
/// below, in the slice that accepted the resulting snapshot change.
#[instrument(level = "trace", skip(g, m, pool))]
pub(crate) fn pick_terminal_dep_bearing_post_construction(
    g: &mut Generator,
    m: &Module,
    pool: &SignalPool,
    width: u32,
) -> Option<NodeId> {
    pick_pool_entry_of_width(g, pool, width, |e| {
        is_dep_bearing_source(m, e) && is_acyclic_leaf_endpoint(&m.nodes[e.node as usize])
    })
}

/// A source for a selectable `Slice` that its unread bits will not make dead
/// (`UNUSED-BITS-OF-SIGNAL.2a`, decision `0131`).
///
/// `pick_slice_gate` makes every selectable slice a strict subset of its source, and a
/// fresh source has that slice as its only reader, so Verilator reports its other bits
/// as unused. A signal some other gate reads whole has no unread bits at all. So this
/// offers a dep-bearing pool entry wide enough for `hi` that a non-`Slice` reader already
/// holds, and `None` sends the caller back to building a source as before.
///
/// **The knob is rolled only when a candidate exists**, so its attempt count is the
/// opportunity count and its fires are the slices that took one, which is how a run
/// reads whether this did anything. At the default `0.0` it returns before the scan, so
/// neither the RNG stream nor any emitted byte moves.
pub(crate) fn pick_slice_read_source(
    g: &mut Generator,
    m: &mut Module,
    pool: &SignalPool,
    hi: u32,
    exclude: Option<NodeId>,
) -> Option<NodeId> {
    if g.cfg.slice_read_source_prob <= 0.0 {
        return None;
    }
    let read = read_by_a_non_slice(m);
    let candidates: Vec<NodeId> = pool
        .iter()
        .filter(|e| e.width > hi && Some(e.node) != exclude)
        .filter(|e| is_dep_bearing_source(m, e) && read[e.node as usize])
        .map(|e| e.node)
        .collect();
    if candidates.is_empty() {
        return None;
    }
    if !g.roll_knob(m, KnobId::SliceReadSourceProb, g.cfg.slice_read_source_prob) {
        return None;
    }
    Some(candidates[g.rng.gen_range(0..candidates.len())])
}

/// Per node, whether something other than a `Slice` already reads it: a non-`Slice`
/// gate's operand, a flop's `D`, an output drive or a child-instance input.
fn read_by_a_non_slice(m: &Module) -> Vec<bool> {
    let mut read = vec![false; m.nodes.len()];
    for node in &m.nodes {
        if let Node::Gate { op, operands, .. } = node {
            if !matches!(op, GateOp::Slice { .. }) {
                for &operand in operands {
                    read[operand as usize] = true;
                }
            }
        }
    }
    for flop in &m.flops {
        if let Some(d) = flop.d {
            read[d as usize] = true;
        }
    }
    for (_, root) in &m.drives {
        read[*root as usize] = true;
    }
    for instance in &m.instances {
        for (_, node) in &instance.inputs {
            read[*node as usize] = true;
        }
    }
    read
}

/// The fallback for [`pick_terminal_dep_bearing_post_construction`], for a decision
/// operand width no leaf endpoint has (`UNUSED-BITS-OF-SIGNAL.4a3b1`). A comb-only
/// module's only leaves are its primary inputs, so a selector width none of them has
/// used to leave the structured gate folded, and the repair reported a skip.
///
/// It takes an **existing** gate, under two conditions. The id must be below `gate`, so
/// the replacement does not become a non-constant operand that outranks its reader,
/// which is the one thing `Metrics::compute`'s forward walk cannot survive (decision
/// `0127`). And walking its fan-in must not reach `gate`. Given the first condition the
/// second is implied by the order property, but that property is tested over sampled
/// seeds and not proved, and a false negative here would close a combinational loop,
/// so the walk asks the graph directly.
///
/// It still never mints a node: an adapter appended now would outrank `gate`.
#[instrument(level = "trace", skip(g, m, pool))]
pub(crate) fn pick_existing_source_below_gate(
    g: &mut Generator,
    m: &Module,
    pool: &SignalPool,
    width: u32,
    gate: NodeId,
) -> Option<NodeId> {
    pick_pool_entry_of_width(g, pool, width, |e| {
        is_dep_bearing_source(m, e) && e.node < gate && !fan_in_reaches(m, e.node, gate)
    })
}

/// Whether `from`'s combinational fan-in reaches `target`, by walking gate operands.
/// Every other node kind ends the walk: a flop's `Q` is a clock-edge boundary and the
/// rest have no operands.
fn fan_in_reaches(m: &Module, from: NodeId, target: NodeId) -> bool {
    let mut stack = vec![from];
    let mut seen = vec![false; m.nodes.len()];
    while let Some(id) = stack.pop() {
        if id == target {
            return true;
        }
        if std::mem::replace(&mut seen[id as usize], true) {
            continue;
        }
        if let Node::Gate { operands, .. } = &m.nodes[id as usize] {
            stack.extend(operands.iter().copied());
        }
    }
    false
}

/// A node with **no operands**: its transitive fan-in is empty, so substituting it
/// into any gate's operand list cannot close a combinational loop, whatever the
/// rest of the graph looks like.
///
/// `Node::Constant` is deliberately **not** in this set even though it has no
/// operands either — a constant decision operand is the defect the caller exists to
/// remove, so admitting one would make the repair a no-op.
fn is_acyclic_leaf_endpoint(node: &Node) -> bool {
    match node {
        Node::PrimaryInput { .. }
        | Node::FlopQ { .. }
        | Node::MemRead { .. }
        | Node::FsmOut { .. }
        | Node::InstanceOutput { .. } => true,
        Node::Constant { .. } | Node::Gate { .. } => false,
    }
}

/// Build a Slice or replicating Concat (+ Slice) that adapts a source
/// signal of width `src_width` to `target_width`, propagating deps.
pub(crate) fn make_width_adapter(
    m: &mut Module,
    pool: &mut SignalPool,
    src_node: NodeId,
    src_width: u32,
    src_deps: DepSet,
    target_width: u32,
) -> NodeId {
    if src_width == target_width {
        return src_node;
    }
    if src_width > target_width {
        let (node_id, is_new) = m.intern_gate(
            GateOp::Slice {
                hi: target_width - 1,
                lo: 0,
            },
            vec![src_node],
            target_width,
            src_deps.clone(),
        );
        if is_new {
            pool.add(node_id, target_width, src_deps);
        }
        return node_id;
    }

    // Expand to the exact target width instead of materialising a
    // wider replicated Concat and slicing it back down. The old
    // shape was semantically fine, but it left dead high bits in the
    // intermediate Concat (`{src, src, ...}[target-1:0]`), which
    // downstream linters quite reasonably flagged as unused.
    let full_copies = target_width / src_width;
    let remainder = target_width % src_width;
    let mut operands: Vec<NodeId> =
        Vec::with_capacity(full_copies as usize + usize::from(remainder > 0));
    if remainder > 0 {
        let (slice_id, slice_is_new) = m.intern_gate(
            GateOp::Slice {
                hi: remainder - 1,
                lo: 0,
            },
            vec![src_node],
            remainder,
            src_deps.clone(),
        );
        if slice_is_new {
            pool.add(slice_id, remainder, src_deps.clone());
        }
        operands.push(slice_id);
    }
    operands.extend(vec![src_node; full_copies as usize]);
    let (concat_id, concat_is_new) =
        m.intern_gate(GateOp::Concat, operands, target_width, src_deps.clone());
    if concat_is_new {
        pool.add(concat_id, target_width, src_deps);
    }
    concat_id
}

pub(crate) fn pick_gate(g: &mut Generator, target_width: u32) -> GateOp {
    use GateOp::*;
    #[derive(Clone, Copy)]
    enum GateBucket {
        Bitwise,
        Arith,
        Structured,
        Compare,
        Reduce,
        Shift,
    }

    let bitwise: &[GateOp] = &[And, Or, Xor, Not];
    let arith: &[GateOp] = &[Add, Sub, Mul];

    let w = &g.cfg;
    let buckets: [(u32, GateBucket); 6] = [
        (w.gate_bitwise_weight, GateBucket::Bitwise),
        (w.gate_arith_weight, GateBucket::Arith),
        (w.gate_struct_weight, GateBucket::Structured),
        (w.gate_compare_weight, GateBucket::Compare),
        (w.gate_reduce_weight, GateBucket::Reduce),
        (w.gate_shift_weight, GateBucket::Shift),
    ];
    let bucket_live = |bucket: GateBucket| match bucket {
        GateBucket::Bitwise | GateBucket::Arith | GateBucket::Structured => true,
        GateBucket::Compare | GateBucket::Reduce => target_width == 1,
        GateBucket::Shift => target_width > 1,
    };
    let total: u32 = buckets
        .iter()
        .filter(|(_, bucket)| bucket_live(*bucket))
        .map(|(wt, _)| *wt)
        .sum();
    if total == 0 {
        return And;
    }
    let mut pick = g.rng.gen_range(0..total);
    for (wt, bucket) in buckets.iter() {
        if !bucket_live(*bucket) {
            continue;
        }
        if pick < *wt {
            return match bucket {
                GateBucket::Bitwise => bitwise[g.rng.gen_range(0..bitwise.len())],
                GateBucket::Arith => arith[g.rng.gen_range(0..arith.len())],
                GateBucket::Structured => pick_structured_gate(g, target_width),
                GateBucket::Compare => match g.rng.gen_range(0..6) {
                    0 => Eq,
                    1 => Neq,
                    2 => Lt,
                    3 => Gt,
                    4 => Le,
                    _ => Ge,
                },
                GateBucket::Reduce => match g.rng.gen_range(0..3) {
                    0 => RedAnd,
                    1 => RedOr,
                    _ => RedXor,
                },
                GateBucket::Shift => {
                    if g.rng.gen_bool(0.5) {
                        Shl
                    } else {
                        Shr
                    }
                }
            };
        }
        pick -= *wt;
    }
    And
}

pub(crate) fn pick_structured_gate(g: &mut Generator, target_width: u32) -> GateOp {
    // Keep the selectable Slice/Concat surfaces explicitly
    // non-degenerate: selectable Slice must not be a full-width
    // identity, and selectable Concat must have >= 2 operands.
    if target_width >= 2 {
        match g.rng.gen_range(0..3) {
            0 => GateOp::Mux,
            1 => pick_slice_gate(g, target_width),
            _ => GateOp::Concat,
        }
    } else {
        match g.rng.gen_range(0..2) {
            0 => GateOp::Mux,
            _ => pick_slice_gate(g, target_width),
        }
    }
}

pub(crate) fn pick_slice_gate(g: &mut Generator, target_width: u32) -> GateOp {
    debug_assert!(target_width >= 1);
    let lo: u32 = g.rng.gen_range(0..=3);
    let hi = lo
        .checked_add(target_width - 1)
        .expect("slice hi must fit in u32");
    GateOp::Slice { hi, lo }
}

pub(crate) fn pick_concat_operand_widths(out_w: u32, cfg: &Config, rng: &mut impl Rng) -> Vec<u32> {
    debug_assert!(out_w >= 2);
    let max_parts = cfg.max_gate_arity.max(2).min(out_w);
    let n_parts = rng.gen_range(2..=max_parts);
    let mut remaining = out_w;
    let mut widths = Vec::with_capacity(n_parts as usize);
    for idx in 0..(n_parts - 1) {
        let min_remaining_after = n_parts - idx - 1;
        let max_this = remaining - min_remaining_after;
        let w = rng.gen_range(1..=max_this);
        widths.push(w);
        remaining -= w;
    }
    widths.push(remaining);
    widths
}

pub(crate) fn input_widths_for(
    op: GateOp,
    out_w: u32,
    cfg: &Config,
    rng: &mut impl Rng,
) -> Vec<u32> {
    use GateOp::*;
    match op {
        // N-arity associative operators: And/Or/Xor/Add/Mul. N picked from
        // [min_gate_arity, max_gate_arity]; all operands width == out_w.
        // N = 2 recovers the classic binary gate.
        //
        // Sub is NOT associative — (a - b) - c ≠ a - (b - c). It stays
        // strictly 2-arity. Chains like `a - b - c` can still arise in
        // emitted output because multiple 2-arity Sub gates cascade, but
        // the IR represents each subtraction as its own binary node.
        And | Or | Xor | Add | Mul => {
            let n = rng.gen_range(cfg.min_gate_arity..=cfg.max_gate_arity);
            vec![out_w; n as usize]
        }
        Sub => vec![out_w, out_w],
        Not => vec![out_w],
        Mux => vec![1, out_w, out_w],
        CaseMux => {
            let min_arms = cfg.min_mux_arms.max(2);
            let max_arms = cfg.max_mux_arms.max(min_arms);
            let n = rng.gen_range(min_arms..=max_arms);
            let mut widths = Vec::with_capacity(n as usize + 1);
            widths.push(ceil_log2(n));
            widths.extend(std::iter::repeat_n(out_w, n as usize));
            widths
        }
        CasezMux => {
            let min_arms = cfg.min_mux_arms.max(2);
            let max_arms = cfg.max_mux_arms.max(min_arms);
            let n = rng.gen_range(min_arms..=max_arms);
            let sel_w = ceil_log2(n) + 1;
            let mut widths = Vec::with_capacity(1 + n as usize * 3);
            widths.push(sel_w);
            for _ in 0..n {
                widths.push(sel_w);
                widths.push(sel_w);
                widths.push(out_w);
            }
            widths
        }
        ForFold {
            trip_count,
            chunk_width,
            ..
        } => vec![trip_count.saturating_mul(chunk_width)],
        Eq | Neq | Lt | Gt | Le | Ge => {
            let w = rng.gen_range(1..=8);
            vec![w, w]
        }
        RedAnd | RedOr | RedXor => {
            let w = rng.gen_range(2..=8);
            vec![w]
        }
        Shl | Shr => vec![out_w, 8],
        Slice { hi, .. } => vec![hi.saturating_add(2)],
        Concat => {
            if out_w >= 2 {
                pick_concat_operand_widths(out_w, cfg, rng)
            } else {
                vec![out_w]
            }
        }
    }
}

pub(crate) fn violates_anti_collapse(op: GateOp, operands: &[NodeId], m: &Module) -> bool {
    use crate::config::FactorizationLevel;
    use GateOp::*;
    // Operand-uniqueness checks (And/Or/Xor and conditionally
    // Add/Mul) are gated on `factorization_level >= OperandUnique`.
    // At level `cse` / `none` we do NOT reject operand duplicates —
    // the user has opted out of that layer. The 2-operand
    // algebraic-degeneracy cases (Sub / Eq / Neq) are base Rule 8
    // and fire regardless of the level (they'd break correctness
    // otherwise). Mux is gated on `mux_arm_duplication_rate` as
    // before.
    let operand_unique_enabled =
        m.effective_factorization_level() >= FactorizationLevel::OperandUnique;
    match op {
        And | Or | Xor if operand_unique_enabled => has_duplicate_operand(operands),
        Add | Mul if operand_unique_enabled && m.operand_duplication_rate < 1.0 => {
            has_duplicate_operand(operands)
        }
        Sub if operands.len() == 2 => operands[0] == operands[1],
        Eq | Neq if operands.len() == 2 => operands[0] == operands[1],
        Mux if operands.len() == 3 && m.mux_arm_duplication_rate < 1.0 => {
            operands[1] == operands[2]
        }
        _ => false,
    }
}

/// True iff any `NodeId` appears more than once in `operands`.
/// O(N²) in operand count — acceptable because N is bounded by
/// `cfg.max_gate_arity` (typically ≤ 8).
pub(crate) fn has_duplicate_operand(operands: &[NodeId]) -> bool {
    for i in 0..operands.len() {
        for j in (i + 1)..operands.len() {
            if operands[i] == operands[j] {
                return true;
            }
        }
    }
    false
}

/// DAG-sharing operand picker. Returns an existing pool entry of the
/// requested width with non-empty deps, honoring the `exclude` filter.
/// None if no shareable candidate exists — the caller falls back to
/// normal recursion.
pub(crate) fn try_share(
    g: &mut Generator,
    pool: &SignalPool,
    width: u32,
    exclude: Option<NodeId>,
) -> Option<NodeId> {
    let candidates: Vec<NodeId> = pool
        .of_width(width)
        .filter(|e| Some(e.node) != exclude)
        .filter(|e| !e.deps.is_empty())
        .map(|e| e.node)
        .collect();
    if candidates.is_empty() {
        None
    } else {
        let idx = g.rng.gen_range(0..candidates.len());
        Some(candidates[idx])
    }
}

pub(crate) fn node_deps(m: &Module, id: NodeId) -> DepSet {
    match &m.nodes[id as usize] {
        Node::PrimaryInput { port, .. } => DepSet::from_port(*port),
        Node::Constant { .. } => DepSet::new(),
        Node::FlopQ { flop, .. } => DepSet::from_flop_virtual(*flop),
        Node::MemRead { mem, .. } => DepSet::from_mem_virtual(*mem),
        Node::FsmOut { fsm, .. } => DepSet::from_fsm_virtual(*fsm),
        Node::InstanceOutput { instance, port, .. } => {
            DepSet::from_instance_output_virtual(*instance, *port)
        }
        Node::Gate { deps, .. } => deps.clone(),
    }
}
