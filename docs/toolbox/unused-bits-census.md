# `scripts/unused_bits_census.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md)
Part 1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**which emitted shapes carry Verilator's `UNUSEDSIGNAL` warnings, in what proportion** —
the attribution `UNUSED-BITS-OF-SIGNAL.0` deliberately did not produce. `.0` measured a
*count*; [`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md)
then framed the whole treatment space as **narrowing**, on the retired branch's model of a
gate whose sole consumer is a `Slice[hi:0]`. Whether that shape is even the majority was the
open question, and it decides whether `0118`'s A/B/C is a three-way choice at all.

**IT ANSWERED NO.** Measured `2026-08-30`, verilator 5.046, 40 modules at seed 7 on the
default `interleaved` strategy: **71.7 %** of warnings are signals the emitted text reads
**nowhere**, which narrowing does not address in any form; the tractable sole-`Slice[hi:0]`
case is **8.5 %** of all warnings and **30.0 %** of the narrowing population.

## What makes its numbers trustworthy

**AN ORACLE, NOT A PARSER.** The attribution is read off a line-oriented parse of the
emitted SystemVerilog — which is machine-generated and one-statement-per-line, a property
the instrument must not *assume*. So the parse independently predicts which signals
Verilator will warn about, **in both of Verilator's classes**, and any disagreement in
either direction aborts the run at exit `2` before a single number is published. Every
figure above is therefore published only for a corpus on which an external tool and this
parser name the same set of signals.

**THAT FLOOR FIRED ON THE FIRST REAL CORPUS AND FOUND A DEFECT IN THIS INSTRUMENT.** The
first draft excluded both port directions from the population on the reasoning that a port
is driven or read at the module boundary. That is right for an `output` and **wrong for an
`input`**, whose bits are read inside the module exactly as a wire's are: verilator warned
on `i_4` in `mod_7_0003.sv` and the parse predicted nothing. The asymmetry is now asserted
in both directions against verilator itself (`--self-test` rows `S14`/`S15`), so neither
half can silently regress into the other.

**THE OP SET IS DERIVED FROM THE EMITTER, NEVER COPIED** ([`0033`](../decisions/0033-shadow-enumeration-classification.md)).
A warned signal's op is read from its name prefix, and the prefix vocabulary is extracted on
every run from `src/emit/sv.rs`'s own `gate_kind_name` arms plus every `format!("x_{…}")`
name minter in that file. A hardcoded list would go stale the day a `GateOp` is added and
would fail **silently**, attributing a new op's warnings to nothing. An unknown prefix is a
hard failure that names the derived set. Resolution is longest-prefix, so `red_and_9` is
`red_and` and never `and`.

## What it refuses to do

**IT DOES NOT FORCE A WARNING INTO ONE OF `0118`'S FIVE CATEGORIES, BECAUSE THEY ARE NOT A
PARTITION OF THIS POPULATION.** They are properties of a *rewrite's reach*, and the census
says so in its own output rather than manufacturing five buckets:

| `0118` category | Why it is not a label on a warning |
| --- | --- |
| 1 — multi-hop cascades | a property of the **fixpoint**: it says a narrowing opens further narrowings. Reported instead as an opportunity count — operands whose only reader is a warned signal. |
| 2 — `Mul` cross-product carry | sits on the **driver** side: it does not stop the warned signal narrowing, it stops the narrowing propagating into the operands. Measured and reported as a blocker. |
| 3 — partial-inclusion `Concat` slicing | driver side likewise; measured by resolving the concat's operand widths and asking whether the live prefix lands on an operand boundary. |
| 4 — variable shift amounts | driver side likewise; measured by asking whether the shift amount is a literal. |
| 5 — mixed Slice / non-Slice consumers | describes signals that are **never warned at all** — one full-width reader marks every bit used. It bounds the *opportunity*, and cannot appear in a census of warnings. |

Forcing them would have produced a tidy five-way table in which cat 5 was empty for a
structural reason no reader could see from the table.

## Output

Per corpus, in this order: the **denominators** (files linted, files with a warning, signals
declared, warnings, unread bits summed), **Verilator's two classes** split apart, the
**consumer-shape** split with the tractable case isolated and expressed against both
denominators, the **per-op** table with each op's shape split, the **identity availability**
`0118`'s own table declares, the measured **driver-side blockers**, the **cascade**
opportunity count, and up to five named tractable examples with their driver expressions so
a reader checks the classification rather than trusting it. `--json` emits the same as a
sorted document.

**25 rung-R1 `--self-test` rows.** `S4`/`S5` are the load-bearing pair — a sole `Slice[hi:0]`
is tractable and a sole `Slice[hi:lo]` with `lo>0` is **not**, which is the distinction the
whole ruling turns on. `S11` blinds the parse and requires its prediction to change, so the
oracle check is shown able to fire. `S12` and `S13` are the floors: an **empty corpus** and a
corpus with **zero warned signals** both exit `2`, because zero is also what a broken harness
reports and an empty comparison otherwise announces itself as clean. `S14`/`S15` guard the
input/output asymmetry this instrument shipped wrong, and `S16`/`S17` construct a
missed-only and an extra-only disagreement so the floor's direction line cannot rot.

**NOT A GATE.** Absent from `scripts/check_doctrines.sh`; its exit code is instrument health,
so a corpus with 900 warnings exits `0` while a tripped floor exits `2`. It cannot be a
doctrine under `DOCTRINE_ENFORCEMENT.md` §4(3)/(7): it generates a corpus (it *writes*) and
shells out to an external tool ANVIL does not vendor.

**Cost:** the default `--count 40 --strategies interleaved` run measured **~23 s** on
`2026-08-30` with the binary already built; `--strategies all --count 20` measured ~40 s.
Wall-clock, so labelled nondeterministic — the census's *numbers* are deterministic for a
fixed `(seed, count, strategy)`.

## What the two sweeps showed (`.1a`)

**SEED — the finding is tighter than the one seed it was published from.** Four fresh
`--count 40` corpora on the default strategy, `2026-08-30`:

| seed | warnings | read nowhere | sole `Slice[hi:0]` | rewritable today |
| --- | --- | --- | --- | --- |
| 7 | 837 | 600 (71.7 %) | 71 (8.5 %) | 46 (5.5 %) |
| 1 | 856 | 570 (66.6 %) | 76 (8.9 %) | 47 (5.5 %) |
| 42 | 1015 | 685 (67.5 %) | 76 (7.5 %) | 50 (4.9 %) |
| 999 | 776 | 524 (67.5 %) | 63 (8.1 %) | 39 (5.0 %) |

The ordering `dead > sole_slice_offset > sole_slice_lsb` — the stability claim `0119` stakes
— **holds on every one**, and the rewritable fraction sits in a **4.9–5.5 %** band the
single seed could not have shown.

**KNOBS — the axis a seed sweep never leaves, and the one that actually stops this
instrument.** At the four curated presets, `--count 20`, seed 7:

| preset | verdict |
| --- | --- |
| `arithmetic-heavy` | runs; **74.5 %** read nowhere, **5.3 %** rewritable — the finding holds and strengthens |
| `structured-emission-max` | **floor, exit `2`** — `case_mux_*` under the structured-emission surfaces |
| `deep-hierarchy` | **floor, exit `2`** — multi-module files, where a name is not unique |
| `sv2023-upopts` | **floor, exit `2`** — the `__u` soft-union overlay |

**Three of four refused to publish, and that is the instrument working.** A regex census
without the oracle would have printed a number for each.

**EVERY DISAGREEMENT MEASURED IS ONE-DIRECTIONAL, AND THE FLOOR NOW SAYS SO.** All of them
are `missed` — verilator warned, the parse predicted nothing — never `extra`. The parse
**over-credits reads**, so where it is wrong the census **under-counts** and cannot invent a
warning. That is the benign direction, and it means the published figures are lower bounds
rather than possibly-inflated ones. **Both directions remain reachable**, so the message
reports what happened rather than asserting the reassuring case, and `--self-test` rows
`S16`/`S17` construct one of each.

## Honest limits

- **KNOBS ARE A LIMIT, AND THEY ARE THE BINDING ONE.** Every published figure is at
  **default knobs**; the instrument runs at `arithmetic-heavy` and floors at three of the
  four curated presets (table above). This bullet used to name a `(seed, count, strategy)`
  triple and omit knobs entirely — an understatement corrected at `.1a`, which is also the
  leaf that measured it. Widening the parse is deliberately **not** done here: a bounded
  instrument that knows its bound is worth more than one that guesses past it.
- **It measures the corpus it generated.** Every figure is a property of one
  `(seed, count, strategy, knobs)` tuple and moves as the generator grows. The re-run is one
  command, which is the point of shipping it rather than a table.
- **`--strategies all` has three independent columns, not four.** `graph-first` is a
  deprecated alias for `interleaved` (`src/config.rs`, `book/src/construction-strategies.md`),
  so those two columns are the same corpus measured twice — verified byte-identical at seed
  7, `n=20`, every `.sv` file. The instrument runs it because the strategy is still a legal
  CLI value; a reader must not read the fourth column as corroboration.
- **A shape is classified from the emitted text, not from the IR.** The two are not the same
  predicate, and the gap is itself a finding this instrument produced rather than resolved —
  see `UNUSED-BITS-OF-SIGNAL.3`.
