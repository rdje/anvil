# `scripts/dead_signal_attribution.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md)
Part 1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**which emitted form produces a signal the text reads nowhere** — the dominant
`UNUSEDSIGNAL` class, and the half of the problem
[`0119`](../decisions/0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md)
sized without explaining. Its sibling
[`unused_bits_census.py`](unused-bits-census.md) classifies a warned signal by its
**consumer shape in the text**; this one asks the question the text cannot answer — *what
reads it in the IR, and why did that reader not name it?*

**IT ALSO PUTS THE TWO PREDICATES SIDE BY SIDE**, which is what
`UNUSED-BITS-OF-SIGNAL.3` was opened for: ANVIL's Rule-18 audit logs `orphans=0` for a
module `verilator --lint-only -Wall` reports 27 dead signals in, and nothing in the
repository had ever compared them on one artifact.

**THE ANSWER IS ONE FORM.** Measured `2026-08-30`, verilator 5.046, 40 modules one per seed
at seeds 1–40, default knobs: of **591** read-nowhere signals, **586 (99.2 %)** are gate
nodes every one of whose IR readers is a **statically folded** `case_mux` or `casez_mux`;
**0** have a live reader; **5** are flop `Q` registers, which are not gate nodes at all. The
ruling is [`0120`](../decisions/0120-a-statically-folded-case-arm-is-used-in-the-ir-and-dead-in-the-text.md).

## What makes its numbers trustworthy

**THE IR AND THE ARTIFACT COME FROM ONE SOURCE.** Both are pulled from a single `anvil-mcp`
session per seed: `analyze query=node_drivers` yields the IR graph and
`resources/read anvil://artifact/<run_id>/sv` yields the very SystemVerilog that IR
describes. Nothing is generated twice, so there is no *"did the corpus match the IR?"*
assumption available to be wrong about — the usual failure mode of an instrument that joins
a graph to a file. The analysis's own `artifact.sv.bytes` hint is asserted against the
resource's length as a second witness that the two came from one run.

**THE NODE-TO-NAME JOIN IS VERIFIED, NEVER ASSUMED.** The emitter names a gate
`<kind>_<per-kind counter>` walking nodes in id order (`build_names`, `src/emit/sv.rs`), so
emitted declaration order and IR node order coincide. That is a *property*, and the
instrument re-derives it on every file rather than trusting it: it pairs the two sequences
positionally and requires, for every pair, that the declared name's kind prefix matches the
IR op **and** that the declared width equals the IR width. A mismatch is a floor at exit
`2`, because a misaligned join attributes every warning to the wrong gate while looking
perfectly tidy.

**AND THE JOIN CANNOT BE A NAME REPLAY, WHICH IS ITSELF A FINDING ABOUT TWO SHIPPED
SURFACES.** `analyze`'s `gate_op_str` collapses `GateOp::ForFold { kind, .. }` to
`"for_fold"` while the emitter mints `for_fold_xor` / `for_fold_or` / `for_fold_and` /
`for_fold_add`. A name replayed from the analysis op is therefore **wrong for exactly that
family and right for every other** — measured on `mod_7_0000`: 32 of 1,438 gate names, all
`for_fold_*`. That is the silent, partial failure a positional-and-verified join does not
have, and it is why this instrument does not take the shorter route.

**TWO INDEPENDENT DERIVATIONS OF THE SAME SPLIT, PRINTED TOGETHER.** *Statically folded* is
read off the emitter's own condition in the **IR** (a structured op whose operand 0 is a
`Constant`) and, separately, off the **text** (a folded gate carries a plain `assign` where a
live one carries an `always_comb` block). The report states whether they agree. Measured on
the 40-module corpus they agree exactly: 1,296 of 1,296 folded gates emit as a plain
`assign`, and 0 of 2,424 live ones do.

**AND THE CROSS-CHECK WITH THE OTHER INSTRUMENT IS ONE COMMAND**, which is why the corpus is
kept rather than cleaned up. Run `unused_bits_census.py --corpus` on it and the population
must match before any attribution means anything; on the published corpus both report
**907** warnings, **591** `Signal is not used` and **316** `Bits of signal are not used`.

## What it refuses to do

**IT DOES NOT RECOMPUTE `count_orphan_gates`, AND SAYS SO WHERE THE NUMBER APPEARS.**
`node_drivers` carries node-to-node operand edges only, while that predicate also credits a
flop `D`, an output drive root and a child-instance input binding as consumers — none of
which is a node. So *gate nodes with no node reader* is an **upper bound**, reported as one:
**793** of 37,797. The figure beside it is what makes the bound usable — **0** of those 793
are also text-dead, so every one is read in the emitted text, hence held by one of those
three non-node consumers, hence `used`. `orphans = 0` is thereby **derived over the emitted
graph** rather than echoed from the generator's log line.

**IT DOES NOT FORCE THE NON-GATE REMAINDER INTO THE GATE STORY.** Five warned signals are
flop `Q` registers. They are a different emitted form and are outside `count_orphan_gates`'
population by construction, so they get their own named split rather than a bucket that
flatters the headline. Their class name is derived from the emitter's own name minters (via
`unused_bits_census.derive_signal_kinds`), and an unrecognised leaf form is a floor — never
an unattributed row.

## Output

Per corpus, in this order: the **denominators** (modules, IR nodes, gate nodes, declared
signals, warnings split into Verilator's two classes); **the two predicates side by side**
with the upper-bound caveat and its discharging sub-count; **what reads a read-nowhere
signal in the IR**, by reader op and whether that reader is a static fold, with the
all-static / any-live / not-a-gate split; **the non-gate remainder, named**; **the producing
form counted on its own** (how many structured gates are emitted, how many are statically
folded) and the same split re-derived from the text with an explicit agree/disagree verdict;
and worked **examples** naming the dead signal, the gate that reads it in the IR, its operand
position, and that gate's actual emitted line — so a reader checks the classification rather
than trusting it. `--json` emits the same per-module, sorted.

**24 rung-R1 `--self-test` rows**, over constructed payloads — no file is mutated
([`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md) rung R1). `D1` is
the load-bearing pair: a `case_mux` with a constant selector is a static fold and the same
gate with a live selector is not, which is the distinction the whole attribution turns on.
`D3a`–`D3c` show the join's verification able to **fire** three ways (a reordered op
sequence, a width disagreement, a missing node), each discriminating the floor's own reason
rather than only its exit code. **`D3d` is the honest limit, constructed rather than
asserted**: two nodes identical in op *and* width can be swapped invisibly, so the row
requires the join to stay silent and the bound is measured instead of rotting into a claim
that the verification is total. `D6` requires verilator itself to agree that the fixture's
dropped arm is the dead one, so `D5` is not this parser's opinion of itself. `D7a` and
`D8c` are the floors: an empty seed set exits `2`, and an unrecognised leaf form refuses
rather than under-counting silently. **`D9a`-`D9c` guard the knob axis**
(`UNUSED-BITS-OF-SIGNAL.4a3a`): the default arm sends **no** `config` at all, so its request
is byte-for-byte the one that produced `0120`'s figures and a re-run reproduces them rather
than resembling them; a knob arm rides its config on the **same** request, so the *"the IR
and the text came from one call"* property survives the new axis; and the derivation is
floored on the **value** rather than on `--dump-config`'s exit code, because a config that
silently came back at the default would publish the control under a treated label.

**NOT A GATE.** Absent from `scripts/check_doctrines.sh`; its exit code is instrument
health, so a corpus with 591 dead signals exits `0` while a tripped floor exits `2`. It
cannot be a doctrine under `DOCTRINE_ENFORCEMENT.md` §4(3)/(4)/(7): it builds a binary,
writes a corpus, and shells out to a tool ANVIL does not vendor.

**Cost:** `--seeds 40` measured **2m09s – 4m47s** across three runs on `2026-08-30` with the
binary already built. Wall-clock, so labelled nondeterministic and quoted as a range rather
than a figure — the spread is host contention, not the instrument. `--self-test` is under a
second and needs no corpus.

## Honest limits

- **IT REACHES MODULE INDEX 0 AND NOTHING ELSE, AND THAT IS A PROPERTY OF THE SHIPPED
  SURFACE.** MCP `analyze` regenerates from `(seed, knobs)` with a fresh `Generator`, so
  there is no way to ask it for module 3 of a `--count 40` run — the RNG stream that
  produced that module is a function of the 3 modules before it. The corpus is therefore
  **one module per seed**, and the attribution **cannot** be taken over the multi-module
  corpus `0119` published from. What makes this acceptable is stated rather than assumed:
  the population is cross-checked against `unused_bits_census.py` on the identical corpus,
  and `0119`'s ordering claim holds on this structurally different construction too. The
  dead share reads **65.2 %** here against `0119`/`.1a`'s **66.6–71.7 %** band on the other
  construction; the ordering transfers, the exact share is a property of the corpus.
- **`--slice-read-source-prob` (`.2a`) IS A SECOND KNOB, COMBINABLE AND DERIVED THE SAME WAY. THE KNOB AXIS IS ONE KNOB, NOT A PRESET SWEEP.** `--decision-operand-prob P` runs the
  corpus at `dynamic_decision_operand_prob = P`, with the full `Config` **derived through
  `anvil --dump-config`** rather than hand-written — the rule `scripts/hunt_sweep.py`
  records, because a hand-built config naming a key wrong emits output byte-identical to the
  default and exits `0`. That is the *only* knob axis it has. The four curated **presets**
  remain unswept: its sibling census floors at three of them
  ([`unused_bits_census.md`](unused-bits-census.md)) and this instrument shares that census's
  parse, so it inherits the same bound. No figure here should be read as covering a preset.
- **THE TWO ARMS ARE DIFFERENT CORPORA.** Raising the knob draws from the RNG, so the treated
  modules are not the control modules with one property changed — they are different designs.
  Compare shares, not raw counts, and say which arm produced a number. It is the same trap
  [`static_fold_residue_census.py`](static-fold-residue-census.md) prints beside its own
  comparison.
- **THE JOIN IS BLIND TO A PERMUTATION WITHIN A RUN OF IDENTICAL `(op, width)` NODES.**
  Measured as `--self-test` row `D3d`. Such a permutation cannot arise from the emitter as
  written — `build_names` walks nodes in id order — so the exposure is to a future emitter
  change that reorders declarations, and it would be caught only where the reorder crossed
  an op or width boundary.
- **A dead signal is attributed to its READER, which is where the reference was dropped, not
  to whatever built it.** The instrument says *this arm lost a statically resolved `case`*;
  it says nothing about why a constant selector was interned there in the first place. That
  is upstream of emission and is `UNUSED-BITS-OF-SIGNAL.4`'s question.
