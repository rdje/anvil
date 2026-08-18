# WORK-UNIT-ID-DOMAIN-GAP: the commit gate and the ID Rules disagree, so a registration commit mints an id nothing can resolve

## Metadata

- Tree ID: `WORK-UNIT-ID-DOMAIN-GAP`
- Status: `proposed`
- Roadmap lane: `Workflow / gate quality — the work-unit id join key`
- Created: `2026-08-13`
- Last updated: `2026-08-19`
- Owner: repo-local workflow

## Goal

Close the class of commit subjects that pass `.githooks/commit-msg` and then resolve
against no declared task-tree node — so that
`scripts/live_doc_inventory.py --authority`'s pinned historical set
(`class_limits.maintained_reference.authority_grandfathered`, 17 commits, digest-held)
can only ever **shrink**, and the next tree registration does not add an eighteenth.

## The finding (`2026-08-13`, at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2`)

**Nothing had measured this.** `MEMORY_ARCHITECTURE.md` §8 makes the work-unit id the
join key that reconstructs any unit's history (`git log --grep`), and
`.githooks/commit-msg` gates its **shape**. That it **resolves** is asserted by
`--authority` and by nothing else — and until `.16b2` reclassified `docs/tasks/` into
`maintained_reference`, that mode looked at 14 surfaces none of which the offending
commits had touched, so the leg reported a clean `residue 0` while 17 commits in the
governed era named an id that resolves against nothing.

Three root causes, each measured, and **every named tree exists** — the ids do not:

| # | Class | Commits | Why it cannot resolve |
| --- | --- | --- | --- |
| 1 | `<TREE>.0` registration/backfill | 14, over 7 trees | The hook requires **at least one dot-segment**; `docs/TASK_TREE.md`'s *ID Rules* admit only **positive** integers as child segments; a tree-registration commit has **no leaf yet**. The only subject that satisfies the hook is one the id domain can never contain. |
| 2 | A tree that declares no nodes | 3 (`RESUME-POINTER-CONTRACT.0` / `.1`) | That tree is a finding-and-closure document with no `- ID:` node at all. `docs/TASK_TREE_INDEX.md` reports it at **0 nodes**, which is where it is visible today. |
| 3 | The shape gate accepts a filename | 1 (`MEMORY.md — …`) | The pattern reads `MEMORY` as the tree and `.md` as the segment, so any `NAME.ext — …` subject passes. A shape gate cannot see this; only resolution can. |

Class 1 is the live one: the convention was last used `2026-08-08`, five days before this
tree was registered, so it will re-fire on the **next** tree registration unless repaired.

**[CORRECTED AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.60`, `2026-08-19`, ADDITIVELY
([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)) — THE PREDICTION
ABOVE IS FALSIFIED BY EXECUTION, AND THE ORIGINAL TEXT STANDS.]** It did **not** re-fire. The
convention was used again at `ec946e3` (`2026-08-16`, `CLAIM-PROSE-UNMEASURED.0`) — three days
*after* this tree was registered — and `--authority` stayed green, because
`docs/tasks/CLAIM-PROSE-UNMEASURED.md` **declares a `CLAIM-PROSE-UNMEASURED.0` node**, so the id
resolves against a real record. Re-derived rather than read: `git log` over the whole governed era
returns **19** `<TREE>.0` subjects, `ec946e3` is the most recent, and the pinned set is still
**17** with its digest unchanged.

**Two consequences, and neither retires this tree.** (1) The *practice* has repaired itself —
declaring the `.0` node — while the *contract* has not: `docs/TASK_TREE.md`'s *ID Rules* still
admit only **positive** integers as child segments, so every such node is outside the declared
grammar and resolves only because `--authority` reads declared `- ID:` lines rather than the
grammar. That gap is this tree's `.1`, unchanged. (2) `--authority` is now a **gate leg**
(`-3.60`, [`0089`](../decisions/0089-a-class-subtraction-must-run-the-owner-it-names.md)), which
delivers this tree's own Goal — *"the pinned set can only ever shrink, and the next tree
registration does not add an eighteenth"* — mechanically rather than by discipline. The residual
is stated rather than hidden: a registration commit that omits the `.0` node now **fails the
gate**, and the repair is to declare it.

## Non-Goals

- **Rewriting history.** Decision [`0031`](../decisions/0031-ssd-volume-exclusivity.md)
  forbids it outright, which is exactly why the 17 are pinned rather than fixed.
- Widening the resolution predicate to accept a prefix (`FOO.99` would resolve too). The
  predicate is not what is broken.
- Re-deciding the id scheme itself. `docs/TASK_TREE.md`'s *ID Rules* — permanent ids, no
  renumbering of closed nodes — are load-bearing and stay.

## Acceptance Criteria

- A registration commit has **one** subject shape that both the hook accepts and the id
  domain contains, and it is documented where an author will meet it.
- The pinned set's `count` and `membership_sha256` are unchanged or **lower**; a repair
  that makes a member resolve must re-pin, which `--authority` already forces.
- Whatever lands is negative-controlled: the gate must fire on a subject of each of the
  three classes, and stay silent on an ordinary leaf subject.
- Live docs updated; committed through `COMMIT.md`.

## Task Tree

- ID: `WORK-UNIT-ID-DOMAIN-GAP`
  Status: `proposed`
  Goal: `Every commit subject that passes the shape gate resolves against a declared node.`
  Children: `WORK-UNIT-ID-DOMAIN-GAP.1`

- ID: `WORK-UNIT-ID-DOMAIN-GAP.1`
  Status: `pending`
  Goal: `Decide and land the registration-commit id shape — the live class, 14 of the 17 pinned commits.`
  Acceptance: `THREE DIRECTIONS, NONE CHOSEN, and the choice is this leaf's product. (a) ADMIT A REGISTRATION NODE: docs/TASK_TREE.md's ID Rules gain a reserved child segment for the registration event and TEMPLATE.md declares it, so <TREE>.0 becomes a real node and 14 commits resolve retroactively — cheapest, but it edits the ID Rules to fit a practice rather than the reverse, and the rules say positive integers for a reason worth re-reading before it is changed. (b) RELAX THE HOOK to accept a BARE <TREE> subject, which already resolves as the tree's own container id; the registration commit then names the tree and nothing else. Costs a hook pattern change and a control row, and must not widen the shape gate to anything else. (c) REQUIRE THE FIRST LEAF IN THE REGISTRATION COMMIT — a tree is registered with .1 already declared, so the subject names .1. No mechanism changes at all; it is a workflow rule, and workflow rules are what DOCTRINE_ENFORCEMENT.md §1 calls suggestions unless something checks them. WHICHEVER WINS MUST ALSO SAY WHAT HAPPENS TO CLASSES 2 AND 3, rather than leaving them as a smaller version of the same silence: class 2 is a tree with no declared node (is a nodeless task file legal at all?), class 3 is the shape gate reading a filename as an id. RE-PIN IF ANY MEMBER BECOMES RESOLVABLE: --authority holds the declared set EQUAL to what git derives and fails when a residue is repaired without a re-pin, so the ratchet is already mechanical — do not hand-edit the digest to make a run go green.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `WORK-UNIT-ID-DOMAIN-GAP.1` | `pending` | The only executable leaf, and the only class of the three that is still live — the `<TREE>.0` convention was last used `2026-08-08` and re-fires on the next tree registration. |

## Decisions

- `2026-08-13`: Registered from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2` rather than
  fixed inside it. That leaf's product is a **classification**; this is a defect in the
  **id scheme** it happened to expose, and `0041`'s *a defect is only handled if a
  task-tree owns it* makes registering it the required move, not an optional one.
- `2026-08-13`: The 17 are **pinned, not forgiven**. The alternative — softening the
  resolution leg — would have made this repository's one measured statement about
  per-change authority decorative on the day it first found something.

## Open Questions

- Is a task file with **zero** declared `- ID:` nodes legal? `RESUME-POINTER-CONTRACT.md`
  is one, `docs/TASK_TREE_INDEX.md` reports it as `0` nodes, and its own commit subjects
  therefore resolve against nothing. Owner: this tree's `.1`. It does not block the
  frontier — class 1 is the live one.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-13` | `WORK-UNIT-ID-DOMAIN-GAP` | Registered only; the finding itself is measured and recorded in `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2`'s Verification Log and pinned in `docs/live-doc-registry.json`. | `registered` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `WORK-UNIT-ID-DOMAIN-GAP` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2 — …` | Registered inside the leaf that found it, so this tree costs no new work-unit id — which is the very defect it owns. |

## Changelog

- `2026-08-13`: Created task tree from the `.16b2` finding.
