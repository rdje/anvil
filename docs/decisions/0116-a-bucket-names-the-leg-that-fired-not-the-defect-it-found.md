---
id: a-bucket-names-the-leg-that-fired-not-the-defect-it-found
title: A census bucket names **which leg fired**, never **what is wrong** — so a leaf scheduled on the buckets is scheduled on the detection method, and the repair is decided by something the instrument never reported
answers:
  - "why did my repair leaf inherit the wrong class from the leaf that opened it"
  - "what is the difference between a census bucket and a defect cause"
  - "how do i schedule repairs off a census without inheriting its blind spot"
  - "why does one bucket contain two different defects"
  - "how do i earn a classification label instead of pattern-matching it"
  - "is summing a partition against its own headline a real floor"
  - "what makes a floor a by-construction pass"
  - "how many of the reverify paste-fidelity fields are actually an escape defect"
date: 2026-08-29
status: accepted
tags: [knowledge-map, claim-verification, measurement, gate-quality, honest-limits, rejected-alternatives]
evidence: "docs/tasks/REVERIFY-EXECUTABILITY.md (`.4a`, this ruling and its measurement; `.1`, which found the escape defect and opened `.4` on it; `.9` and `.6c4`, the two earlier instances of a leaf inheriting a class it had not measured); scripts/reverify_paste_fidelity_census.py (the buckets, the cause partition and its twelve self-test rows); docs/decisions/0114-an-expectation-annotation-states-a-dated-observation-not-a-prediction.md (the sibling rule about a field's ANNOTATION, where this one is about its CLASSIFICATION); docs/decisions/0115-a-predicate-keys-on-a-referent-the-tree-resolves-not-on-a-vocabulary.md (the same failure one level down, in a predicate's needle set rather than in a leaf's class); docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md (§(c), a predicate that passes the one case it was built for is measuring nothing)"
reverify: "python3 scripts/reverify_paste_fidelity_census.py; echo census-exit=$?; python3 scripts/reverify_paste_fidelity_census.py --self-test; echo self-test-exit=$?   # READ THE TWO TALLY LINES TOGETHER, which is the whole of what this record says: buckets names WHICH LEG FIRED and causes names WHAT IS WRONG, and they do not divide the same set the same way. EVERY LEG SITS BEFORE THIS COMMENT, because a reverify: is ONE LINE and a shell comment runs to end of line — 0115's class, applied to this record. Both echoed exits must read 0. THE STABLE CLAIMS, which are what an annotation is for (0114): the two tallies DISAGREE about how the defects divide, so a bucket cannot stand in for a cause; the cause partition is EXACT rather than a shape match, floored at rows S7 and S8, which require unescaping to HEAL an ESCAPE field and require a PROSE field to carry no escape at all; MIXED stays REACHABLE on a corpus where it reads 0, floored at row S9, so a field carrying both defects can never be absorbed into ESCAPE unannounced; and row S12 gives the partition sum a real firing path, without which it is the by-construction pass TOOLBOX.md section 10 refuses to print as fits. DATED OBSERVATIONS, never expectations, AND TAKEN AGAINST THE RESULTING TREE rather than the one this leaf started from: on 2026-08-29, with this record landed, the census reads 13 of 160 fields not pasteable, buckets BOTH 5 PARSE 8 WRAPPER 0, causes ESCAPE 6 PROSE 7 MIXED 0, and --self-test 12 of 12. THIS RECORD'S OWN OBSERVER EFFECT, STATED RATHER THAN LEFT TO FALSIFY IT ON THE FIRST RE-RUN: it is itself a fact card with a reverify:, so it adds exactly 1 to the denominator and 0 to every class — its own field is pasteable, which is the leg REVERIFY-EXECUTABILITY's acceptance requires of anything that tree publishes. Every figure above FALLS as .4b and .4c repair the corpus, and falling is the intended direction."
---

# 0116 — `REVERIFY-EXECUTABILITY.4a`: the leaf was registered for one cause and the corpus has two

## Context

`REVERIFY-EXECUTABILITY.1` was registered to repair one `reverify:` that ran a deleted script.
While repairing it, a second and independent defect turned up that no leaf had named: the
field's `bash -c` wrapper was escaped for a **YAML double-quoted-scalar unescape that no
consumer in this repository performs**, so it never became a command at all. `.1` built
[`scripts/reverify_paste_fidelity_census.py`](../../scripts/reverify_paste_fidelity_census.py)
to size that class and opened `.4` to repair the rest of it.

The census reports two legs, either of which is sufficient:

- `PARSE` — `bash -n` on the stripped text **refuses**;
- `WRAPPER` — the command region carries `-c` followed by an escaped quote, so the escape was
  certainly meant as a delimiter. This leg exists because `PARSE` alone under-counts: `0051`'s
  published field parsed and still could not run.

`.4` inherited `.1`'s class along with `.1`'s worklist, which is the cheapest thing a leaf ever
does. Its Goal said *"repair the `reverify:` fields that cannot be pasted verbatim"* and its
Acceptance described exactly one defect — *a field escaped for a YAML unescape that no consumer
performs is broken on the day it is written*.

## Decision

**A bucket names the leg that fired. A cause names the defect. Where a census exists to
schedule repairs, it must emit the cause, and a leaf may not be ordered on the buckets alone.**

`.4a` read all thirteen fields that survive `.9` in full, and the headline covers **two**
defects rather than one:

- **6** carry the escape layer `.4` was registered for;
- **7** carry **no escape anywhere**. They fail because unquoted **prose sits in the region the
  shell executes** — a parenthetical gloss, a *"then lint that with …"*, an explanatory clause
  after a semicolon — with no `#` in the field at all.

The second is the **mirror** of the class `REVERIFY-EXECUTABILITY.6` repaired rather than a
variant of `.1`'s: there, a command written *after* the first `#` is never reached; here, prose
written *before* it is run. The two take different repairs — drop the escape layer, versus
introduce a comment region and move the prose behind it — so a batch that treated the thirteen
as one worklist would have applied the wrong one to seven of them.

The census could not have said this, and that is a fact about what a bucket *is* rather than a
criticism of the instrument. `PARSE` means *`bash -n` refused*, which is equally true of both
defects. **The detection method and the defect are different questions, and they coincide often
enough that nobody notices when they stop.**

### (a) The label is earned by an experiment, never by a pattern

*"The command region contains a `\"`"* is a **shape**. The claim the label `ESCAPE` makes is
strictly stronger: that removing the escape layer **heals** the field. Asked that way, the
partition is exact — replacing every escaped quote with a real one makes **all 6** parse and
**none** of the 7 — so the counterfactual unescape is necessary and sufficient on this corpus
and the two classes provably do not overlap.

A field carrying an escape that is *not* why it fails therefore lands in a third label,
`MIXED`, rather than being absorbed into the first. `MIXED` reads **0** today. That is a
**measurement**, not a branch designed out of existence, and it is floored by a constructed
fixture (`0047` rung R1) so the branch stays reachable on a corpus where it is empty — the
*delete the subject and re-run* test `DOCTRINE_ENFORCEMENT.md` §9 requires of any
coverage-shaped predicate.

### (b) A floor over a partition the same predicate produced is a by-construction pass

Summing `ESCAPE + PROSE + MIXED` against the unpasteable headline looks like the denominator
assertion this repository asks for everywhere. **On its own it is not one.** The cause function
returns nothing on exactly the fields the buckets already call clean, so the two sides cannot
disagree, and the sum would print the manufactured `fits` that
[`TOOLBOX.md`](../../TOOLBOX.md) §10 refuses — *a clause satisfied by the arithmetic that built
it*.

What gives it a firing path is a **declared label set**: the tally counts only the labels in
`CAUSES`, so a classifier that ever returns an undeclared label — or nothing, for a field the
buckets already flagged — drops a row and the sum breaks. Row `S12` fires it on a constructed
row list.

**The general check takes one line and belongs before the floor is written:** ask what would
have to change for it to go red. If the answer is *nothing*, it is a restatement wearing a
floor's clothes.

## Consequences

- `.4` is split: `.4a` is this reading, `.4b` repairs the 6 whose cause is the escape layer,
  `.4c` the 7 whose cause is prose. The worklist for each is the **cause** column, re-derived by
  the census rather than carried.
- **This is the third instance of the same shape in one tree, which is what makes it a record
  rather than an anecdote.** `.6c4` published an ordinal for the doubled-backslash class by
  counting the repairs it remembered instead of measuring the class. `.9` was registered on an
  acceptance asserting its class *"pastes, runs, exits `0` and matches nothing"* and measured
  that **10 of its 11** fields fail loudly instead. Every one was found by reading the
  population, and none by a mechanism.
- **A leaf inherits its predecessor's class for free, and its predecessor's blind spot with
  it.** The inheritance is usually right, which is exactly why it is not checked.
- **The honest limit stays where `.1` put it.** `UNFLAGGED` still means *neither cheap leg
  fired*, never *the command runs*; the cause partition classifies the **flagged** set and
  changes nothing about the headline's status as a lower bound. Whether anything should
  **execute** the corpus is `REVERIFY-EXECUTABILITY.3`'s open question, untouched here.
- **This is not a gate and must not become one.** It is a partition inside an instrument whose
  exit status reports instrument health, and `.3` rules on watching the class first.
