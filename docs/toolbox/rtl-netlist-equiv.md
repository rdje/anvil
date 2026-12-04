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

**It replays counterexamples in two simulators.** Icarus drives the original RTL and its netlist from real unknowns. A local
replay rewrites child instances to matched ports, or records why this could not be done. A defined difference must hold in Verilator, which
has no unknowns, from 18 start states, or it stays a `lead` and says why.

**It cannot call a broken run clean.** Small designs with answers known in advance go through the real tools
before anything else, and a wrong answer stops the run. Each profile then runs with one top
output inverted until one reaches an answer: `proved` on that is an immediate stop, and a run with no caught
mismatch at all is a floor. A solver timeout is no answer, an error is never a proof, and the verdict comes from
exact strings, since `sat -timeout 30` in the echoed command is not a timeout.

## How to run it

```bash
python3 scripts/rtl_netlist_equiv.py --self-test
python3 scripts/rtl_netlist_equiv.py --seeds 2 --profiles default
python3 scripts/rtl_netlist_equiv.py --seeds 5 --json           # every profile: over half an hour
cargo run --release --bin tool_matrix -- --out ./tm --mux-if-gate --netlist-equiv   # as a column, on any gate
```

**`tool_matrix --netlist-equiv` runs this file**, through `--instruments` once per run and `--design <files> --work <dir>` per unit,
each of which prints one line of JSON. So there is one implementation of these verdicts, and the rule that took three tries lives in
one place. A floor exits `2` and stops the run. A counterexample exits `0`, since it is a verdict, and the column reads it and fails the
run at the end. Its cost is that the column needs a checkout and `python3`. It finds its tools on `PATH`, and `--yosys-bin` does not reach
it. It runs both plans whatever `--yosys-mode` says.

`--cycles` sets the bound (default 4) and `--limit` the solver's seconds per question (default 30), with 900 s for a build on top. A
`timeout` asks half the bound and half again, and `proved_cycles` is the deepest proved. When the main question times
out, the checker also tries matching modules of the unflattened netlist at the requested bound. The per-row `hierarchical`
field counts checked and proved modules and names local refinements or counterexamples. After an unresolved timeout, `simulation` reports 64
Icarus steps with Verilator confirmation when needed. Preparation and simulation share 180 seconds per plan. Exit `0` measured,
`1` at least one counterexample, `2` a floor. Scratch goes under `.cache/scratch/rtl-netlist-equiv/`, which each run
wipes first, with rows appended to `rows.jsonl` as they arrive and the total in `summary.json`. A design is kept only
if it gave a counterexample, and **a run wipes the last run's designs, so copy one before running again.**

## How to read it

The [book describes the standalone coverage and JSON output](../../book/src/synthesizability.md#does-synthesis-preserve-behaviour).

| Verdict | What it means |
| --- | --- |
| `proved` | No output differs within N cycles of reset, with inputs free, from all-zero state |
| `proved_hierarchical` | Every local miter proves within N cycles from zero, assuming the first step holds each module's reset. Child outputs are shared inputs and child inputs are compared outputs |
| `simulated_agree` | The Icarus traces agreed on the defined RTL bits for all 64 steps. `proved_cycles` still records any smaller proof bound |
| `refines_unknown` | It differs from zero, and it is proved from unknown state, with a planted mismatch caught there. The netlist picked a value where the RTL leaves one unknown, which is legal |
| `counterexample` | It still differs, and the row carries its replay: `confirmed` or `lead` |
| `timeout` | No answer at the bound in the time allowed. `proved_cycles` says what a smaller bound proved, 0 if none |
| `error` | Yosys failed, which is never a proof |

**Measured `2026-11-06`** at `a462242b`, on Yosys 0.68, 5 seeds, 4 cycles, 30 s per question, both plans, 2,192 s in
all: 100 cases, 68 `proved`, 2 `refines_unknown`, 30 `timeout`, 0 `counterexample`, 0 `error`.

See [the per-profile table](../../book/src/synthesizability.md#does-synthesis-preserve-behaviour).
13 planted mismatches ran. All 10 profiles caught one, and the other 3 were timeouts, which moved on to the next
seed. Finding a mismatch is far cheaper than proving there is none: `deep-hierarchy` and `dedup-identity` caught
theirs within the limit and never finished a proof.

**Measured again `2026-11-07`** on the 4 profiles `TRUST-HARDENING.41` changed, with the same settings: 40 cases, 30 `proved`,
10 `timeout`, 0 `counterexample`, 0 `error`. `motif-max`, `qualifiers-max` and `structured-emission-max` read as they did.
**`all-live` now reads 10 `timeout`**, against 8 `proved` and 2 `refines_unknown`. That knob is the only change, and it left
its designs with 1.5 times the nets and 3.8 times the moving nets. All 4 caught a planted mismatch, `all-live` on seed 1 after a timeout on seed 0. The
other 6 profiles are byte-identical, so their answers stand.

**The worked case is `all-live` seed 2 as generated at `a462242b`, on both plans.** `TRUST-HARDENING.34` has since
changed that design, and it still read `refines_unknown`. `.41` then changed it again, and it reads `timeout`. From zero, one output read `1111111011111` in the RTL
and `0` in the netlist. Memory `u_1.u_0` only ever stores `13'h06fd`, so Yosys reads it as that constant. Its bit 0
feeds `we = ge_4 + read[0]`, a 1-bit add with `ge_4` at 1, so the next memory's write enable folds to 0 and that
memory is never written. From zero the RTL reads 0 there, so it writes. Replayed in Icarus from real unknowns, the
read and the enable are both `x`, and over 4 cycles the RTL and netlist agreed on all 348 of 400 output bits the RTL
defines, with the other 52 unknown in both. So Yosys did nothing wrong and the bench's starting state did.

**Measured again `2026-11-07`** at the close of `TRUST-HARDENING.8b`, 2 seeds in each of 10 profiles, same settings: 40 cases, 24
`proved`, 16 `timeout`, 0 `counterexample`, 0 `error`. 14 planted mismatches ran, 4 timed out, and all 10 that got an answer
replayed as `confirmed`, one in every profile.

**Measured again `2026-11-07`** for `TRUST-HARDENING.8d1`, with the limit counting the solver alone: 24 `proved`, 14 `timeout`, 6 of
them proved to 2 cycles, and 2 `counterexample`, the known bug on `dedup-identity` seed 0, both `confirmed`. 10 of 10 plants caught.

**As a column, measured `2026-11-07`** on `--mux-if-gate`: 3 scenarios, 12 modules, 46 s against 1 s without it. 24 `proved`, each under 0.5 s,
and 3 of 3 plants caught and `confirmed`. Module by module the solver answers fast, which is worth reading against the `timeout`s above, though
these modules are small.

## How a replay reads

`confirmed` needs all of this. Icarus reads a difference on a bit the RTL defines. In Verilator with `--x-initial unique
--x-assign unique`, from all zeros, all ones and 16 random seeds, the RTL reads that same value from every start and the netlist
reads the other value from every start. A netlist `x` has no value to hold, so instead nothing the RTL shows may have moved with the
start state up to that step, and the netlist must be wrong from at least one start. Anything else is a `lead` with the reason.
Only a candidate pays for the two Verilator builds, and a replay that reached them took 6 to 138 s on the designs tried. DFG is off, since Verilator
5.048 to 5.050 miscompile a nested shift in it. See [the `replay.localization` field](../../book/src/synthesizability.md#a-real-yosys-bug-found-by-a-replay).

**It took three tries to get this right, and each failure was measured.** Icarus alone called `all-live` seed 3 `confirmed` on
3,364 bits: `case` on an `x` selector takes `default`, so the RTL reads `0` where the netlist correctly keeps `x`. One two-state
run from zero then failed a small design, where Yosys writes `assign o = 7'hxx` for a `case` on a memory nobody writes. Four start
states then called `all-live` seed 4 `confirmed`, on a bit the RTL itself reads as 1 on 11 of 42 starts.

| Design, `without-abc`, 64 random steps | Bits apart in Icarus | With an unknown in play | Backed by the second run | Replay |
| --- | --- | --- | --- | --- |
| `all-live` seed 3 | 3,364 | 3,364 | 0 | `lead` |
| `all-live` seed 4 | 18 | 18 | 0 | `lead` |
| `deep-hierarchy` seed 1 | 10 | 0 | 10 | `confirmed` |
| `dedup-identity` seed 0 | 367 | 0 | 367 | `confirmed` |

**`async2sync` did not part from a simulator on the design tried.** It keeps clocking a register during reset, where a simulator holds
it. On an async-reset design over 6 cycles the replay followed the model through all 6, and a forced second reset changed nothing.
`follows_model_through` reports it if that ever changes, and a self-test row holds that.

## What it found

**A real Yosys miscompile, in `opt_muxtree`, on `deep-hierarchy` seed 1 and `dedup-identity` seed 0**, both on both plans, where the
solver only times out. A `case` arm carries its own selector bit as data, and two other selects are constant. `replace_known` numbers
the selects with an `idict`, which keeps one entry per value, and `sig2bits` returns -1 for every constant, so each later select is
numbered one too low, and the data bit is rewritten to 0 where it is 1. Fixed upstream by `b19d906075` on 2026-08-11, in Yosys 0.69,
and this host's 0.68+post is `c12172fb`, from just before it. The script holds the 13-line reproducer as `OPT_MUXTREE_MISCOUNT`, and a
self-test row reads it as `confirmed` while the bug is present and agreement once it is gone, so that row does not go red on an upgrade.

Writing upstream's constant into the 3 and 2 miscounted data bits by hand before the pass, through the same `synth -flatten -noabc`,
takes the differences from 10 to 0 of 22,016 defined bits and from 367 to 0 of 44,736, and the control with nothing changed keeps 10 and
367. The shape is in 3 of 100 designs read just before the pass, 0 of 10 at default knobs, and the third, `all-live` seed 7, shows nothing
in 64 random steps. It has not been run on a fixed Yosys: `TRUST-HARDENING.50`.

**A small design caught my own misreading of a flag.** I believed `miter -equiv` ignored bits the RTL leaves unknown,
and that design's second question proved, which looked like confirmation. It proved only because the netlist was
unknown on those same bits. The small design where a netlist picks `8'h5a` for a never-written word disagreed, and
it takes `-ignore_gold_x` to ask the question I meant.

## Honest limits

- **The bound is part of the answer.** `proved` is within 4 cycles of reset, not for all time.
- The November 7 reference cohort had 40 timeouts in 100 cases. `all-live`, `dedup-identity` and `deep-hierarchy` had only timeouts.
- **A proof from zero is not asked again**, so it does not cover a netlist that depends on unknown state where the
  RTL does not.
- **Both sides share Yosys's front end**, so a bug in how it reads the source hits both and stays invisible, and a
  checker can have bugs of its own. That is why a counterexample is only a lead.
- **The simulation budget can expire.** A historical run took up to 20 minutes for one design on one plan. The automatic fallback
  keeps a `timeout` when it runs out of time, produces no defined bits or cannot confirm a difference.
- **18 start states are a sample**, so a bit that moves on a rarer start could still read `confirmed`.
- **A replay needs Icarus and Verilator.** Without Verilator a difference stays a `lead`, and says so.
- **A plant can invert one packed output member.** The replay reports its bit index in the packed port.
- **`sv2023-upopts` is skipped**, because Yosys cannot parse `union soft`. The warning census reports that.
- **The column needs a checkout and `python3`.** An installed `tool_matrix` with neither records no column, and says why.
- That cohort had zero counterexamples across 60 answers at four cycles. `TRUST-HARDENING.49` later found a miscompile on two unanswered designs.
