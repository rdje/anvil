# `scripts/rtl_netlist_equiv.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1,
which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**whether Yosys preserves what a design computes.** Every other check asks whether a tool accepted a design,
which cannot see a tool that accepts it and changes what it computes. This builds both sides from the same
source, the RTL through `proc` and the netlist through the plan the harness runs, and asks Yosys's own SAT solver
whether any output can differ within N clock cycles of reset.

**It asks two questions, because all-zero is not what a synthesis tool assumes.** The first starts both sides at
zero, since with free initial values each side gets its own memory contents and a never-written word "differs"
with no tool at fault. But to Yosys, as to the LRM, an unreset memory starts unknown, and it may pick any value
for an unknown. So a difference from zero is asked again from unknown state, where an output bit the RTL leaves
unknown is free and a bit it defines must match. It is dismissed only if that proves and a mismatch planted in
that same design is still caught.

**It cannot call a broken run clean.** Five small designs with answers known in advance go through both questions
on the real tool before anything else, and a wrong answer stops the run. Each profile then runs with one top
output inverted until one reaches an answer: `proved` on that is an immediate stop, and a run with no caught
mismatch at all is a floor. A solver timeout is no answer, an error is never a proof, and the verdict comes from
exact strings, since `sat -timeout 30` in the echoed command is not a timeout.

## How to run it

```bash
python3 scripts/rtl_netlist_equiv.py --self-test                # 24 rows, 5 of them on real Yosys
python3 scripts/rtl_netlist_equiv.py --seeds 2 --profiles default
python3 scripts/rtl_netlist_equiv.py --seeds 5 --json           # every profile: over half an hour
```

`--cycles` sets the bound (default 4) and `--limit` the solver's seconds per case (default 30). Exit `0` measured,
`1` at least one counterexample, `2` a floor. Scratch goes under `.cache/scratch/rtl-netlist-equiv/`, which each run
wipes first, with rows appended to `rows.jsonl` as they arrive and the total in `summary.json`. A design is kept only
if it gave a counterexample, and **a run wipes the last run's designs, so copy one before running again.**

**NOT a gate:** it builds and shells out, and a census takes over half an hour.

## How to read it

| Verdict | What it means |
| --- | --- |
| `proved` | No output differs within N cycles of reset, with inputs free, from all-zero state |
| `refines_unknown` | It differs from zero, and it is proved from unknown state, with a planted mismatch caught there. The netlist picked a value where the RTL leaves one unknown, which is legal |
| `counterexample` | It still differs. A lead until it has been replayed in a simulator |
| `timeout` | No answer in the time allowed, which says nothing either way |
| `error` | Yosys failed, which is never a proof |

**Measured `2026-11-06`** at `a462242b`, on Yosys 0.68, 5 seeds, 4 cycles, 30 s per question, both plans, 2,192 s in
all: 100 cases, 68 `proved`, 2 `refines_unknown`, 30 `timeout`, 0 `counterexample`, 0 `error`.

| Profile | `proved` | `refines_unknown` | `timeout` |
| --- | --- | --- | --- |
| `all-live` | 8 | 2 | 0 |
| `arithmetic-heavy` | 2 | 0 | 8 |
| `dedup-identity` | 0 | 0 | 10 |
| `deep-hierarchy` | 0 | 0 | 10 |
| `default` | 10 | 0 | 0 |
| `duplication` | 10 | 0 | 0 |
| `motif-max` | 10 | 0 | 0 |
| `qualifiers-max` | 10 | 0 | 0 |
| `structured-emission-max` | 10 | 0 | 0 |
| `types-max` | 8 | 0 | 2 |

13 planted mismatches ran. All 10 profiles caught one, and the other 3 were timeouts, which moved on to the next
seed. Finding a mismatch is far cheaper than proving there is none: `deep-hierarchy` and `dedup-identity` caught
theirs within the limit and never finished a proof.

**Measured again `2026-11-07`** on the 4 profiles `TRUST-HARDENING.41` changed, with the same settings: 40 cases, 30 `proved`,
10 `timeout`, 0 `counterexample`, 0 `error`. `motif-max`, `qualifiers-max` and `structured-emission-max` read as above.
**`all-live` now reads 10 `timeout`**, against 8 `proved` and 2 `refines_unknown`. That knob is the only change, and it left
its designs with 1.5 times the nets and 3.8 times the moving nets. All 4 caught a planted mismatch, `all-live` on seed 1 after a timeout on seed 0. The
table above is otherwise still current, since the other 6 profiles are byte-identical.

**The worked case is `all-live` seed 2 as generated at `a462242b`, on both plans.** `TRUST-HARDENING.34` has since
changed that design, and it still read `refines_unknown`. `.41` then changed it again, and it reads `timeout`. From zero, one output read `1111111011111` in the RTL
and `0` in the netlist. Memory `u_1.u_0` only ever stores `13'h06fd`, so Yosys reads it as that constant. Its bit 0
feeds `we = ge_4 + read[0]`, a 1-bit add with `ge_4` at 1, so the next memory's write enable folds to 0 and that
memory is never written. From zero the RTL reads 0 there, so it writes. Replayed in Icarus from real unknowns, the
read and the enable are both `x`, and over 4 cycles the RTL and netlist agreed on all 348 of 400 output bits the RTL
defines, with the other 52 unknown in both. So Yosys did nothing wrong and the bench's starting state did.

**A small design caught my own misreading of a flag.** I believed `miter -equiv` ignored bits the RTL leaves unknown,
and that design's second question proved, which looked like confirmation. It proved only because the netlist was
unknown on those same bits. The small design where a netlist picks `8'h5a` for a never-written word disagreed, and
it takes `-ignore_gold_x` to ask the question I meant.

## Honest limits

- **The bound is part of the answer.** `proved` is within 4 cycles of reset, not for all time.
- **40 of 100 cases get no answer**, and `all-live`, `dedup-identity` and `deep-hierarchy` none at all, so this says
  nothing about those profiles. `TRUST-HARDENING.8d` owns that.
- **A proof from zero is not asked again**, so it does not cover a netlist that depends on unknown state where the
  RTL does not.
- **Both sides share Yosys's front end**, so a bug in how it reads the source hits both and stays invisible, and a
  checker can have bugs of its own. That is why a counterexample is only a lead.
- **Replay is by hand** today. `TRUST-HARDENING.8b` owns automating it, and this run needed it once, on the case above.
- **`sv2023-upopts` is skipped**, because Yosys cannot parse `union soft`. The warning census reports that.
- **It is a census, not a `tool_matrix` column** yet. `TRUST-HARDENING.8c` owns that.
- **Zero counterexamples in 60 answered cases is not a clean bill.** It is 4 cycles, on one tool, over 5 seeds per
  profile.
