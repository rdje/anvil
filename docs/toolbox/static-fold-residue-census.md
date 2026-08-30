# `scripts/static_fold_residue_census.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md)
Part 1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**how much of a construction-time guarantee survives to the finished IR, on the population
the generator actually emits.** `dynamic_decision_operand_prob`
([`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md))
stops every *builder* from giving a `CaseMux` / `CasezMux` / `ForFold` a `Node::Constant`
decision operand. `finalize_generated_module`'s cleanup passes put some of them back. The
sibling instrument
[`static_fold_pass_attribution.py`](static-fold-pass-attribution.md) says **which passes**
do it; this one says **how much**, and on what.

The distinction is the reason this instrument exists. Both of `.4a1`'s and `.4a1b`'s
figures were taken on the `dynamic_decision_operand_reduces_static_folds_end_to_end`
fixture, which forces one block motif at a time at probability `1.0`, with `max_depth = 3`,
no flops and no combinational muxes. That fixture is right for attribution — it isolates
one motif — and wrong for a share.

## What it reads, and why both halves come from one run

| | source | what it is |
| --- | --- | --- |
| numerator | `module_metrics.num_statically_folded_{case_mux,casez_mux,for_fold}_blocks` | derived through `emit::sv::resolve_static_structured_gate`, the function the emitter renders from (`.4a2`) |
| denominator | `coverage_readout.gate_kind_histogram` | `Metrics::gates_by_kind` — the `Node::Gate` population of the **finished** IR |

Both are walks over the same `Module`, inside a **single** `anvil --introspect`
invocation. There is no *"did the two runs agree?"* assumption to be wrong about — the
property [`scripts/dead_signal_attribution.py`](dead-signal-attribution.md) engineered its
own MCP join for, available here for free because both quantities are already published.

## THE DENOMINATOR IS NOT `num_case_mux_blocks`, AND THE OUTPUT SAYS SO

`num_case_mux_blocks` / `num_casez_mux_blocks` / `num_for_fold_blocks` count blocks
**BUILT** — one increment per builder call, including calls whose interned node was a
duplicate and calls whose node was later merged or compacted away. The fold counters'
population is the gates **PRESENT** in the finished IR. Measured on the default corpus,
those are **6,971** and **3,720**.

Dividing one by the other gives `18.6 %` instead of `34.8 %` — a ratio of two different
sets, and [`0071`](../decisions/0071-a-provenance-tag-is-a-self-tick.md) §(d)'s *"a number
taken from a surface other than the one being reported"*. **The first draft of this
measurement did exactly that**, which is why the census prints built, present and folded
side by side rather than only the share: the distinction is visible in the output instead
of buried in the code.

## Measured

`2026-08-30`, 40 modules — one per seed, seeds 1–40 — at default knobs:

| arm | present | folded | share | modules carrying a fold |
| --- | --- | --- | --- | --- |
| control — knob at its `0.0` default | 3,720 | 1,296 | 34.8 % | 37 / 40 |
| treated — knob at `1.0` | 5,129 | 80 | 1.6 % | 28 / 40 |
| `--attribute`: treated, both causal passes disabled | 5,358 | **0** | 0.0 % | **0 / 40** |

Two results worth reading past the numbers:

**The control row reproduces `0120`'s six cells exactly**, from a surface sharing no code
with the instrument that produced them — `case_mux 679/1472`, `casez_mux 600/1382`,
`for_fold 17/866`. `0120` measured them by joining an `anvil-mcp` `analyze` graph against
the artifact it describes; this census reads ANVIL's own metrics. Agreement to the unit
across two independent derivations is the strongest corroboration this tree has produced.

**`--attribute` closes `0122`'s falsifiable claim** — *if a statically folded structured
gate is ever observed whose decision operand was not a `Node::Constant` at construction
time, the mechanism is wrong.* Disabling exactly `fold_proven_gates` and
`merge_equivalent_gates` takes the residue to `0` in **every** module. There is no third
producer.

## The arms are different corpora, and the census says so in its own output

Raising the knob draws from the RNG, so the treated modules are not the control modules
with a property changed — they are different designs (3,720 against 5,129 structured gates
present). **Compare the shares, not the raw counts.** The census prints that sentence
beside the comparison rather than leaving it for a reader to work out, because
`1296 → 80` is the phrasing a reader will reach for and it is a comparison of two
populations.

## Floors

A floor here is a **refusal to publish**, never a zero (exit `2`):

- a document missing any of the three fold fields, or missing the histogram — *a missing
  number and a measured `0` are the same character and opposite facts*;
- an empty corpus, or an arm whose `present` is `0`;
- a **control** arm whose `folded` is `0` — there would be nothing to reduce, so the
  comparison could not discriminate;
- `folded > present` for any op in any module — the numerator and denominator would
  disagree about the population, which means the denominator is the wrong set. This is the
  floor that catches the `num_*_blocks` mistake from the other direction.

`--self-test` is **9 rows**. The load-bearing ones: `S1`/`S2` prove the histogram keys are
**derived** from `gate_kind_name` in `src/emit/sv.rs` rather than copied — `ForFold`
renders as four sub-kinds and a hard-coded list would under-count the denominator
*silently*, in the direction that flatters the result — and that an unreadable
`gate_kind_name` is a floor rather than an empty mapping. `S4`–`S6` fire each floor on a
constructed document and `S7` requires a clean one to pass all three, so the floors
discriminate rather than being always-red. `S8` derives the causal-pass set from
`finalize_generated_module` rather than remembering it; `S9` asserts the disable expression
matches a real definition, so `--attribute` cannot hit the exit-9 *the experiment never
ran* class.

## Honest limits

- **NOT a gate.** It shells out to a release binary, and `--attribute` additionally mutates
  a tracked file and rebuilds. The exit code is instrument health, never repository
  compliance. Nothing re-runs it.
- **`--attribute` leaves a rebuilt binary.** Mutation and restore are delegated to
  [`negative_control.sh`](negative-control.md) — never hand-rolled, per
  [`hand_rolled_restore_census.py`](hand-rolled-restore-census.md) — and the binary is
  rebuilt from the restored tree afterwards, with a loud stderr line if either step fails.
  Check `git status` after a run regardless.
- **The corpus is one module per seed at default knobs.** That construction is inherited
  from `0120` so the control row is comparable to it; it is *not* the multi-module `--out`
  corpus `unused_bits_census.py` uses, and the two should not be pooled.
- **It measures foldable gates, not warnings.** How many `UNUSEDSIGNAL` warnings a
  treatment removes is a property of emitted artifacts and needs `verilator`;
  `UNUSED-BITS-OF-SIGNAL.4a3` owns that measurement and must not derive it from these
  counts.
- **The knob axis is one value.** The census runs the knob at `0.0` and `1.0`. Intermediate
  probabilities are not swept, so nothing here says the residue is monotone in the knob.

## Invocation

```bash
python3 scripts/static_fold_residue_census.py --self-test    # 9 rows, no binary needed
cargo build --release
python3 scripts/static_fold_residue_census.py                # control and treated
python3 scripts/static_fold_residue_census.py --attribute    # adds the causal-passes-off row
python3 scripts/static_fold_residue_census.py --seeds 80 --json
```
