# 0053 — `CHANGES.md` is retired and DELETED; two doctrines retire with it

- **Date:** `2026-08-08`
- **Status:** accepted
- **Owning leaf:** `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b`
- **Supersedes:** `0038` and `0045` in effect — both govern a file that no longer exists.
  Neither record is edited; sealed decisions are superseded, not rewritten.
- **Tags:** live-docs, size-containment, doctrine, retirement, archive, evidence, commit-workflow,
  measurement, north-star

## Context

Owner directive, `2026-08-08`: *"CHANGES.md should go, I mean retired. CHANGES.md is replaceable
by git log+task-trees."*

`CHANGES.md` was ANVIL's per-commit change log from the first commit (`5f6022f`, `2026-04-15`).
`COMMIT.md` mandated a new entry **on every commit, without exception**. At retirement it held
**718 entries / 49,640 lines / 2,691,675 bytes** — **438×** the resume pointer's byte cap and
**260×** the landing page's, in a repository whose only two size caps govern those two files.

The containment doctrine
([`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../../LIVE_DOCUMENT_SIZE_CONTAINMENT.md), adopted at
[`0052`](0052-live-document-size-containment-adoption.md)) names this exact shape in its core
invariant: *"No surface may be both an indefinitely growing history and a mandatory current
read."* `CHANGES.md` was both.

## Decision

**Delete it.** Not sealed into a new file, not archived as content, not partitioned: removed
from the tree, with its bytes retained by the git version object under a written retention
contract at [`docs/archive/changes-md.md`](../archive/changes-md.md).

Three doctrine-registry consequences follow, and none of them is a weakening:

1. **`CHANGES-ENTRY-PLACEMENT` retires.** Its subject is gone entirely. Its own anti-vacuity
   floor already fails when `CHANGES.md` is untracked — the check was built to die loudly rather
   than pass on nothing, and it did exactly that. Deleting it is honouring that design.
2. **`CODE-CHANGE-EVIDENCE` retires.** Its last remaining assertion was `CHANGES.md` co-staging;
   [`0051`](0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) had already
   removed the `MEMORY.md` leg. **The evidence requirement collapses onto the task leaf rather
   than disappearing**: `DOCTRINE_ENFORCEMENT.md` §6 already located the measured result in *"the
   owning task leaf"*, and `TASK-TREE-OWNERSHIP` already gates that leaf as co-staged. One
   mechanism now does what two did — `feedback_full_factorization` removing a duplicate, not a
   gate being dropped.
3. **`ARCHIVE-RETRIEVAL` registers.** Retention by version object needs its own guard; see below.

Registry: **11 → 10**.

## Why deletion, and not the seal `.8a` had concluded

The manner was decided by measurement, and **the measurement reversed once**. That reversal is
the load-bearing part of this record.

| Leaf | Coverage set scored against | Residue | Conclusion |
| --- | --- | ---: | --- |
| `.8a` | each entry's own commit message + its own task file | **37.1 %** of content words | seal, do not delete |
| `.8a2` | six curated durable layers, cumulatively | **918 of 5,958** pre-era words (15.4 %) | delete — residue is ordinary English + ~15 identifiers |
| `.8b` | **every tracked file**, `git ls-files` as the authority | **582 of 5,958** (9.8 %) | delete, and the ~15 identifiers all have live homes |

**`.8a`'s figure measured the matcher, not the content.** 162 entries carried date-slug headings
its regex ignored, so no source resolved for them and they scored **100 % unique by
construction** — nearly half the total residue. The transferable rule `.8a2` extracted still
stands: *a coverage metric whose denominator is "sources I managed to locate" reports the
locator's competence and calls it a property of the subject.*

**`.8b` closed a hole `.8a2` had stated in its own conclusion.** That leaf wrote *"`src/` was NOT
in the coverage set, so even those are over-counted"* — leaving the delete decision resting on a
bound the measurement had not taken. The fix was not a longer curated list, since the next
omission would be as invisible as this one; it was to **stop curating and ask the tree**, exactly
as `.1` replaced a hand-listed inventory with `git ls-files`. Adding the whole tracked tree moved
the residue **918 → 582**.

### The bounded salvage, and its result

`.8b`'s acceptance required checking `.8a2`'s ~15 code identifiers against `src/` and promoting
to a Knowledge Map card only any that named a removed feature with no other home.

**All 15 have live homes. Zero cards were needed.** Three had looked homeless and were not:
`UndefinedDriveRoot` is a live error variant in `src/ir/validate.rs`, `MuxArmsRange` one in
`src/config.rs`, and `hookEventName` sits in the tracked `.claude/settings.json`.

The remaining 582 uncovered words decompose completely, with nothing left over:

- **130 hex tokens — of which 128 (98.5 %) resolve to commits in this repository.** These are
  `Landed as:` pointers *into* git. They scored uncovered only because a commit message does not
  quote its own hash. That is an artifact of the measure, not information loss.
- **79** are `CHANGES.md`'s own entry-slug sequence numbers (the `-0079` in `2026-04-20-0079`) —
  internal scaffolding of the file being retired.
- **~100** bare counts and scratch bank names (`boot1`…`boot16`), the latter being the
  off-volume banks `docs/evidence/INVENTORY.md` §1 already classifies as gone.
- **219 ordinary English words** carrying no engineering fact: `acknowledgment`, `blowing`,
  `buying`, `cash`, `clue`, `fiction`, `idle`, `knot`, `meeting`, `playing`, `scare`, `talking`.

## Retention is a contract, not an assumption

The doctrine is explicit: *"A version object is a conditional retention mechanism, not a
self-proving archive."* **"It's in git history" is an assumption** — conditional on the objects
being reachable, on the history never being rewritten, and on a clone being deep enough. So the
descriptor names each condition with an owner, and:

- **the reachability leg is why this leaf waited.** With every object on one disk the guarantee
  could not be written truthfully. The owner granted an *exceptional* push at 195 unpushed
  against a 200-commit cadence ([`0041`](0041-owner-standing-directives-recorded-in-layer-c.md)
  §(d.1)); the locator commit is now contained in `origin/main`. The cadence is unchanged.
- **the stability leg is `0031`** — *never rewrite history* — which is what makes a git object a
  stable locator rather than merely a present one.

**`ARCHIVE-RETRIEVAL`** (`scripts/verify_changes_archive.sh`) re-executes the descriptor's own
retrieval command every commit and compares against the declared line count, byte count and
SHA-256. The digest leg is what makes it an **oracle** rather than a presence check: a descriptor
can be edited; a digest cannot be made to match content that is not there. It is **count-floored**
— an empty `docs/archive/` fails — and **not scope-aware**, because a shallow re-clone or a graft
breaks retrievability without touching the directory. Negative-controlled four ways at `.8b`:
corrupt digest ⇒ fires; broken locator ⇒ fires; unrelated prose edit ⇒ silent; **subject deleted
⇒ fires** (the §9 acceptance test).

## Consequences

- `COMMIT.md`'s oldest unconditional mandate is gone. What a slice built and verified now lives
  in the **commit message body** and the **owning task leaf's Verification Log** — which makes
  that log the *only* live-doc evidence surface, so it is written in full rather than summarized.
- The pre-commit proxy layer narrows to one scope-aware check (`TASK-TREE-OWNERSHIP`), which
  makes the `cargo` / `tool_matrix` oracle leg proportionally more load-bearing. Stated in
  `DOCTRINE_ENFORCEMENT.md` §9 rather than left to be discovered.
- `scripts/changes_recoverability_probe.py` **survives its subject**: it reads the content from
  the descriptor's locator, taking that locator from the descriptor rather than carrying a copy.
  The measurement that justified the retirement stays re-runnable.
- **`docs/archive/` is not an overflow destination.** A descriptor is a controlled terminal;
  routing new prose there is forbidden by the same doctrine that permits the terminal.

## What this record deliberately does NOT do

- **It does not license deleting anything else on size grounds.** Deletion here rests on a
  measured, tree-wide duplication proof. The doctrine's *"prove any duplicate before deletion"*
  is unchanged, and `.9`–`.12` each owe their own proof.
- **It does not revoke `0038` or `0045`.** They were correct about the file they governed;
  they are moot, not wrong. `0045`'s transferable rule — *a detector must not depend on a field
  that the defect it detects also destroys* — outlives its subject.
- **It does not edit the project-neutral standards.** `MEMORY_ARCHITECTURE.md` §3 still names a
  human-readable `CHANGELOG` and `docs/TASK_TREE_README.md` still lists a `CHANGES.md` for
  adopters. Both are **templates for other projects**, and writing one project's local decision
  into a neutral body is the fork the containment doctrine's own adoption section forbids.

## Amendment `2026-08-08` — `ARCHIVE-RETRIEVAL` is permanent; `.6` composes, never absorbs

This record registered the doctrine while calling it *"registered now, absorbable later"* — a
question left open for `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6`. **Settled at `.6a`: it is not
absorbed.** `.6`'s checker **names** it as `docs/archive/`'s retrieval control and **must not
re-implement it**. Four reasons, in decreasing order of force.

**1. The count floor cannot survive absorption, and this alone decides it.** Standalone, the floor
is a fact about the filesystem — `docs/archive/` is non-empty, or the check fails. Absorbed into a
registry-driven checker, the floor necessarily becomes *"the registry declares an archive record"*,
and the registry is the artifact under the author's own hand. That converts a **tree fact** into a
**self-authorizing declaration** — precisely what this doctrine forbids everywhere else (*"a surface
declaration cannot authorize itself"*, *"an unauthorized ceiling increase"*). Deleting the record
would then delete the assertion silently, which is the §9 vacuity failure the floor exists to
prevent. A merge would trade a floor that cannot be edited away for one that can.

**2. `feedback_full_factorization` forbids two mechanisms for one JOB, and I had misapplied it.**
The governing test in `DOCTRINE_ENFORCEMENT.md` §10 is *does an existing doctrine own the subject?*
The precedent I leaned on — `MEMORY.md`'s byte cap living **inside** `MEMORY-ARCH` — works because
that doctrine already owned *that file's size*. The counter-precedent is `TABLE-RENDER-FIDELITY`,
which registered standalone because **no** doctrine owned markdown well-formedness. `.6`'s checker
will own **declared surface limits, lifecycles and routes**. Nothing in that set owns *whether bytes
no longer present in any worktree are still fetchable from object storage*. Two subjects, not one.

**3. Different archetype, and §3 separates them deliberately.** `.6`'s checker is **structural
declaration-conformance**: does the registry match the tree. `ARCHIVE-RETRIEVAL` is an **oracle**:
it re-executes `git show` against storage *outside* the tree and compares a digest. Folding an
oracle into a conformance checker means one exit code for two kinds of truth.

**4. Composition is what the standard actually prescribes.** The doctrine requires each registry
record to carry its *"generation or retrieval checks"*. So the correct end state is: `.6`'s registry
declares `docs/archive/` an `archive_terminal` and **names `ARCHIVE-RETRIEVAL` as its retrieval
control**. That is one control plane invoking one specialist check — the standard followed, not
worked around — and it keeps the driver's per-doctrine PASS/FAIL, which a mega-checker collapses.

**The honest limit, stated so it is checkable:** if `.6` ever re-implements digest verification
inside its own checker, *that* is the duplicate `feedback_full_factorization` forbids, and the
remedy is to delete the re-implementation — not this doctrine.

## Amendment `2026-08-12` — what a retention contract must promise depends on what the duplicate proof already delivered

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b` wrote the **second** `docs/archive/` descriptor,
and it could not honestly repeat the sentence above. This section records why that is correct
rather than a lapse, because the next seal will face the same fork.

**The two seals are not the same shape.** `.8b` **deleted** `CHANGES.md`, so the git object became
the **only** copy of 2.69 MB — the reachability guarantee was load-bearing, and the exceptional
push bought a sentence the descriptor genuinely required. `.10b` removed 70 rows from
`docs/TASK_TREE.md`, a file that **stays live**, after `.10a` **proved** those rows a duplicate:
12 distinct content words survive against every tracked file (0.1 %), of which one is a
token-boundary artifact and two are re-derivable historical measurements. The rows' *information*
therefore remains in the tracked `docs/tasks/<TREE>.md` files each row already links to. The
version object retains the exact historical **form** — not the last copy of anything.

**So the descriptor records an unpushed locator as an honest gap, and does not buy a push.** At
`.10b` the locator sat 37 commits ahead of `origin/main`, below `0041` §(d.2)'s 250-commit
cadence; §(d) directs an agent below the threshold to *neither push nor re-raise it*, and §(d.1)
says its grant was *"not a standing exemption for migrations"* in those words. Both bind. Asking
again would have treated a one-date, one-leaf exception as precedent — the reading §(d.1) exists
to foreclose.

**The rule this generalises to, for every future seal:** the strength a retention contract must
promise is set by *what the duplicate proof left unrecovered*, not by the fact that a descriptor
is being written. A seal over **unique** content owes an off-machine reachability guarantee before
the bytes may leave. A seal over **proved-duplicate** content owes an accurate statement of where
the information independently lives, and may record the version object's reachability as
conditional and pending. Neither may be asserted; both are written from a measurement.

**And one honest limit surfaced with it**, measured at `.10b` by moving the new descriptor out of
`docs/archive/` and re-running: **`ARCHIVE-RETRIEVAL` stayed green.** Its count floor is *"at least
one descriptor"*, not *"every declared descriptor"* — the floor is a fact about the filesystem, as
the amendment above requires, and that is exactly what makes it blind to the loss of a *particular*
descriptor. `docs/archive/README.md`'s table, which its own contract calls *"a literal table of
contents, proving every member"*, is checked by nothing either. This is **not** a defect in
`ARCHIVE-RETRIEVAL` and must not be repaired by widening it into a second control plane; it is a
gap in the containment checker, whose minimum fail list already names *"an undeclared live
surface"* and the front-door completeness contract. Routed to
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.7` as a named input.

## The transferable finding

**A stated lifecycle is not a containment mechanism.** `CHANGES.md` was exempted from
`README_POLICY.md`'s cap, and from every other one, on the grounds that it was *append-only by
doctrine* — the same argument [`0040`](0040-overflow-destination-classification-and-the-unmeasured-axis.md)
made for the routing-hint destinations (*"append-only records are supposed to grow and are never
capped"*). Under that exemption it grew to **2.7 MB** while sitting beside a 10 KB landing page
whose 250-line cap failed commits. The class of file most confidently declared unbounded is the
one that ends up largest, because the declaration is what stops anyone measuring it.
