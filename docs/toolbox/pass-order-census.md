# `scripts/pass_order_census.py`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a published `runs last` claim the executed pass order contradicts.** The tenth
structured surface made `src/config.rs`'s *"the pass runs last"* false for
`casez_mux_if` — it runs **ninth of ten** — and the idiom is repo-wide, so the question
is *which* of them the order contradicts rather than whether one sentence is wrong. That
is a **join**, not a reading: the order is derived from `src/gen/mod.rs` and the subject
of a sentence is read off the declaration, call site or filename it belongs to.

**Nothing about the chain is written down here.** The pass chain is the ordered
`crate::ir::<m>::annotate_<f>(` sequence, taken per lane and asserted equal on every pass
**both** lanes run — `generate_design` also runs `param`, which is reported as lane-only
rather than treated as a disagreement. The **projection** sub-chain is that chain
restricted to single-`self.cfg`-guarded passes whose knob the **binary** reports as a
structured-emission surface (`--profile structured-emission-max --dump-config`), plus the
version-gated member, whose name is read out of `src/config.rs`'s own
`VERSION_GATED_EMIT_SURFACE` definition rather than re-typed — a fourth hand-written copy
of the set `STRUCTURED-EMISSION-EXPANSION-2.3` reduced to one derivation. The **aliases**
a sentence may use (`the cone pass`, `the tenth pass`) are generated from the derived
chain, so a new surface is covered on arrival.

**IT IS LINE-BREAK BLIND BY CONSTRUCTION, WHICH IS THE ONE LESSON IT INHERITS.**
`STRUCTURED-EMISSION-EXPANSION-2.3a` measured that `reverify_knob_presets.py --spread` is
**line-keyed** and that **four** of its class's source defects hid behind a single line
break — a claim whose subject ended one `///` line and whose predicate began the next.
This census therefore strips comment prefixes and joins the whole file into one string
*before* it matches anything, and `S8` asserts a claim split across three comment lines is
still one site.

**THE RULING IT ENCODES IS A JUDGEMENT AND IS STATED AS ONE.** `last` denotes a position
in a total order; a reader cannot recover *"last among the six passes I exclude"* from it,
and a parenthetical reason (`(after cone_function)`) explains **why** a pass sits where it
does without narrowing **what** `last` claims. So a site is `CONTRADICTED` when its
subject is not the last member of the scope its own sentence names — the projections when
it says *"of the ten"*, the whole chain otherwise, and the subject's own family when it
says neither (`case_qualifier` is the corpus's own counter-case: *"not a tenth projection:
a qualifier decorates the statement the emitter writes anyway"*, and its `runs last` is
true). The repair is never to promote a sentence to the absolute reading — that is what
would make the genuinely relative ones wrong — but to state the relative claim it needs.

## Output

The derived chain with each pass's guard and whether it is a projection; the site count by
layer; then every `CONTRADICTED` and `UNATTRIBUTED` row with its subject, **the evidence
token that produced that subject**, and whether it is gated or report-only.

**`--check` judges only STRUCTURALLY-attributed sites, and that scoping is measured rather
than cautious.** An `item` / `call-site` / `file` subject is read off a declaration, a
call, or a filename. A `prose` subject is the nearest pass name in the sentence, and in
this corpus the name beside the idiom is routinely the *sibling being excluded* rather
than the subject — `book/src/knobs.md`'s nested-generate entry names
`generate_loop_emit_prob` inside the very clause whose subject is `nested_generate_loop`.
Two rules cut that class before the gate ever sees it: a declaration **outranks** a name
mentioned in its own doc comment (every `(after `mux_if`)` here names the predecessor, and
reading it as the subject inverts the fact being checked), and `this pass` / `that one` is
**anaphoric**, so prose attribution is refused there rather than guessed. What survives is
still reported — never silently dropped — and is read by a person.

**`--check` is also scoped to the layers whose contract permits a repair** — `src/`,
`tests/`, `book/src/` and the live root documents. `docs/tasks/` is layer-B history,
`DEVELOPMENT_NOTES.md` is an append-only ledger, and `docs/decisions/` takes additive
corrections only ([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)),
so a check that demanded edits there would be demanding a doctrine violation.

**The census counts ITSELF, and the layer table is where that is made harmless.** This
record and the instrument's own source both contain the idiom — a negative-control table
quoting the mutation, and a regex literal — so they appear as sites. `scripts/` is
classified `tooling` rather than `live` **for that reason and not for tidiness**: without
it the check gates its own source, and a check that can fail a commit on the text it was
written to read is not a check. `S11a` asserts the classification and `S11b` pins the
repairable set to `source` / `book` / `live` exactly.

**Three outcomes, never two:** `0` healthy, `1` a contradicted site in a repairable layer,
`2` **the instrument could not run** — the lanes disagree on a shared pass, a
structured-emission knob has no call site, the binary would not answer, or
`VERSION_GATED_EMIT_SURFACE` is gone. A derivation that cannot be made is never reported
as a clean tree.

**26 rung-R1 `--self-test` rows** over a constructed fixture chain: `S3` holds *last
projection* and *last pass overall* apart as different facts, `S7` fires on a wrong
projection **count** even when the subject is right, `S9`–`S9d` pin the attribution
precedence in both directions (a declaration beats a named predecessor; prose still works
where no declaration exists; a bare ordinal word is not a subject; an anaphor takes the
structural subject but refuses the prose one), and `S12`–`S15` assert the lane floor —
including that the fixture's lane swap **actually landed**, so a silent no-op cannot be
read as a passing floor.

## Negative controls run at `STRUCTURED-EMISSION-EXPANSION-2.4`

Three, via [`negative_control.sh`](negative-control.md), each reverted:

| Carrier | Mutation | Expected | Observed |
| --- | --- | --- | --- |
| `src/ir/mux_if_emit.rs` | one repaired sentence put back to `runs **last**` | fires | fires, `--check` exit `1` |
| `src/gen/mod.rs` | **the last two projections swapped**, no document edited | fires | fires, exit `1`, naming **9** sites |
| `src/ir/mux_if_emit.rs` | `marks are visible` → `marks are readable` | silent | silent, exit `0` |

The middle row is the one that matters: **no sentence changed and the verdict flipped**,
which is what separates a join against the executed order from a lexical rule over prose —
`DOCTRINE_ENFORCEMENT.md` §9's *delete the subject and re-run* test, applied to the order
instead of the text.

## Registered — and what writing its control found

`STRUCTURED-EMISSION-EXPANSION-2.4a` registered `--check` as the `PASS-ORDER-CLAIMS`
doctrine (`scripts/check_pass_order_claims.sh`), so the driver re-runs it at E3 and E4.
The cost objection was measured rather than assumed: **1.08 s warm, 3.52 s when the crate
must relink**, against `scripts/check_doctrines.sh`'s own **31.02 s**.

**Two defects in this instrument were found by writing its control, not by using it**, and
both are recorded here because the numbers above moved:

1. **The pre-filter was line-break blind — the instrument's own subject, one layer up.**
   `run_census` skipped any file whose raw text held no match, so a claim whose verb ended
   one comment line and whose `**last**` began the next meant the **whole file was never
   scanned**. Control row `B3` could not make the check fire on a mutation that had
   demonstrably landed. Removed; `S8a` now asserts a file whose *only* claim spans a
   comment break still yields a site, and asserts the raw regex does **not** match it.
2. **A declaration outranked a name in SUBJECT POSITION.** A comment in
   `mux_if_emit.rs` reading *"the nested_generate_loop pass runs last"* was attributed to
   `mux_if_emit` — a true sentence reported as a defect. Rows `C1`/`C2` could not be
   written until adjacency decided it: a name with nothing but an optional *"pass"*
   between it and the idiom wins; an incidental mention elsewhere does not (`S9e`/`S9f`).

**The re-derivation against `36a15ab^`** — the fixed instrument run on the pre-repair tree
— reproduces every figure `-2.4` published: **144 sites / 30 files**, **48** non-OK in the
repairable layers, and the **same 48-site worklist** (42 repaired + 6 correct survivors).
What moved is the swap control's own count, corrected above: it names **9** sites, not the
**6** measured with the pre-filter in place.
