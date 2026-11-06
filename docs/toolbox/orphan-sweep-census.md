# `scripts/orphan_sweep_census.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1,
which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**how much of "zero orphan gates" is construction and how much is the sweep after it.**
`orphans=0` is read after `compact_node_ids`, a reachability sweep, so the shipped log value cannot
say what construction produced. `finalize_generated_module` reports the stage counts on its
`module finalized` trace line, and this adds them up over a corpus. **The binary's log is the
producer**, so the instrument holds no second copy of what an orphan is.

**Two measures, because they answer different questions, and neither contains the other:**

| measure | what it counts | why it differs |
| --- | --- | --- |
| one-hop orphans | a gate no node, flop input, output drive or instance input holds | Rule 18's own predicate, `count_orphan_gates` |
| gates removed | what the sweep deleted | also covers everything behind a flop whose `Q` is never read, because `flop.d` holds those gates |

It reports the first at two stages, entering finalization and just before the sweep. Cleanup passes
run between them and can both create and remove orphans. The second reading was the larger one in
all three windows below.

**Measured `2026-11-06`**, seeds `1..40` / `41..80` / `201..240` at default knobs:

| | window 1 | window 2 | window 3 |
| --- | ---: | ---: | ---: |
| orphans entering finalization, of gates | 7.7 % | 7.6 % | 7.5 % |
| modules with any, of 40 | 38 | 39 | 32 |
| orphans just before the sweep, of gates | 10.4 % | 10.0 % | 9.8 % |
| gates removed by the sweep | 18.7 % | 15.5 % | 15.1 % |
| flops removed by the sweep | 6.2 % | 2.9 % | 2.6 % |
| orphans after the sweep | 0 | 0 | 0 |

**The first window is the high end of the gate-removal range**, so quote the interval.

**`--attribute` says why, by mechanism.** It builds a patched copy in a throwaway worktree, so the
live tree is never touched. Every site that declines a gate it was handed records that gate's id,
and each orphan entering finalization takes the label of the first site to decline it. Over the same
three windows:

| site | share of orphans |
| --- | --- |
| `associative-flatten` | 42.0 % to 43.9 % |
| `constant-fold` | 27.6 % to 29.9 % |
| `peephole` | 19.7 % to 21.0 % |
| `equal-mux-arms` | 4.5 % to 4.8 % |
| `proved-comparison` | 3.3 % to 4.1 % |
| `frame-fallback` | 0 % to 0.1 % |
| `unexplained` | 0 |

**The partition has to reconcile**: the labels must sum to the trace line's own orphan count or the
run stops. **Every patch anchor must match exactly once**, because a probe that silently failed to
apply would report nothing explained. Row `S15` checks them against the live source, so a refactor
fails the self-test without any build. A rollback reusing an id clears its label. **A label is a
first cause:** a gate declined at one site and read elsewhere until later still carries that site.

**Raising a knob draws from the random stream**, so two runs with different `--pass-arg` values are
different designs. Compare rates, never counts.

**`--without-sweep` asks whether the sweep is a validity repair.** It builds a copy with
`compact_node_ids` off and has Verilator and Yosys read each module. Over seeds `1..40` and `201..240`,
80 of 80 are accepted with 3,992 to 4,855 orphans left in. It stops at exit `2` if no orphan survives,
because that would mean the sweep was never removed and the zero rejections mean nothing.

**NOT a gate:** it builds a binary and shells out. A zero is a result only with a live denominator,
so an empty corpus, a line missing a field, or counts that cannot be true each stop at exit `2`.

## Output

The per-stage counts with their denominators, the module counts, the worst module, what the sweep
removed, and what is left. `--json` gives the same fields.

**17 rung-R1 `--self-test` rows** on constructed lines, with no build needed. `S7` to `S11` are the
floors, `S13` proves a field name is matched whole, so `orphans=` cannot read `orphans_at_entry=`,
and `S15` to `S17` hold the probes' anchors against the live source.

## Running it

```bash
python3 scripts/orphan_sweep_census.py --self-test             # no build needed
python3 scripts/orphan_sweep_census.py                         # seeds 1..40, default knobs
python3 scripts/orphan_sweep_census.py --seed-start 201        # move the window
python3 scripts/orphan_sweep_census.py --attribute             # which mechanism left each orphan
python3 scripts/orphan_sweep_census.py --without-sweep         # does output need the sweep to be valid?
python3 scripts/orphan_sweep_census.py --pass-arg=--factorization-level --pass-arg=none
```
