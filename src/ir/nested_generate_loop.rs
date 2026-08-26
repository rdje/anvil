//! `STRUCTURED-EMISSION-EXPANSION-2.1b.1` — post-construction annotation that
//! marks selected `{K{x}}` replication gates for the **two-level** (nested)
//! `generate for` loop emit-projection.
//!
//! The **tenth** richer-structured surface, and the surface
//! `crate::ir::generate_loop` delivered rendered one level deeper: that pass
//! projects a replication to one `generate for`, this one projects it to a
//! `for` inside a `for`. A marked gate is rendered as
//!
//! ```systemverilog
//! genvar <gate>__ngi;
//! genvar <gate>__ngj;
//! generate
//!     for (<gate>__ngi = 0; <gate>__ngi < A; <gate>__ngi = <gate>__ngi + 1) begin : <gate>__ngen
//!         for (<gate>__ngj = 0; <gate>__ngj < B; <gate>__ngj = <gate>__ngj + 1) begin : <gate>__ngen_inner
//!             assign <gate>[<gate>__ngi*(B*LW) + <gate>__ngj*LW +: LW] = <x>;
//!         end
//!     end
//! endgenerate
//! ```
//!
//! instead of the inline `assign <gate> = {K{x}};`. What is new downstream is
//! the **nested generate region**: two genvars, a generate scope inside a
//! generate scope, and the hierarchical block names
//! (`<gate>__ngen[i].<gate>__ngen_inner[j]`) that come with it.
//!
//! # Why it is byte-equivalent
//!
//! The candidate is a `GateOp::Concat` of the `{K{x}}` form — `>= 2` operands
//! that are all the *same* `NodeId`, lane width `LW >= 1`, result width exactly
//! `K*LW` — whose replication count `K` **factors** as `K = A*B` with
//! `A, B >= 2`. Bit-group `g` of the result (bits `[g*LW +: LW]`) is exactly
//! the lane, and writing `g = ngi*B + ngj` enumerates `[0, K)` exactly once as
//! `ngi` runs over `[0, A)` and `ngj` over `[0, B)`. The body's offset
//! `ngi*(B*LW) + ngj*LW` is that same `g*LW`, so the doubly-unrolled loop tiles
//! `[0, K*LW)` with `K` copies of the lane — which is what `{K{x}}` means.
//!
//! Measured, not asserted (`.1b.1`): exhaustive Icarus equivalence against the
//! inline replication for both body shapes — `K=6=2*3` at `LW=2` and
//! `K=12=3*4` at `LW=1` — 4/4 vectors each, 0 mismatches, `$fatal` on any
//! difference; and the emitted text clean on all six tool legs (Verilator 5.046
//! `--lint-only -Wall` at 1800-2012/2017/2023, Yosys 0.64 `synth -noabc` and
//! the ABC mode, Icarus `-g2012`) with zero warning lines.
//!
//! # Why the count is factored rather than read off a nested IR shape
//!
//! `.1a` pinned the candidate as a *replication of a replication* —
//! `{N{{M{x}}}}`, an outer `Concat` whose lane is itself a replication `Concat`
//! — and `.1b.1` **superseded that on measurement**. Two facts decided it,
//! both re-runnable:
//!
//! 1. **The pinned shape is unreachable.** Module-scoped over emitted RTL it is
//!    **0 of 3,789** inline replications — **0 of 595 in the flat lane**, which
//!    is the lane `.1b.2`'s gate must run in. A wider throwaway census (3
//!    construction strategies x 4 configurations x 40 seeds = 480 generator
//!    runs, 86,987 replication gates) found it **6 times**, all 6 in the
//!    hierarchy lane and **0** in 360 flat-lane runs. `.1b.2` owes this surface
//!    a `tool_matrix` gate whose `saw_nested_generate_loop_emit` fact must light
//!    robustly, and a shape that rare cannot carry one.
//! 2. **The pinned rendering adds a warning the default emission does not
//!    have.** Reading the *innermost* lane makes the outer gate stop referencing
//!    the inner `{M{x}}` wire altogether, and if the outer was its only consumer
//!    the emitted module carries a driven-but-unread wire:
//!    `%Warning-UNUSEDSIGNAL: Signal is not used: 'concat_inner'` under Verilator
//!    5.046 `-Wall`. **Said precisely, because `.1b.1` first overstated it**
//!    (`0105` Corrections 2 and 3): the repository's *shipped* acceptance adapter
//!    is `verilator --lint-only` with **no** `-Wall`, and it **accepts** that
//!    shape, so this is a nonzero `-Wall` **ON-vs-OFF delta** — this lane's own
//!    defect criterion — and **not** a downstream rejection. It was demonstrated
//!    on a **hand-written** carrier and never observed in ANVIL output, the shape
//!    being absent there; the stranding itself is structural, whether a given
//!    inner wire keeps another consumer is not.
//!
//! Factoring `K` produces the **same construct**, identical up to the genvar and
//! block-label identifiers (`.1a` wrote `__gi`/`__gj`, the emitter writes
//! `__ngi`/`__ngj`) — the surface is a
//! re-rendering, so what matters is the RTL shape, not which IR shape it was
//! recognised from — while inheriting the abundant single-level candidate pool:
//! **~40 % of all replication gates** have a composite `K >= 4`, in every
//! strategy and every lane, flat included. It also removes the hazard outright
//! rather than guarding it: the body reads the lane `x`, exactly as the
//! single-level surface does, so no wire loses its last consumer and no census
//! is needed. `{N{{M{x}}}}` is still covered whenever `N` factors, by the same
//! rule as any other replication. Decision `0105`.
//!
//! **Rules-first, never generate-then-filter.** The loop re-expresses a
//! replication that is already valid in the flat emission; selection happens
//! here at construction time. There is nothing to check-and-discard.
//!
//! **Non-rolling annotation, rolled at the call site like every other knob.**
//! The per-gate decision is a seeded `gen_bool(prob)` here (reproducible; never
//! `thread_rng`). The generator guards the call on
//! `Config::nested_generate_loop_emit_prob > 0.0`, so the default (`0.0`) draws
//! nothing from the RNG and marks nothing => byte-identical stream + output. The
//! annotation is an emitter-surface marker only: the flat IR body, validators,
//! CSE keys and `canonical_module_signature` are all untouched. Mirrors
//! `crate::ir::generate_loop::annotate_generate_loop_gates`.
//!
//! **Mutually exclusive with all nine sibling projections.** This pass runs
//! **last** of the ten, so every sibling mark is visible and excluded here (the
//! established "later pass excludes earlier marks" ordering). The exclusion is
//! emphatically **not** vacuous, and one arm of it is load-bearing rather than
//! defensive: this surface's candidate set is exactly
//! `crate::ir::generate_loop`'s **intersected with** "composite `K`", so the
//! two surfaces compete for one pool and only the ordering keeps a gate from
//! being claimed twice.

use crate::ir::{Module, Node, NodeId};
use rand::Rng;

/// The **balanced** factor pair of `k`, or `None` if `k` has none.
///
/// `Some((a, b))` => `a * b == k`, `a >= 2`, `b >= a`, and `a` is the largest
/// divisor of `k` that is at most `sqrt(k)` — so the nesting is as square as
/// `k` allows (`4 -> 2*2`, `6 -> 2*3`, `8 -> 2*4`, `12 -> 3*4`, `16 -> 4*4`).
/// `None` for `k < 4` and for every prime `k`, which is exactly the set with no
/// two-level rendering.
///
/// Balanced rather than "smallest prime factor first" so the two loop bounds
/// stay of comparable size instead of degenerating towards `2 x (k/2)`; the
/// choice is arbitrary in correctness terms and **fixed** here so that a given
/// `(seed, knobs)` renders one canonical text.
fn balanced_factors(k: usize) -> Option<(usize, usize)> {
    if k < 4 {
        return None;
    }
    // Largest `a` with `a*a <= k`, then walk down to the first divisor. At most
    // sqrt(k) iterations.
    let mut a = 2usize;
    while (a + 1) * (a + 1) <= k {
        a += 1;
    }
    while a >= 2 {
        if k.is_multiple_of(a) {
            return Some((a, k / a));
        }
        a -= 1;
    }
    None
}

/// The two-level rendering of the gate at `id`, or `None`.
///
/// `Some((lane, a, b))` => the gate is a `{K{lane}}` replication with `K = a*b`
/// and `a, b >= 2`, so the renderer can compute the `LW`-wide tiling from
/// `lane`'s own width. The replication shape itself is
/// [`crate::ir::generate_loop::gate_qualifies`] — reused, never re-implemented
/// (`feedback_full_factorization`) — so the two surfaces cannot drift apart on
/// what a replication *is*; this one adds only the factorability rule.
///
/// Structure only: the sibling-mark exclusions live in [`gate_qualifies`],
/// because the emitter re-checks *this* function defensively and must not
/// depend on marks.
pub(crate) fn nested_factors(
    m: &Module,
    id: NodeId,
    node: &Node,
) -> Option<(NodeId, usize, usize)> {
    if !crate::ir::generate_loop::gate_qualifies(m, id, node) {
        return None;
    }
    let Node::Gate { operands, .. } = node else {
        return None;
    };
    let (a, b) = balanced_factors(operands.len())?;
    Some((*operands.first()?, a, b))
}

/// True iff the gate at `id` qualifies for the two-level `generate for`
/// projection: the [`nested_factors`] shape, and not already claimed by any of
/// the nine sibling emit-projections.
fn gate_qualifies(m: &Module, id: NodeId, node: &Node) -> bool {
    if nested_factors(m, id, node).is_none() {
        return false;
    }
    // Sibling-projection exclusion. `function_emit` and `soft_union` are already
    // excluded by `generate_loop::gate_qualifies`; the rest are named here. None
    // is vacuous — a replication `Concat` is an admissible candidate for every
    // single-gate projection — and `generate_loop_gates` is the load-bearing
    // one, since that surface shares this one's whole candidate pool.
    if m.generate_loop_gates.contains(&id)
        || m.task_emit_gates.contains(&id)
        || m.mux_if_gates.contains(&id)
        || m.case_mux_if_gates.contains(&id)
        || m.casez_mux_if_gates.contains(&id)
    {
        return false;
    }
    if m.multi_output_task_groups.contains_key(&id)
        || m.multi_output_task_groups
            .values()
            .flatten()
            .any(|&x| x == id)
    {
        return false;
    }
    if m.cone_function_gates.contains_key(&id)
        || m.cone_function_gates.values().flatten().any(|&x| x == id)
    {
        return false;
    }
    true
}

/// Mark qualifying `{K{x}}` replication gates with a factorable `K` for the
/// two-level `generate for` emit-projection by rolling `prob` per qualifying
/// gate on the seeded generator RNG. Returns the number newly marked. Callers
/// must gate on `prob > 0.0` so the default path is byte-identical (draws
/// nothing). Single-call per module (mirrors the `generate_loop` call-site
/// roll). Must run **after** every sibling projection so their marks are
/// visible and excluded here.
pub fn annotate_nested_generate_loop_gates(
    m: &mut Module,
    steering: &crate::config::SteeringConfig,
    rng: &mut impl Rng,
    prob: f64,
) -> usize {
    // Scope: leave Phase 5 parameterized modules out (their emitted widths are
    // symbolic). Mirrors every sibling pass's scoping.
    if m.param_env.is_some() {
        return 0;
    }
    let p = prob.clamp(0.0, 1.0);
    // Collect candidates first so the immutable scan over `m.nodes` does not
    // overlap the mutable insert into `m.nested_generate_loop_gates`.
    let candidates: Vec<NodeId> = m
        .nodes
        .iter()
        .enumerate()
        .filter(|(i, n)| gate_qualifies(m, *i as NodeId, n))
        .map(|(i, _)| i as NodeId)
        .collect();
    let mut marked = 0usize;
    for id in candidates {
        if crate::ir::knob_roll::roll_knob_into(
            &mut m.knob_rolls,
            steering,
            rng,
            crate::ir::KnobId::NestedGenerateLoopEmitProb,
            p,
        ) && m.nested_generate_loop_gates.insert(id)
        {
            marked += 1;
        }
    }
    marked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{DepSet, Direction, GateOp, Module, Node, Port};
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    fn rng() -> ChaCha8Rng {
        ChaCha8Rng::seed_from_u64(0)
    }

    /// `y = {k{lane}}` over an `lw`-bit input — node 1 is the replication gate.
    fn module_replication(k: usize, lw: u32) -> Module {
        let mut m = Module {
            name: "ngl".into(),
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "lane".into(),
            width: lw,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y".into(),
            width: k as u32 * lw,
            dir: Direction::Out,
        });
        m.nodes.push(Node::PrimaryInput { port: 0, width: lw }); // id 0
        m.nodes.push(Node::Gate {
            op: GateOp::Concat,
            operands: vec![0; k],
            width: k as u32 * lw,
            deps: DepSet::from_port(0),
        }); // id 1
        m.drives.push((1, 1));
        m
    }

    /// The factorisation is the balanced pair, and it is `None` for exactly the
    /// counts with no two-level rendering: `k < 4` and every prime.
    #[test]
    fn balanced_factors_is_the_square_pair_and_none_for_primes() {
        for (k, want) in [
            (4, Some((2, 2))),
            (6, Some((2, 3))),
            (8, Some((2, 4))),
            (9, Some((3, 3))),
            (10, Some((2, 5))),
            (12, Some((3, 4))),
            (16, Some((4, 4))),
            (24, Some((4, 6))),
            (36, Some((6, 6))),
        ] {
            assert_eq!(balanced_factors(k), want, "k = {k}");
        }
        for k in [0, 1, 2, 3, 5, 7, 11, 13, 17, 19, 23] {
            assert_eq!(balanced_factors(k), None, "k = {k} has no A*B, A,B >= 2");
        }
        // Total over a range: whenever it answers, the pair multiplies back and
        // is ordered; whenever it declines, no such pair exists.
        for k in 0..200usize {
            match balanced_factors(k) {
                Some((a, b)) => {
                    assert_eq!(a * b, k, "k = {k}");
                    assert!(a >= 2 && b >= a, "k = {k} gave ({a}, {b})");
                }
                None => assert!(
                    !(2..k).any(|a| k.is_multiple_of(a) && k / a >= 2),
                    "k = {k} has a factor pair but was declined"
                ),
            }
        }
    }

    /// **The byte-equivalence proof, read off the tiling rather than the text.**
    /// The emitted body writes bits `[ngi*(B*LW) + ngj*LW +: LW]` for every
    /// `(ngi, ngj)` in `[0, A) x [0, B)`. That is behaviour-preserving iff those
    /// groups partition `[0, K*LW)` exactly — each bit written exactly once and
    /// none left undriven — because every group is written with the *same* lane,
    /// which is precisely what `{K{x}}` means.
    #[test]
    fn the_two_level_tiling_covers_every_bit_exactly_once() {
        for k in 4..64usize {
            let Some((a, b)) = balanced_factors(k) else {
                continue;
            };
            for lw in 1..6u32 {
                let total = k * lw as usize;
                let mut written = vec![0u32; total];
                for ngi in 0..a {
                    for ngj in 0..b {
                        let base = ngi * (b * lw as usize) + ngj * lw as usize;
                        for count in written.iter_mut().skip(base).take(lw as usize) {
                            *count += 1;
                        }
                    }
                }
                assert!(
                    written.iter().all(|c| *c == 1),
                    "k = {k} ({a}*{b}), lw = {lw}: the loop does not tile [0, {total}) exactly \
                     — counts {written:?}"
                );
            }
        }
    }

    #[test]
    fn prob_one_marks_a_composite_count_replication() {
        let mut m = module_replication(6, 2);
        let marked =
            annotate_nested_generate_loop_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(marked, 1);
        assert!(m.nested_generate_loop_gates.contains(&1));
    }

    #[test]
    fn prob_zero_marks_nothing_byte_identical() {
        let mut m = module_replication(6, 2);
        let marked =
            annotate_nested_generate_loop_gates(&mut m, &Default::default(), &mut rng(), 0.0);
        assert_eq!(marked, 0);
        assert!(m.nested_generate_loop_gates.is_empty());
    }

    /// A **prime** replication count has no two-level rendering, so the gate is
    /// simply not a candidate — the one rule this surface adds to the
    /// single-level one's shape.
    #[test]
    fn prime_count_replication_does_not_qualify() {
        for k in [2usize, 3, 5, 7] {
            let mut m = module_replication(k, 2);
            let marked =
                annotate_nested_generate_loop_gates(&mut m, &Default::default(), &mut rng(), 1.0);
            assert_eq!(marked, 0, "k = {k} is prime and has no A*B");
        }
    }

    #[test]
    fn non_replication_concat_does_not_qualify() {
        // `{a, b, c, d}` — four distinct operands, not a replication of a lane.
        let mut m = Module {
            name: "cc".into(),
            ..Module::default()
        };
        for id in 0..4u32 {
            m.inputs.push(Port {
                id,
                name: format!("i{id}"),
                width: 1,
                dir: Direction::In,
            });
            m.nodes.push(Node::PrimaryInput { port: id, width: 1 });
        }
        m.nodes.push(Node::Gate {
            op: GateOp::Concat,
            operands: vec![0, 1, 2, 3],
            width: 4,
            deps: DepSet::new(),
        }); // id 4
        let marked =
            annotate_nested_generate_loop_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(marked, 0);
    }

    /// A `Concat` whose declared width is not `K*LW` is not a clean tiling —
    /// excluded by the shared `generate_loop::gate_qualifies`, so the two
    /// surfaces cannot disagree about what a replication is.
    #[test]
    fn mismatched_result_width_replication_does_not_qualify() {
        let mut m = module_replication(4, 8);
        let Node::Gate { width, .. } = &mut m.nodes[1] else {
            unreachable!()
        };
        *width = 30; // must be 32
        let marked =
            annotate_nested_generate_loop_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(marked, 0);
    }

    /// **The exclusion proof: all nine sibling projections.** A gate already
    /// claimed by any of them is never also nested-generate-emitted — the pass
    /// runs last precisely so every one of these sets is populated by the time
    /// it reads them. `generate_loop` is the load-bearing arm (it shares this
    /// surface's whole candidate pool); the rest are real too, since a
    /// replication `Concat` is admissible to every single-gate projection.
    #[test]
    fn every_sibling_mark_excludes_the_gate() {
        type Claim = (&'static str, fn(&mut Module));
        let claims: Vec<Claim> = vec![
            ("function_emit", |m| {
                m.function_emit_gates.insert(1);
            }),
            ("generate_loop", |m| {
                m.generate_loop_gates.insert(1);
            }),
            ("task_emit", |m| {
                m.task_emit_gates.insert(1);
            }),
            ("soft_union", |m| {
                m.soft_union_slice_gates.insert(1);
            }),
            ("mux_if", |m| {
                m.mux_if_gates.insert(1);
            }),
            ("case_mux_if", |m| {
                m.case_mux_if_gates.insert(1);
            }),
            ("casez_mux_if", |m| {
                m.casez_mux_if_gates.insert(1);
            }),
            ("multi_output_task (leader)", |m| {
                m.multi_output_task_groups.insert(1, vec![7]);
            }),
            ("multi_output_task (partner)", |m| {
                m.multi_output_task_groups.insert(7, vec![1]);
            }),
            ("cone_function (root)", |m| {
                m.cone_function_gates.insert(1, vec![7]);
            }),
            ("cone_function (interior)", |m| {
                m.cone_function_gates.insert(7, vec![1]);
            }),
        ];
        for (who, claim) in claims {
            let mut m = module_replication(6, 2);
            claim(&mut m);
            let marked =
                annotate_nested_generate_loop_gates(&mut m, &Default::default(), &mut rng(), 1.0);
            assert_eq!(marked, 0, "a gate claimed by {who} must not be re-claimed");
            assert!(m.nested_generate_loop_gates.is_empty(), "{who}");
        }
    }

    #[test]
    fn param_env_module_is_skipped() {
        use crate::ir::ParamEnv;
        let mut m = module_replication(6, 2);
        m.param_env = Some(ParamEnv {
            name: "W".into(),
            min: 2,
            max: 8,
            design_value: 4,
        });
        let marked =
            annotate_nested_generate_loop_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(marked, 0, "parameterized modules are out of scope");
    }

    #[test]
    fn marking_leaves_identity_and_node_count_untouched() {
        let mut m = module_replication(6, 2);
        let nodes_before = m.nodes.len();
        let sig_before = crate::metrics::canonical_module_signature(&m);
        annotate_nested_generate_loop_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(m.nodes.len(), nodes_before, "no new IR node");
        assert_eq!(
            crate::metrics::canonical_module_signature(&m),
            sig_before,
            "identity is unaffected by the emitter-surface mark"
        );
    }

    /// The end-to-end emit proof for a **1-bit lane**: a marked replication
    /// renders the two-level loop with the bare-index body, and the default
    /// (unmarked) emission is the plain inline `{K{x}}` assign — so the
    /// projection is opt-in and byte-identical by default.
    #[test]
    fn marked_gate_emits_two_level_loop_unmarked_is_inline() {
        use crate::emit::to_sv;

        let base = to_sv(&module_replication(12, 1));
        assert!(
            !base.contains("generate"),
            "default-off emission has no generate block:\n{base}"
        );
        assert!(
            base.contains("assign concat_0 = {12{lane}};"),
            "default-off emission is the inline replication assign:\n{base}"
        );

        let mut marked = module_replication(12, 1);
        marked.nested_generate_loop_gates.insert(1);
        let out = to_sv(&marked);
        assert!(
            out.contains("genvar concat_0__ngi;") && out.contains("genvar concat_0__ngj;"),
            "a marked gate declares BOTH genvars:\n{out}"
        );
        // 12 = 3*4, the balanced pair.
        assert!(
            out.contains(
                "for (concat_0__ngi = 0; concat_0__ngi < 3; concat_0__ngi = concat_0__ngi + 1) begin : concat_0__ngen"
            ),
            "the outer loop spans A:\n{out}"
        );
        assert!(
            out.contains(
                "for (concat_0__ngj = 0; concat_0__ngj < 4; concat_0__ngj = concat_0__ngj + 1) begin : concat_0__ngen_inner"
            ),
            "the inner loop spans B, nested inside the outer:\n{out}"
        );
        assert!(
            out.contains("assign concat_0[concat_0__ngi*4 + concat_0__ngj] = lane;"),
            "a 1-bit lane uses the bare-index body with stride B:\n{out}"
        );
        assert!(
            !out.contains("+:"),
            "a 1-bit lane never uses a part-select body:\n{out}"
        );
        assert!(
            out.contains("endgenerate"),
            "the generate region is closed:\n{out}"
        );
        assert!(
            !out.contains("assign concat_0 = {12{lane}};"),
            "the inline replication assign is suppressed:\n{out}"
        );
        assert!(
            out.contains("assign y = concat_0;"),
            "the output drive is unchanged:\n{out}"
        );
    }

    /// The wider-lane emit proof: `LW > 1` renders the indexed part-select body
    /// `[ngi*(B*LW) + ngj*LW +: LW]`, following the single-level surface's own
    /// convention (decision `0015`) rather than inventing a second one.
    #[test]
    fn marked_wide_lane_gate_emits_part_select_body() {
        use crate::emit::to_sv;
        let mut marked = module_replication(6, 4); // 6 = 2*3, LW = 4
        marked.nested_generate_loop_gates.insert(1);
        let out = to_sv(&marked);
        assert!(
            out.contains(
                "for (concat_0__ngi = 0; concat_0__ngi < 2; concat_0__ngi = concat_0__ngi + 1) begin : concat_0__ngen"
            ),
            "6 factors as 2*3:\n{out}"
        );
        assert!(
            out.contains(
                "for (concat_0__ngj = 0; concat_0__ngj < 3; concat_0__ngj = concat_0__ngj + 1) begin : concat_0__ngen_inner"
            ),
            "6 factors as 2*3:\n{out}"
        );
        assert!(
            out.contains(
                "assign concat_0[concat_0__ngi*12 + concat_0__ngj*4 +: 4] = lane;"
            ),
            "the wider lane drives each 4-bit group via a part-select with outer stride B*LW = 12:\n{out}"
        );
        assert!(
            !out.contains("assign concat_0 = {6{lane}};"),
            "the inline replication assign is suppressed:\n{out}"
        );
    }

    /// A **prime**-count replication that somehow carries a stale marker is
    /// rendered inline rather than as a malformed loop — the emitter re-checks
    /// the pass's own predicate defensively.
    #[test]
    fn stale_marker_on_an_unfactorable_gate_falls_back_to_inline() {
        use crate::emit::to_sv;
        let mut m = module_replication(5, 2); // 5 is prime
        m.nested_generate_loop_gates.insert(1);
        let out = to_sv(&m);
        assert!(
            !out.contains("__ngen"),
            "no nested generate block for an unfactorable count:\n{out}"
        );
        assert!(
            out.contains("assign concat_0 = {5{lane}};"),
            "the inline replication assign survives:\n{out}"
        );
    }
}
