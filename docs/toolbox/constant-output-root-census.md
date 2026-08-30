# `scripts/constant_output_root_census.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md)
Part 1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a module output driven by a constant literal** — the artifact-level consequence of the
stale signal pool, and a defect in a **default-on** repair whose failure is otherwise
invisible.

`gen::module::repair_constant_output_roots` exists so that *"output roots remain functions
of primary inputs and/or leaf endpoints rather than collapsing to trivial constants after
the late proof-cleanup passes"*. When it works, no emitted output is driven by a literal.
It replaces such a root with `gen::cone::pick_terminal_dep_bearing`, whose guarantee —
*"structurally cannot return a `Node::Constant`"* — is implemented by a filter over
**`SignalPool` entries**, not over nodes. `ir::compact::fold_proven_gates` rewrites a
provably-exact gate into a `Node::Constant` **in place**, keeping the `NodeId`, so the pool
entry still records the `DepSet` the node had *before*. The repair can therefore be handed
the very thing it is repairing.

## Why it reads the artifact and not the generator

The defect was first seen with a temporary `eprintln!` inside the repair, then reverted —
leaving a published number with **no producer**, the failure `0122` §(D) and
`CLAIM_VERIFICATION.md` leg 3 both name. The consequence is externally visible (a drive
root that is a `Node::Constant` emits as `assign o_N = <literal>;`), so the headline figure
needs no probe, is re-derivable by anyone with the binary, and cannot go stale against a
refactor of the generator's internals. Where a probe genuinely is the only route — the
per-call exposure, and the index modes below — the census **owns** the mutation and reverts
it, so the number stays re-runnable rather than evaporating with the session that took it.

## Measured `2026-08-30`, 200 modules one per seed, default knobs

**Three denominators, because they are three different facts and the smallest one is the
most flattering** — `.1`'s acceptance warned against reusing `2 of 200 seeds` as a rate:

| unit | figure | |
| --- | --- | --- |
| per **repair call** | **2 of 28** | 7.1 % — the exposure, across 27 of 200 modules where the repair fires at all |
| per **output port** | **2 of 513** | 0.39 % — the artifact-level rate |
| per **module** | **2 of 200** | 1.0 % — seeds 3 and 38 |

```
seed  3: assign o_2 = 8'h0;
seed 38: assign o_1 = 2'h0;
```

## Attribution — measured, and one candidate cleared

Two questions, and each is answered by a configuration rather than by reading. **The
output-port denominator holds at 513 in every arm**, so a moved population cannot be
mistaken for a result.

| configuration | constant-driven ports |
| --- | --- |
| baseline (as shipped) | **2** — seeds 3, 38 |
| only `fold_proven_gates` active | **2** — the identical two |
| only `flatten_posthoc_associative_gates` active | **0** |
| both disabled | **0** |
| the pool filter reading the **node** | **0** |

**The post-construction writer is `fold_proven_gates`, alone.** `compact.rs` has **two**
production in-place constant rewrites, and the second — `flatten_posthoc_associative_gates`'
`Xor` all-cancel case — is **not a cause** here. Found by *reading* the source after the
tree had been registered naming one writer, and cleared by *measuring*. The sweep is
**leave-one-active**, not disable-one: with two candidates *"disabling either changes
nothing"* is consistent with one cause and with two (`0122` §(D)).

**The reader-side remedy re-derives at `2 → 0 of 513`**, ruled in at
[`0125`](../decisions/0125-a-guarantee-is-a-property-of-the-node-not-of-the-index-that-answers-for-it.md)
and implemented by `.3`. The mutation covers **tier 1 only**: tier 2, the width-adapter
fallback, filters its *source* entry with the same predicate, so extending the fix there is
a **new** claim rather than an extension of this zero.

## The index itself — `--guarantee-exposure` / `--attribute-construction` (`.2`)

Everything above measures a **consequence**; the guarantee is a claim about the **pool**,
which a call-site probe cannot answer — a helper nothing calls reports a comfortable zero
whatever the pool holds. These modes read the index before any cleanup pass and again where
the repair reads it, with the reader beside them on one build and one sweep. A
**contaminated** entry names a `Node::Constant` under a non-empty `DepSet`.

| 200 modules | measured |
| --- | --- |
| index as **construction** left it | **4** of 298,975 entries, 4 of 200 modules |
| index where the **repair** reads it | **6,782** of 298,975, **182 of 200** modules |
| reader, all sites / the repair / construction | **2 of 28** / 2 of 28 / **0 of 0** |
| construction writer, `intern_gate` short-circuits | `fold_constants` **6 of 77,762**; `apply_peephole` 0 of 61,956; `flatten_associative` 0 of 21 |

**The `4` falsifies the fact `.1` handed `.2` to start from** — *"during construction no
node has been rewritten in place"* — and its writer is **not an in-place rewrite**, so the
set derived from `compact.rs` (row `S9`) could not contain it: `intern_gate` returns the id
of a node it did **not** create, and the caller's `if is_new { pool.add(…, deps) }` records
the asked-for gate's `DepSet` against a `Node::Constant`. The `6` **upper-bounds** the `4`
and claims no more. A broadly wrong index (2.3 % of entries, 91 % of modules) with a barely
wrong artifact (0.39 % of ports), because almost nothing reads it: the construction-time
call sites are in `gen::cone::build_graph_first` (**zero callers**) or behind
`dynamic_decision_operand_prob`, default `0.0`. Ruled at
[`0125`](../decisions/0125-a-guarantee-is-a-property-of-the-node-not-of-the-index-that-answers-for-it.md).

## The readers that are actually exposed

| site | exposed? | why |
| --- | --- | --- |
| `repair_constant_output_roots` | **yes**, default-on | inside `finalize`, after the cleanup passes — this census's subject |
| `repair_static_fold_decision_operands` | no, since `UNUSED-BITS-OF-SIGNAL.4a1a1` | routed through `pick_terminal_dep_bearing_post_construction`, which reads the node |
| `repair_profiled_input_coverage`, `enforce_planned_interface_profile` | no | reach the pool only via `thread_profiled_input_into_output`, which uses `cone::node_deps` and otherwise only **adds** entries |
| the `pick_terminal_dep_bearing` calls in `hierarchy.rs` / `cone/` | **low, not none** | they run during construction — `.2` measured **0 of 0** such calls at default knobs, but the construction index is not clean either (4 of 298,975) |

## Floors

- **The floor is the parse, not the hit count.** Every declared output port must match a
  driver; an output with no `assign` this census can find is a hard failure (exit `2`),
  whatever the hit count says. `0` under a verified-complete parse is a result; `0` under an
  unverified parse is a broken harness. A header with no output ports is a floor too.
- Every probe floors when it prints **nothing** — a silent probe and a zero are the same
  output and opposite facts — and `--guarantee-exposure` also floors on an empty pool (no
  denominator) or non-nested counts (the subtraction would be meaningless).
- `--self-test` is **15 rows**. `S9`/`S14` derive the writer sets from `compact.rs` and
  `intern_gate`, so an attribution over a stale set fails here rather than in the report —
  `S14` **caught a fourth short-circuit the first candidate set missed**, excluded *by its
  return value* (a literal `false` for `is_new`, and every `pool.add` is guarded by
  `if is_new`) rather than overlooked. `S7`/`S8b`/`S10`/`S11` assert every mutation has a
  verbatim target, so nothing hits `negative_control.sh`'s exit-9 *matched nothing* class;
  `S11` also requires the guarantee anchor to be **unique**, since a wrapper landing on the
  post-construction sibling would measure a function that reads the node by construction.
  `S12`/`S13` assert the two pool probe points are distinct and that the pre-cleanup one
  precedes `fold_proven_gates`, which would otherwise attribute that pass's writes to
  construction with the number looking the same either way.
- **A stalled run is a floor, not a wait.** Every binary invocation carries a deadline;
  measured during `.2`, an `anvil` run sat for minutes in `_dyld_start` at zero CPU, which
  from outside is indistinguishable from a slow corpus.

## Honest limits

- **NOT a gate.** It shells out to a release binary; `--attribute*`, `--call-rate` and
  `--guarantee-exposure` also mutate a tracked file and rebuild. The exit code is instrument
  health, never compliance — check `git status` after a run.
- **The corpus is one leaf module per seed at default knobs.** Hierarchical designs run the
  same `finalize_generated_module`, so the exposure is present there too and **unmeasured**.
- **`2 of 28` is a rate over calls that FIRED**, not over modules — the repair fires at all
  in only 27 of 200 — so the per-call and per-module rates describe different populations
  and neither converts into the other.
- **It measures one consequence.** A stale entry handed to a *different* caller would
  produce a different artifact defect this census would not see; the exposure table above
  bounds that, and is a reading of the source rather than a measurement.

## Invocation

```bash
python3 scripts/constant_output_root_census.py --self-test        # 15 rows, no binary needed
cargo build --release
python3 scripts/constant_output_root_census.py                    # the artifact-level census
python3 scripts/constant_output_root_census.py --attribute-writers # leave-one-active
python3 scripts/constant_output_root_census.py --attribute         # the reader-side remedy
python3 scripts/constant_output_root_census.py --call-rate         # the per-call exposure
python3 scripts/constant_output_root_census.py --guarantee-exposure      # the index + reader
python3 scripts/constant_output_root_census.py --attribute-construction  # its writer
```
