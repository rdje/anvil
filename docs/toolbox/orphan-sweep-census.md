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

**It does not say why a gate is dead.** That takes attribution, and `RULE-18-COMPACTION.2` owns it.

**Raising a knob draws from the random stream**, so two `--strategy` or `--config` runs are
different designs. Compare rates, never counts.

**NOT a gate:** it builds a binary and shells out. A zero is a result only with a live denominator,
so an empty corpus, a line missing a field, or counts that cannot be true each stop at exit `2`.

## Output

The per-stage counts with their denominators, the module counts, the worst module, what the sweep
removed, and what is left. `--json` gives the same fields.

**13 rung-R1 `--self-test` rows** on constructed lines, with no build needed. `S7` to `S11` are the
floors, and `S13` proves a field name is matched whole, so `orphans=` cannot read
`orphans_at_entry=`.

## Running it

```bash
python3 scripts/orphan_sweep_census.py --self-test             # no build needed
python3 scripts/orphan_sweep_census.py                         # seeds 1..40, default knobs
python3 scripts/orphan_sweep_census.py --seed-start 201        # move the window
python3 scripts/orphan_sweep_census.py --strategy sequential   # a different strategy's designs
```
