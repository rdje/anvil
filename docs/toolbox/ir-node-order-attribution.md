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

**The population is an INTERVAL, not a point estimate** — `.1` published one window's
figure as the population and `.1a` corrected it. Default knobs, `generate_module` (the
flat DUT lane), three windows of 40 seeds, `2026-09-01`:

| window | modules | violating gates / gates | rate | operand kinds |
| --- | --- | --- | --- | --- |
| `0..40` | 35 / 40 | 197 / 37,809 | 0.521 % | 197/197 `Constant` |
| `40..80` | 36 / 40 | 164 / 40,278 | 0.407 % | 164/164 `Constant` |
| `200..240` | 32 / 40 | 179 / 35,792 | 0.500 % | 179/179 `Constant` |

**0.41–0.52 % of gates, in 32–36 of 40 modules**, exactly one violating operand per
violating gate. The partition that replicated is the one safe to state flatly:
**540 of 540** violating operands across all three windows are `Node::Constant`.

**The attribution.** One pass is necessary: disabling
`fold_mixed_associative_constants` takes the class **197 → 0** while the gate
denominator holds at **37,830** against the baseline's 37,809 — the class moved, the
population did not. Three passes reduce it without closing it —
`fold_proven_gates` (197 → **29**), `merge_equivalent_gates` (→ **178**),
`flatten_posthoc_associative_gates` (→ **193**) — and eight return the baseline with
numerator **and** denominator identical to the byte.

**And the pass whose comment carries the claim is the one pass measured not to break
it.** Disabling `compact_node_ids` *raises* the count to **250 of 46,526**; run alone it
produces **0 of 44,014**. On this population it is a **net** remover of **53** — the word
is load-bearing, because 250 − 197 is a difference between two graphs and what it measures
is `removed − created`, not `removed`. Neither arm can exclude its creating one while
removing another; that it cannot is a reading of its monotone remap, not a measurement.
**Ruled at [`0127`](../decisions/0127-the-invariant-is-false-nothing-depends-on-it-and-the-weaker-true-one-is-gated.md):**
the comment is narrowed to the monotonicity the pass really guarantees, both renumbering-shaped
treatments are refused with their measured numbers, and the weaker invariant that *is* true —
*operands precede their gate unless the operand is a `Constant`* — is gated instead.

**The producer is a value-keyed dedup table handing back the newest duplicate — NOT an
append.** `.1` published *"a value the arena does not hold is appended at its end"*, which
is `intern_constant`'s minority branch; `max_ast_instances` defaults to **1**, so the
**reuse** branch fires whenever a constant of that `(width, value)` already exists, and it
appends nothing. `--attribute-intern` measures the split at the call site:

| of 505 aggregate installs | count |
| --- | --- |
| returned id **outranks** its gate | **279** |
| … via a fresh append (`is_new=true`) | **35** (12.5 %) |
| … via dedup-table **reuse** (`is_new=false`) | **244** (87.5 %) |
| … reuse where the key has **>1 instance** | **228** |
| … reuse returning the **highest** id of its key | **244 of 244** |

`intern_constant`'s reuse branch returns `vec.last()`, and `rebuild_instance_tables` — run
by `fold_proven_gates`, `merge_equivalent_gates`, `fold_mixed_associative_constants` and
`compact_node_ids` — repopulates `const_instances` from the arena in **ascending id order
without applying the cap**, so `last` is the highest id. A table keyed by *value* has no
notion of *position*, so it hands a gate a node the gate could not have read when it was
built. **`197 of 197 operands are Constant` is satisfied by both branches**, which is why
`.1`'s evidence could not separate them — `0122` §(D)'s failure, one level down.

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
the run exits `2`; no unmeasurable arm ever prints a digit. **Every child carries
`CHILD_TIMEOUT_S`** and a timeout raises the same floor: on this workstation a freshly
built binary can stall **before `main`** at zero CPU while `syspolicyd` validates it
([`0126`](../decisions/0126-a-freshly-built-binary-can-stall-before-main-and-a-gate-cannot-tell.md)),
and that record names loops which shell out without a deadline as unprotected without
enumerating them — this was one, running `cargo test` 32 times per sweep. It is not
hypothetical: the first `0..40` window run above **floored at `EXIT 124`** rather than
reporting a smaller number. A multi-pass disable
expression is the **product** of its substitutions, so a part matching nothing zeroes
the count and trips `negative_control.sh`'s exit-9 no-op refusal — every requested
disable must land. `--self-test` (8 rows) derives the candidate set from
`finalize_generated_module` in **both** directions: S1 that every candidate is called
there, S6 that it calls nothing outside the candidates and the declared read-only
exclusions, so a pass added tomorrow fails the floor instead of being silently left
out of the experiment. S8 holds the intern probe's substitution against the call site
verbatim, so a refactor there fails the floor rather than silently measuring nothing.

**Honest limits.** **NOT a gate** — it builds, mutates two tracked files and shells out
to `cargo`; the exit code is instrument health, never repository compliance, and
nothing re-runs it. The population is the **flat** lane at default knobs;
`hierarchy_depth > 0`, the non-default knob profiles and the microdesign / frontend
lanes are unmeasured. A leave-one-active arm disables `compact_node_ids` too, so its
denominators (49,577 gates) are a different graph from the baseline's — the arm answers
the isolation question and is not comparable to the baseline row cell by cell.
**`--attribute-intern`'s install counts and the census's surviving count are different
populations** — the pass runs three times per module and later passes remove some — so
they are printed side by side and never differenced.

## Invocation

```bash
python3 scripts/ir_node_order_attribution.py --self-test   # 8 rows, no build needed
python3 scripts/ir_node_order_attribution.py               # the 32-configuration table
python3 scripts/ir_node_order_attribution.py --quick        # baseline + leave-one-active
python3 scripts/ir_node_order_attribution.py --only merge   # restrict the per-pass arms
python3 scripts/ir_node_order_attribution.py --attribute-intern   # the branch split
python3 scripts/ir_node_order_attribution.py --seed-start 40      # move the census window
```
