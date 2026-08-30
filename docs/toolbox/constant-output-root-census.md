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

The defect was first seen with a temporary `eprintln!` inside the repair, which was then
reverted — leaving a published number with **no producer**, the failure `0122` §(D) and
`CLAIM_VERIFICATION.md` leg 3 both name. The consequence is externally visible: a drive
root that is a `Node::Constant` emits as `assign o_N = <literal>;`. So the headline figure
needs no probe at all, is re-derivable by anyone with the binary, and cannot go stale
against a refactor of the generator's internals.

Where a probe genuinely is the only route — the **per-call** exposure rate, which no
external surface shows — the census **owns** the mutation and reverts it, so the number
stays re-runnable rather than evaporating with the session that took it.

## Measured `2026-08-30`, 200 modules one per seed, default knobs

**Three denominators, because they are three different facts and the smallest one is the
most flattering.** `POOL-INDEX-STALENESS.1`'s acceptance warned against reusing `2 of 200
seeds` as a rate, and it was right to:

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

**The writer is `fold_proven_gates`, alone.** `compact.rs` has **two** production in-place
constant rewrites, and the second one — `flatten_posthoc_associative_gates`' `Xor`
all-cancel case — is **not a cause** on this population. It was found by *reading* the
source after the tree had already been registered naming one writer, and cleared by
*measuring*. The sweep is **leave-one-active**, not disable-one, because with two
candidates *"disabling either changes nothing"* is consistent with one cause and with two —
`0122` §(D) records what confusing those cost this repository.

**The reader-side remedy is validated as an attribution experiment, not adopted here:**
making the filter read the node takes the class to `0`. `POOL-INDEX-STALENESS.2` owns the
ruling, because that changes the candidate set on a default path.

## The readers that are actually exposed

A pool `DepSet` read is only exposed if it runs **after** an in-place rewrite. Enumerated:

| site | exposed? | why |
| --- | --- | --- |
| `repair_constant_output_roots` | **yes**, default-on | inside `finalize`, after the cleanup passes — the subject of this census |
| `repair_static_fold_decision_operands` | no, since `UNUSED-BITS-OF-SIGNAL.4a1a1` | routed through `pick_terminal_dep_bearing_post_construction`, which reads the node |
| `repair_profiled_input_coverage`, `enforce_planned_interface_profile` | no | both reach the pool only via `thread_profiled_input_into_output`, which uses `cone::node_deps` (the node) and otherwise only **adds** entries |
| every `pick_terminal_dep_bearing` call in `src/gen/hierarchy.rs` and `src/gen/cone/` | no | they run while a module is being **built**; no in-place rewrite has happened yet |

## Floors

- **The floor is the parse, not the hit count.** Every declared output port must be matched
  to a driver; a module where some output has no `assign` this census can find is a hard
  failure (exit `2`), whatever the hit count says. `0` under a verified-complete parse is a
  result; `0` under an unverified parse is a broken harness.
- A header with no output ports at all is a floor, not a clean zero.
- `--call-rate` floors when the probe prints **nothing**: a silent probe and a zero rate are
  the same output and opposite facts.
- `--self-test` is **11 rows**. `S9` derives the writer set from `compact.rs` — every
  production in-place constant rewrite must have a named candidate, so an attribution over
  the wrong set fails here rather than in the report. `S7`, `S8b` and `S10` assert every
  mutation has a verbatim target, so no experiment can hit `negative_control.sh`'s exit-9
  *the substitution matched nothing* class.

## Honest limits

- **NOT a gate.** It shells out to a release binary; `--attribute*` and `--call-rate`
  additionally mutate a tracked file and rebuild. The exit code is instrument health, never
  repository compliance. Check `git status` after a run regardless.
- **The corpus is one leaf module per seed at default knobs.** Hierarchical designs run the
  same `finalize_generated_module` (`hierarchy.rs` calls it for the top module), so the
  exposure is present there too and is **unmeasured** here.
- **`2 of 28` is a rate over calls that FIRED**, not over modules. The repair fires at all
  in only 27 of 200 modules, so the per-call rate and the per-module rate describe different
  populations and neither converts into the other.
- **It measures one consequence.** A stale pool entry handed to a *different* caller would
  produce a different artifact defect, which this census would not see; the exposure table
  above is what bounds that, and it is a reading of the source rather than a measurement.

## Invocation

```bash
python3 scripts/constant_output_root_census.py --self-test        # 11 rows, no binary needed
cargo build --release
python3 scripts/constant_output_root_census.py                    # the artifact-level census
python3 scripts/constant_output_root_census.py --attribute-writers # leave-one-active
python3 scripts/constant_output_root_census.py --attribute         # the reader-side remedy
python3 scripts/constant_output_root_census.py --call-rate         # the per-call exposure
```
