# `scripts/static_fold_pass_attribution.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md)
Part 1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**which post-construction pass re-creates a condition the builders were constrained to
avoid.** `dynamic_decision_operand_prob`
([`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md))
removes every constant decision operand **at the builders** — proved directly by
`dynamic_decision_operand_never_builds_a_constant_decision_operand` in `src/gen/cone.rs`.
A residue still reaches the finished module, because `finalize_generated_module` runs
cleanup passes that can canonicalize a structurally dep-bearing but **semantically**
constant operand back into a `Node::Constant`. This mode says *which* of them do it.

**THE ANSWER IS TWO PASSES, NOT FOUR.** Measured `2026-08-30`, 3 motifs × 3 strategies ×
8 seeds:

| configuration | control | treated |
| --- | --- | --- |
| baseline (all four candidates active) | 258 | **5** |
| disabled: `fold_proven_gates` | 262 | 5 |
| disabled: `flatten_posthoc_associative_gates` | 258 | 5 |
| disabled: `fold_mixed_associative_constants` | 258 | 5 |
| disabled: `merge_equivalent_gates` | 327 | 5 |
| **only `fold_proven_gates` active** | 327 | **5** |
| only `flatten_posthoc_associative_gates` active | 369 | **0** |
| only `fold_mixed_associative_constants` active | 369 | **0** |
| **only `merge_equivalent_gates` active** | 262 | **5** |
| all four disabled | 369 | **0** |
| `{fold_proven_gates, merge_equivalent_gates}` disabled | 369 | **0** |

`fold_proven_gates` and `merge_equivalent_gates` are each **individually sufficient**;
the other two are **not causes at all**. The minimal disabling set is those two, and it
reaches the same `369 / 0` as disabling all four.

## Why a verdict cannot answer this — the part worth carrying past this instrument

The first attribution published from this experiment was **wrong**, and so was the second.
Both are recorded here because the instrument exists to make the third answer checkable.

**Wrong answer 1 — inference from `disable one`.** *"Disabling any one pass does not
silence it; disabling all four does"* was read as **four redundant causes**. That does not
follow: the identical observation holds when only **two** are causes, which is the truth.
The discriminating experiment is not `disable one` — it is **`leave one active`**.

**Wrong answer 2 — a green test.** The leave-one-active sweep was then run against the
repository's own pass/fail test, which asserts a **reduction** (`treated < control`).
Disabling a cleanup pass moves **both** arms — the control ranges 258 → 369 across this
table — so the test stays green whether the residue is 5 or 0, and the sweep reported
*"no pass is sufficient"*. A third wrong answer, delivered by a passing test.

Hence the rule the instrument is built on: **the count is the subject; a verdict is not.**
Every configuration is reported as the measured pair `(control, treated)`, never as a
pass or a fail.

**And note why the control moves at all:** these passes both *create* members of the class
(by making an operand constant) and *destroy* members (by folding a foldable gate away
entirely). A design that watched only one arm would have mistaken the second effect for
the first.

## Floors

- **A configuration that prints no measurement is a hard failure (exit 2), never a zero.**
  A missing number and a measured `0` are the same character on a terminal and opposite
  facts, and this instrument's subject is a count that is *legitimately* `0` in four rows.
- `--self-test` (5 rows) asserts every candidate is really named inside
  `finalize_generated_module` — derived from that function rather than remembered — that
  the disable expression targets a real definition, that mutation and restore are
  **delegated** to `negative_control.sh` rather than hand-rolled
  (`scripts/hand_rolled_restore_census.py`'s subject), that an empty cargo output trips the
  floor, and that the measurement regex reads **both** arms rather than one.

## Honest limits

- **NOT a gate.** It builds a binary, mutates a tracked file and shells out to `cargo`;
  the exit code is instrument health, never repository compliance. Nothing re-runs it.
- **The numbers are a property of the fixture**, which forces one block motif at a time at
  probability `1.0` — not of ANVIL's default population. `UNUSED-BITS-OF-SIGNAL.4a1a` owes
  the share on the real corpus, and must not reuse this table's `5`.
- **The candidate set is the four passes `finalize_generated_module` runs**, floored at
  `S1`. A cleanup pass added elsewhere in the pipeline would be outside it, and the floor
  would not notice — it asserts the candidates are present, not that the set is complete.

## Invocation

```bash
python3 scripts/static_fold_pass_attribution.py --self-test   # 5 rows, no build needed
python3 scripts/static_fold_pass_attribution.py               # the full table above
python3 scripts/static_fold_pass_attribution.py --quick --json # baseline + leave-one-active
```
