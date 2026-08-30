# `PASS-ORDER-CLAIMS`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is
`scripts/check_pass_order_claims.sh`.

## What it proves

a published *"runs last"* claim whose subject is read **structurally** names the last
member of the scope its own sentence declares, joined against the order `src/gen/mod.rs`
actually executes. **Why it exists, measured rather than imagined:** `src/config.rs`
documented `casez_mux_if` as *"the pass runs last"* — it runs **ninth of ten** — and the
idiom stood at **144 sites across 30 files**, of which **48** in the repairable layers
were non-`OK` and **42 were repaired, across 12 files** (re-derived from a producer at
`STRUCTURED-EMISSION-EXPANSION-2.4d`, which corrected that leaf's published *"10 files"*). Every one had been **true when it was
written**; the tenth surface falsified them all at once, exactly as an eleventh would
falsify the tenth's. That is the shape of the class: a **positional** sentence in prose
next to an **appendable** list in code.

**THIS IS THE FIRST DOCTRINE HERE WHOSE SUBJECT IS AN ASSERTION MADE IN A SENTENCE, AND IT
IS REGISTRABLE ONLY BECAUSE IT IS NOT A PREDICATE OVER PROSE.** The claim was checked at
`-2.4d` rather than assumed: of the other twelve, only `ENUMERATION-PARITY` reads author-written
text at all, and it reads **only inside an `<!--enum:…-->` fence** — a *marked set*, not a
sentence, which is exactly the repair `0037` made when whole-file matching proved vacuous. No
other registered check reads unfenced prose. §9's standing limit is that *nothing here
reads a claim published in prose*, and the one candidate that was tried
([`0075`](../decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md)) fired 3
times for 1 real defect and **gave opposite verdicts to two verbatim copies of one
sentence** — it was reading a claim's neighbours. This check reads neither. The **order**
is derived from one file; the **subject** is read off the declaration a doc comment is
attached to, the annotate call a comment precedes, the `src/ir/<pass>.rs` file it lives in,
or a pass name standing in the sentence's own subject slot — never off what the sentence
means. §9's cheap test for a prose predicate (*find a claim published twice and check both
copies get the same verdict*) is passed **by construction**: two verbatim copies in the
same kind of position get the same subject.

**WHAT IT DELIBERATELY DOES NOT ASSERT, stated here so the summary above cannot be read as
wider than it is.** A claim whose subject can only be guessed from surrounding prose is
**reported and not gated**. That scoping is measured, not cautious: in this corpus the pass
name beside the idiom is routinely the **sibling being excluded** — *"this pass runs last,
so a replication `generate_loop_emit_prob` already claimed is not also nested"* attributes
to `generate_loop` and reports the tenth surface's *own correct sentence* as a defect. Six
such false positives were observed before two rules cut them, and the residue stays
report-only. `control_pass_order_claims.sh` row `C4` asserts that silence: **if it ever
starts firing, this doctrine has begun over-claiming.**

**It is also scoped to the layers whose contract permits an in-place claim repair** —
`src/`, `tests/`, `book/src/` and the live root documents. `docs/tasks/` is layer B,
`DEVELOPMENT_NOTES.md` is append-only, and `docs/decisions/` + `docs/knowledge/` take
additive corrections only
([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)); a gate
demanding edits there would be demanding a doctrine violation. Their residue is
`STRUCTURED-EMISSION-EXPANSION-2.4c`'s subject, owned rather than tolerated.

**Not scope-aware, deliberately**, like `README-GROWTH`, `BOOK-LINK-TARGETS` and
`LIVE-DOC-CONTAINMENT`. A contradicted claim arrives by **reordering a pass**, in a commit
that touches no document at all — which is not hypothetical but the control's strongest
row: swapping the last two projections in `src/gen/mod.rs` names **9** sites with every
sentence untouched. A staged-set filter would be blind to exactly the change this doctrine
exists to catch.

**Cost measured rather than assumed** (§4(7)): **re-measured at `STRUCTURED-EMISSION-EXPANSION-2.4d`, where every one of the three
original single-sample figures moved**: **1.31 s warm** (median of 4 clean samples, against
a published 1.08 s), **3.00 s** when a touched source relinks (published 3.52 s), and the
driver itself **21.48 s uncontended** rather than the published 31.02 s — that denominator
had been taken while two other repositories' drivers were running. **The case the original
argument never measured is the one that matters most: a rebuild after a real source edit was
observed at 97.56 s.** This check runs at pre-commit and this repository's commits routinely
touch `src/`, so *"the cost objection does not apply"* was concluded from the two cheap cases
only. Whether that verdict survives the third is
`STRUCTURED-EMISSION-EXPANSION-2.4f`'s question, not this record's to settle; it stays at
pre-commit until that leaf rules. It resolves the structured-emission knob set
**through the binary**, and **a missing toolchain is a loud failure, never a skip** — the
choice `WORKFLOW-PARSE` makes for its parser and `verify_changes_archive.sh` for its digest
tool. The alternative was to re-derive the set from the `name.ends_with("_emit_prob")` rule
in `src/config.rs`, which would be a fourth hand-written copy of the set
`STRUCTURED-EMISSION-EXPANSION-2.3` reduced to **one** derivation.

**Three outcomes, never two:** `0` clean, `1` a breach naming each site with the ordinal
that refutes it, `2` **the derivation could not be made** — the lanes disagree on a shared
pass, a structured-emission knob has no call site, the binary would not answer, or
`VERSION_GATED_EMIT_SURFACE` is gone. The driver reads any nonzero as `FAIL`, which is
right: a derivation that cannot be made is not a clean tree.

**Negative-controlled by `scripts/control_pass_order_claims.sh`** (10 rows), whose floors
refuse to report at all if the unmutated tree is not silent and refuse to mutate a file the
harness has not saved. **Writing that control found two defects in the census itself** —
a raw pre-filter that skipped any file whose only claim spanned a comment break (the
instrument's own subject, one layer up), and a declaration outranking a pass name in
subject position (a true sentence reported as a defect). Both are recorded in
[`docs/toolbox/control-pass-order-claims.md`](../toolbox/control-pass-order-claims.md),
along with the one published figure the first correction moved.

**Honest limit, stated rather than discovered later:** this proves that the *positional*
claims a check can attribute structurally agree with the executed order. It says nothing
about whether the order is *correct*, nothing about count-in-words claims about the same
set (`STRUCTURED-EMISSION-EXPANSION-2.4b`), and nothing about the layers it exempts.
