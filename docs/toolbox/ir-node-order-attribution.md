# `scripts/ir_node_order_attribution.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md)
Part 1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**the population behind a falsified IR invariant, and which pass produces it.**
`ir::compact::compact_node_ids` justifies its order-preserving remap with a
parenthesised *"(IR invariant)"* — that a `Gate`'s operands always carry a strictly
smaller `NodeId` than the gate itself. `IR-NODE-ORDER-CLAIM.0` measured that false on
the **default** artifact at two seeds; the leaf then said, correctly, that two
instances are not a population and named no producer.

**The population**, measured `2026-09-01` at default knobs over 40 seeds
(`generate_module`, the flat DUT lane): **197 of 37,809 gates (0.52 %)** in **35 of 40
modules**, over **197 of 113,077 operand edges (0.17 %)** — exactly one violating
operand per violating gate, and **197 of 197 of them are `Node::Constant`**.

**The attribution.** One pass is necessary: disabling
`fold_mixed_associative_constants` takes the class **197 → 0** while the gate
denominator holds at **37,830** against the baseline's 37,809 — the class moved, the
population did not. Three passes reduce it without closing it —
`fold_proven_gates` (197 → **29**), `merge_equivalent_gates` (→ **178**),
`flatten_posthoc_associative_gates` (→ **193**) — and eight return the baseline with
numerator **and** denominator identical to the byte.

**And the pass whose comment carries the claim is the one pass measured not to break
it.** Disabling `compact_node_ids` *raises* the count to **250 of 46,526**, so on this
population it **removes 53** violating gates; run alone it produces **0 of 44,014**.
Neither arm can exclude its creating one while removing another; that it cannot is a
reading of its monotone remap, not a measurement, and it is `IR-NODE-ORDER-CLAIM.2`'s
to rule on.

## Output

One row per configuration, each the measured triple
`modules v/n · gates v/n · operands v/n`, then the two derived lists. Counts, never a
pass or a fail: `0122` §(D) records three wrong answers bought by reading a verdict
off this shape of experiment, because a cleanup pass moves **both** arms.

**All three arms are reported, and neither subsumes the other.** `disable one` says
whether a pass is *necessary*; `leave one active` says whether it is *sufficient in
isolation*. Here every one of the 15 leave-one-active arms measures **0**, so nothing
is sufficient alone — `fold_mixed_associative_constants` needs an earlier pass to
create the two same-width constant operands it aggregates. Publishing either arm alone
as *the* attribution is exactly the inference `0122` §(D) records as wrong.

The producing measurement is `ir_node_order_violation_census` in `tests/pipeline.rs`,
which prints the census line this script parses and carries its own floor: it asserts
the **gate and operand denominators**, because a scan that matched nothing reports the
same comfortable `0` as a clean tree. It asserts nothing about the violation count —
that ruling is `.2`'s, and an assertion here would pre-empt it.

**Floors.** A configuration that prints no measurement is recorded `UNMEASURABLE` and
the run exits `2`; no unmeasurable arm ever prints a digit. A multi-pass disable
expression is the **product** of its substitutions, so a part matching nothing zeroes
the count and trips `negative_control.sh`'s exit-9 no-op refusal — every requested
disable must land. `--self-test` (7 rows) derives the candidate set from
`finalize_generated_module` in **both** directions: S1 that every candidate is called
there, S6 that it calls nothing outside the candidates and the declared read-only
exclusions, so a pass added tomorrow fails the floor instead of being silently left
out of the experiment.

**Honest limits.** **NOT a gate** — it builds, mutates two tracked files and shells out
to `cargo`; the exit code is instrument health, never repository compliance, and
nothing re-runs it. The population is the **flat** lane at default knobs;
`hierarchy_depth > 0`, the non-default knob profiles and the microdesign / frontend
lanes are unmeasured. A leave-one-active arm disables `compact_node_ids` too, so its
denominators (49,577 gates) are a different graph from the baseline's — the arm answers
the isolation question and is not comparable to the baseline row cell by cell.

## Invocation

```bash
python3 scripts/ir_node_order_attribution.py --self-test   # 7 rows, no build needed
python3 scripts/ir_node_order_attribution.py               # the 32-configuration table
python3 scripts/ir_node_order_attribution.py --quick        # baseline + leave-one-active
python3 scripts/ir_node_order_attribution.py --only merge   # restrict the per-pass arms
```
