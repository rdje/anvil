---
id: until-unblocked-names-an-actor
title: "\"Until unblocked\" named an event with no actor — a blocked node declares its condition as ids, unblocking is performed by the change that satisfies them, and the first NODE-driven assertion exists because the other four are blind to half the collection"
answers:
  - "who promotes a blocked task-tree node when its blocker goes away"
  - "why did a blocked leaf sit unpickable for days"
  - "what is the Unblocked-by field for"
  - "how is a blocker condition made machine-readable"
  - "why is a sealed tree exempt from the blocker assertion"
  - "why are frontier_integrity's assertions row-driven and what does that miss"
  - "what happens when a blocker names an id that resolves to nothing"
  - "can a status-vocabulary check see a tree root"
date: 2026-08-19
status: accepted
tags: [task-tree, workflow, frontier, resumability, gate-quality, honest-limits]
evidence: "scripts/frontier_integrity.py `blocker_violations`, `tree_status_text`, `decision_ids` and its `--self-test` rows B1–B12/S0; docs/TASK_TREE.md *Blocker Rules*, *Current Frontier Rules*, *PNT Selection Rules*; docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md `-4.40` and its Blockers entry; a repo-wide node census (970 records, 472 named by no frontier row, 10 outside the Status Vocabulary, 0 of them row-reachable); decisions 0038, 0056, 0062 §(c), 0068. Measured 2026-08-19 at HEAD df9de23 + this commit."
reverify: "python3 scripts/frontier_integrity.py --self-test; echo self-test-exit=$?; python3 scripts/frontier_integrity.py; echo live-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the live leg was unreachable until REVERIFY-EXECUTABILITY.6c5. THE ROW COUNT WAS ALSO STALE -- it said 29 and the harness has 32; corrected to what it reads. Expect 32 rows, 0 failed, with B1/B3/B5/B7/B10 firing, B2/B4/B6/B8/B9 silent, B11 parsing the field from TEXT and S0 clearing the live tree first; then the live leg exit 0. READ THE ROW NAMES, NOT THE COUNT: the count moves whenever a row is added, and the discrimination is what this record asserts. To watch blocker-discharged name a node, git stash the -4.40 promotion and re-run the live leg -- that stays a READER STEP and is not hoisted, because it mutates the tree and no reverify: may. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0096 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.52`: an event with no actor

## Context

`docs/TASK_TREE.md`'s *Current Frontier Rules* say **"A blocked node stays out of the
frontier until unblocked"**, and its *PNT Selection Rules* say **"pick the first eligible
leaf in that file's Current Frontier"**. Together those make a `blocked` leaf unpickable —
which is correct while the blocker stands, and a trap the moment it does not, because
nothing in the workflow performs the promotion. *"Until unblocked"* names an event and no
actor.

Measured rather than reasoned: `-4.40`'s recorded unblock condition is that a ruling exists.
[`0090`](0090-rule-5s-three-choices-are-applied-per-class-not-per-file.md) and
[`0091`](0091-a-part-is-bounded-at-the-depth-its-own-structure-already-has.md) landed days
ago. It was still `blocked` at frontier order `—`, unreachable by every PNT pass in between,
and **no check said so**. A second instance (`-4.3b3`) was created and discharged inside one
session, which is how the class was noticed at all.

## Decision

### (a) The condition is declared as ids, on the node

A blocked node carries `Unblocked-by:` naming the `docs/decisions/` record ids or task-leaf
ids whose existence or closure discharges it. The *Blocker Rules*' four prose points are
unchanged; this field is the **subject** of the third one, not a copy of the prose — prose is
what no gate could read, which is the whole defect.

### (b) Unblocking is performed by the change that satisfies the blocker

The commit that lands the satisfying ruling, or closes the satisfying leaf, promotes every
node whose `Unblocked-by:` it satisfies — in the same commit. That is the actor the sentence
lacked. Where the satisfying change is in another tree, the field is what makes the discharge
observable from outside.

### (c) The assertion, and its three verdicts

`scripts/frontier_integrity.py` — already a gated leg of `MEMORY-ARCH`, so this runs on every
commit — fails a `blocked` node that declares **no** ids (`blocker-undeclared`), and one whose
ids are **all** satisfied (`blocker-discharged`). A blocker is discharged only when *every* id
it names is, which is the direction that cannot cry wolf.

An id resolving to neither a record nor a declared node is **`blocker-unevaluable`, mapped to
exit 2** — the instrument failing to reach a verdict, never the repository being compliant.
Defaulting an unevaluable condition to *"still blocked"* is precisely the comfortable reading
that let this class survive.

**A sealed tree is exempt by contract, not by silence.** Its nodes cannot be promoted at all
([`0062`](0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) §(c),
[`0038`](0038-changes-md-position-repair-by-pointer.md)), so firing there would demand an edit
the doctrine forbids. `-3.4b` is that case and stays where it is.

### (d) It is the first NODE-driven assertion, and that is the finding under the finding

The four existing assertions walk `rows` and reach a node only through the row that names it.
Measured: **472 of 970 node records — 48.7 % — are named by no frontier row**, so all four are
structurally blind to half the collection. The sharpest instance is the check's *own*
`status-vocabulary` assertion: **10** live nodes carry a status `docs/TASK_TREE.md` does not
define, and it reaches **0 of them**, because every one is a tree root or a container that
appears in no row. That repair is `-4.53`'s; what this record fixes is the shape — a property
of a node is asserted over nodes.

## Consequences

- **`-4.40` is promoted** to `pending` at frontier order `40`, and the gate was shown red on
  it before and green after. A check that has only ever fired on a fixture is not known to
  fire.
- **The subject is now empty, and that is stated rather than discovered.** After the promotion
  no non-sealed tree holds a `blocked` node, so the assertion is silent on the live tree and
  its subjects live in `B1`–`B12`. It has *had* a subject —
  [`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md)'s test is met by
  the red run, not by the fixtures.
- **`tree_status_text` is one reader with two callers.** `check_live_doc_containment.sealed_trees()`
  measured the same Metadata field with its own regex; it now calls this one, because two
  readers of one field is what `feedback_full_factorization` forbids.
- **Honest limit: the field says which ids, never whether they are the *right* ids.** An author
  who names an already-satisfied id gets an immediate `blocker-discharged`, which is loud; an
  author who names an unrelated open id gets silence. Nothing can close that — it is the same
  boundary `DOCTRINE_ENFORCEMENT.md` §9 draws for every check that reads a declaration rather
  than the world.
- **Cost, stated because the surface is under pressure:** `docs/TASK_TREE.md` reads `rollover`
  on lines and bytes and this appends **367 B** to it (headroom to its ceiling 3,020 → 2,653 B).
  The alternative was to leave the workflow document silent about a field its own gate requires,
  which puts a contract only in a decision record and an error message. `-4.42` owns that
  surface's rollover.
