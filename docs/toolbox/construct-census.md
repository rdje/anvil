# `scripts/construct_census.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1,
which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**which SystemVerilog constructs ANVIL emits, per construct, and what turns each one on.** Deciding what
to add next used to start from a list someone remembered. This starts from a measurement, and it found
things nobody had listed: every signed type, every system function, every preprocessor directive and every
attribute are absent, while a packed-array typedef is reachable and no campaign profile ever produces it.

**It reads tokens, not text.** Comments are stripped, then a maximal-munch tokenizer runs, so a wire named
`and_0` can never count as `and`, and the reserved-word list is checked against IEEE 1800-2023 Annex B from
the local LRM cache. Contextual forms, such as reduction against binary `&`, are classified from the tokens.

**A zero cannot be a dead detector.** `selftest` needs no corpus, and proves all 238 detectors fire on a
fixture and that identifiers and comments do not trigger them.

**A stage regenerates what it reads.** A corpus left from an older binary would report stale numbers as
current, so `generate` and `sweep` clear their own output first.

## How to run it

```bash
python3 scripts/construct_census.py selftest   # no corpus needed
python3 scripts/construct_census.py all        # builds, generates, sweeps, scans, writes the chapter
```

The output is `book/src/construct-inventory.md`, which is generated: edit the tool, not the chapter.
Stage commands are `generate`, `sweep`, `scan` and `chapter`. Scratch goes under
`.cache/scratch/construct-census/`.

**NOT a gate:** it builds and shells out, and it asserts its denominators rather than checking the book. A
check that keeps the chapter true is `CAPABILITY-BREADTH-EXPANSION.6e`.

## How to read it

| Status | What it means |
| --- | --- |
| emitted by default | Appears in at least one default-knob artifact |
| behind a knob | Appears in some profile, and never at default knobs |
| reachable, in no profile | The knob sweep produced it, and no campaign profile does |
| non-DUT lanes only | Only the microdesign or frontend lane writes it |
| not emitted | Appears nowhere, in the corpus or the sweep |

**Measured `2026-11-06`** at `c9aebe52`: 220 artifacts, 680 files, 271 rows: 48, 44, 3, 9 and 167 in the order
above. 39 of 248 reserved words appear. 6 sweep runs fail by design, since on-demand child source needs
hierarchy mode.

## Honest limits

- **The rows are a hand-written walk of the language** beyond the keyword list, so a form nobody listed has
  no row. The walk was written by a subagent and reviewed by reading; a raw-text recount of four constructs
  and a separate scan of 327 files agreed with it.
- **The corpus is finite.** A construct rarer than the corpus can see reads as absent, though each zero
  also has a source-reading note in the tool.
- **It measures emission, not value or acceptance.** Whether tools accept a construct is
  `CAPABILITY-BREADTH-EXPANSION.6b`, and whether it is worth adding is `.6c` and `.6d`.
- **The 11 profiles are themselves thin.** See `TRUST-HARDENING.20`: two barely generate, so "behind a knob"
  can mean "in one profile, one artifact in 220".
