# `scripts/constant_output_root_census.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md)
Part 1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a module output driven by a constant literal** — the artifact-level consequence of the
stale signal pool, and a defect in a **default-on** repair whose failure is otherwise
invisible.
`gen::module::repair_constant_output_roots` exists so output roots stay functions of primary
inputs or leaf endpoints rather than collapsing to literals after the late proof-cleanup
passes. It replaces such a root through `gen::cone::pick_terminal_dep_bearing`, whose
guarantee was a filter over **`SignalPool` entries** rather than over nodes — and
`fold_proven_gates` rewrites a gate to `Node::Constant` **in place**, keeping the `NodeId`,
so the entry records what the node *used to be*. The repair was handed the very thing it
repairs. Mechanism in full:
[`0125`](../decisions/0125-a-guarantee-is-a-property-of-the-node-not-of-the-index-that-answers-for-it.md). **It follows names since `TRUST-HARDENING.36`:** `assign o_0 = case_mux_0;` with `assign case_mux_0 = 28'hbbd81a3;` is the same defect, which reads 3 of 512 ports over 200 seeds before that fix and 0 after. The figures below predate it.

## Why it reads the artifact and not the generator
The defect was first seen with a temporary `eprintln!` that was then reverted, leaving a
published number with **no producer** — the failure `0122` §(D) and `CLAIM_VERIFICATION.md`
leg 3 both name. The consequence is externally visible (a `Node::Constant` drive root emits
as `assign o_N = <literal>;`), so the headline needs no probe. Where a probe *is* the only
route, the census **owns** the mutation and reverts it, so the number stays re-runnable.

## Measured `2026-08-30`, 200 modules one per seed, default knobs
**Three denominators, three different facts, and the smallest one flatters** — `.1`'s
acceptance warned against reusing `2 of 200 seeds` as a rate:

| unit | figure | |
| --- | --- | --- |
| per **repair call** | **2 of 28** | 7.1 % — the exposure, across 27 of 200 modules where the repair fires |
| per **output port** | **2 of 513** | 0.39 % — `seed 3: o_2 = 8'h0;` · `seed 38: o_1 = 2'h0;` |
| per **module** | **2 of 200** | 1.0 % — seeds 3 and 38 |

## Attribution — measured, and one candidate cleared
Each question is answered by a configuration rather than by reading. **The output-port
denominator holds at 513 in every arm**, so a moved population cannot be mistaken for a
result.

| configuration | constant-driven ports |
| --- | --- |
| the tree as it shipped **before** `POOL-INDEX-STALENESS.3` | **2** — seeds 3, 38 |
| only `fold_proven_gates` active | **2** — the identical two |
| only `flatten_posthoc_associative_gates` active | **0** |
| both disabled | **0** |
| **baseline today**, `.3` landed | **0** of 513, in 0 of 200 modules |
| `--attribute` — the whole treatment removed | **2** — seeds 3, 38, `assign o_2 = 8'h0;` and `assign o_1 = 2'h0;` |

**The post-construction writer is `fold_proven_gates`, alone.** `compact.rs` has **two**
in-place constant rewrites; the second — `flatten_posthoc_associative_gates`' `Xor`
all-cancel case — is **not a cause**, found by *reading* and cleared by *measuring*. The
sweep is **leave-one-active**: with two candidates *"disabling either changes nothing"* is
consistent with one cause and with two (`0122` §(D)).

**The arm INVERTED when `.3` landed, because applying a landed repair is not an
experiment.** `--attribute` now **removes** the treatment — `DOCTRINE_ENFORCEMENT.md` §9's
*delete the subject and re-run it* — and the identical two ports return. It takes out
**two** subjects, forced rather than thorough: `0125` adopted (i) *with* (vi), and with only
the predicate gone the floor fires and the generator aborts, leaving nothing to count. So
`--floor-fires` is its own arm; it fired at **seed 3 in a `--release` build**, settling the
`debug_assert!` question by observation.

**Tier 2 was a new claim, and FILTERING THE CANDIDATE TURNED OUT NOT TO BE ENOUGH.** `.3`
covered both tiers and argued tier 2 could not mint a constant, from the three fold paths in
`intern_gate`. There is a **fourth** — the AST-cap dedup table, the common path at the
default `max_ast_instances = 1`, which `fold_proven_gates`' in-place rewrite does not
maintain. `.4` enforces the guarantee at the picker's **exit** instead, and `--tier-split`
measures it: **0 of 7,671** (flat `21 + 7 = 28`; `deep-hierarchy` `3,866 + 3,777 = 7,643`,
of which **7,533 construction-time**). **Its floor is a reconciliation** — the tiers must
account for every repair call — and that is the only reason a first run reporting
`tier 1 = 0`, from an anchor that also matched `pick_terminal`'s byte-identical tier-3 line,
was caught rather than published. **The INDEX is deliberately unchanged and still stale** —
4 and 6,782 of 298,975 — because what was wrong was never the index.

## The index itself — `--guarantee-exposure` / `--attribute-construction` (`.2`)
Everything above measures a **consequence**; the guarantee is a claim about the **pool**,
which a call-site probe cannot answer — a helper nothing calls reports a comfortable zero
whatever the pool holds. These modes read the index before any cleanup pass and again where
the repair reads it, with the reader beside them. A **contaminated** entry names a
`Node::Constant` under a non-empty `DepSet`.

| 200 modules | measured |
| --- | --- |
| index as **construction** left it | **4** of 298,975 entries, 4 of 200 modules |
| index where the **repair** reads it | **6,782** of 298,975, **182 of 200** modules |
| reader, all sites / the repair / construction | **2 of 28** / 2 of 28 / **0 of 0** — **now 0 of 28**, re-derived `2026-08-31` on the landed tree, the denominator holding at 28 |
| construction writer, `intern_gate` short-circuits | `fold_constants` **6 of 77,762**; `apply_peephole` 0 of 61,956; `flatten_associative` 0 of 21 |

**The `4` falsifies the fact `.1` handed `.2` to start from** — *"during construction no
node has been rewritten in place"* — and its writer is **not an in-place rewrite**, so the
set derived from `compact.rs` (row `S9`) could not contain it: `intern_gate` returns the id
of a node it did **not** create, and the caller's `if is_new { pool.add(…, deps) }` records
the asked-for gate's `DepSet` against a `Node::Constant`. The `6` **upper-bounds** the `4`
and claims no more. A broadly wrong index (2.3 % of entries, 91 % of modules) with a barely
wrong artifact (0.39 % of ports), because almost nothing reads it. Ruled at
[`0125`](../decisions/0125-a-guarantee-is-a-property-of-the-node-not-of-the-index-that-answers-for-it.md).

## The readers that were exposed — all closed at `.3`
| site | was exposed? | now |
| --- | --- | --- |
| `repair_constant_output_roots` | **yes**, default-on — this census's subject | admits through `cone::is_dep_bearing_source`, and asserts its own result |
| `repair_static_fold_decision_operands` | no, since `UNUSED-BITS-OF-SIGNAL.4a1a1` | same predicate, plus its own acyclic-leaf-endpoint requirement |
| `repair_profiled_input_coverage`, `enforce_planned_interface_profile` | no | unchanged — they reach the pool only via `cone::node_deps`, and otherwise only **add** entries |
| the `pick_terminal_dep_bearing` calls in `hierarchy.rs` / `cone/` | **low, not none** — `0 of 0` such calls at default knobs, but the construction index is not clean either (4 of 298,975) | same predicate at both tiers, and at all eleven `hierarchy.rs` pre-check guards |

## Floors
- **The floor is the parse, not the hit count.** Every declared output port must match a
  driver; an output with no `assign` this census can find is a hard failure (exit `2`),
  whatever the hit count says. `0` under a verified-complete parse is a result; `0` under an
  unverified parse is a broken harness. A header with no output ports is a floor too.
- Every probe floors when it prints **nothing** — a silent probe and a zero are the same
  output and opposite facts — and `--guarantee-exposure` also floors on an empty pool (no
  denominator) or non-nested counts (the subtraction would be meaningless).
- `--self-test` is **18 rows**. `S15` is the *one predicate, not two* floor: a surviving
  `deps.is_empty()` guard in `src/gen/hierarchy.rs` is a pre-check that disagrees with the
  picker it guards, converting a silent defect into the picker's `panic!`. `S16` requires
  the result floor to be a hard `assert!`, since every run here is `--release`; `S17` holds
  the second mutation target, so the two-subject attribution cannot half-apply.
  `S9`/`S14` derive the writer sets from `compact.rs` and `intern_gate`, so an attribution
  over a stale set fails here rather than in the report — `S14` **caught a fourth
  short-circuit the first candidate set missed**, excluded *by its return value* (a literal
  `false` for `is_new`, and every `pool.add` is guarded by `if is_new`) rather than
  overlooked. `S7`/`S8b`/`S10`/`S11` assert every mutation has a verbatim target, so nothing
  hits `negative_control.sh`'s exit-9 *matched nothing* class; `S11` also requires the
  guarantee anchor to be **unique**, since a wrapper landing on the post-construction
  sibling would measure a function that reads the node by construction. `S12`/`S13` assert
  the two pool probe points are distinct and that the pre-cleanup one precedes
  `fold_proven_gates`, which would otherwise attribute that pass's writes to construction.
- **A stalled run is a floor, not a wait.** Every binary invocation carries a deadline;
  measured during `.2`, an `anvil` run sat for minutes in `_dyld_start` at zero CPU, which
  from outside is indistinguishable from a slow corpus.

## Honest limits
- **NOT a gate.** It shells out to a release binary; `--attribute*`, `--call-rate` and
  `--guarantee-exposure` also mutate a tracked file and rebuild. The exit code is instrument
  health, never compliance — check `git status` after a run.
- **The corpus is one leaf module per seed at default knobs.** Hierarchical designs run the
  same `finalize_generated_module`, so the exposure is present there too and **unmeasured**.
- **`2 of 28` is a rate over calls that FIRED**, not over modules — the repair fires in only
  27 of 200 — so per-call and per-module describe different populations, neither convertible.
- **It measures one consequence.** A stale entry handed to a *different* caller would
  produce a different artifact defect this census would not see; the exposure table above
  bounds that, and is a reading of the source rather than a measurement.

## Invocation

```bash
python3 scripts/constant_output_root_census.py --self-test        # 18 rows, no binary needed
cargo build --release
python3 scripts/constant_output_root_census.py                    # the artifact-level census
python3 scripts/constant_output_root_census.py --attribute-writers # leave-one-active
python3 scripts/constant_output_root_census.py --attribute         # the treatment removed
python3 scripts/constant_output_root_census.py --floor-fires       # does option (vi) fire?
python3 scripts/constant_output_root_census.py --tier-split        # which tier, both lanes
python3 scripts/constant_output_root_census.py --call-rate         # the per-call exposure
python3 scripts/constant_output_root_census.py --guarantee-exposure      # the index + reader
python3 scripts/constant_output_root_census.py --attribute-construction  # its writer
```
