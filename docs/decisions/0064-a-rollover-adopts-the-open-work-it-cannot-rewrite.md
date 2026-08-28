---
id: a-rollover-adopts-the-open-work-it-cannot-rewrite
title: A rollover ADOPTS the open work it cannot afford to rewrite — the seal is O(1) in the part it closes and O(n) in the successor, because the part being sealed is by definition the one with no room
answers:
  - "may a task tree be sealed while it still has open nodes"
  - "what happens to open leaves when the tree that owns them is rolled over"
  - "what does a minimal seal actually cost in the part it seals"
  - "is the 1,735 B of the first rollover a structural minimum"
  - "where does the record of re-homed work live, the sealed file or the successor"
  - "why does a sealed tree keep node statuses that are no longer live claims"
  - "how do I dispose of a live document part that is out of headroom"
  - "why is the seal write O(1) in the sealed part"
date: 2026-08-13
status: accepted
tags: [containment, task-tree, measurement, registry, honest-limits, doctrine-enforcement]
evidence: scripts/rollover_minimal_cost_probe.py (the mandatory-write cost derived from the two modules that read it, plus the open-node census and a seven-row rung-R1 control); scripts/task_part_pressure_probe.py (SEAL_TOKEN, and the HEADROOM leg reading this part at 0.0 transactions / 374 B); scripts/gen_task_index.py (CONTINUATION_FIELDS — the bidirectional link inside the ENUMERATION-PARITY identity tuple); scripts/frontier_integrity.py (the node parse this probe matches, and the check that does NOT object to a frozen frontier); docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md §(a)/(c)/(d)/(f) (the rule this record extends); docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md §(b) (the evidence floor that makes the growth unavoidable); docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md (why a sealed file stays a live member); docs/decisions/0038-changes-md-position-repair-by-pointer.md and docs/decisions/0031-ssd-volume-exclusivity.md (a landed layer-B record is not retro-edited); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (the additive-amendment form used on the corrected count); COMMIT.md step 2 (why an open leaf cannot survive its file being closed to writes)
reverify: "python3 scripts/rollover_minimal_cost_probe.py --self-test; echo selftest-exit=$?; python3 scripts/rollover_minimal_cost_probe.py --part LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION; echo part-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so leg 2 was unreachable until REVERIFY-EXECUTABILITY.6c3. LEG 1: R4 sweeps the inclusive boundary and R5 reproduces the LIVE 1,735 B against 374 B reading that opened the question, so a probe reporting everything as fitting FAILS rather than reassures. LEG 2, BEFORE the seal, read MINIMAL SEAL 57 B against 374 B of headroom, FITS, and 28 of 67 nodes open at 20 leaves and 8 containers. AFTER the seal the status line already reads sealed, so the status delta stays 0 and the successor line is already present -- the figure to re-derive then is the 57 B from git show <seal-commit>~1:docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md, not from the worktree, which is why leg 2 is a PRESENT-STATE READING and its numbers are dated observations per 0114. THE STABLE CLAIMS ARE THE RATIO AND THE ORDERING -- mandatory write about 30x below the precedent 1,735 B, and open leaves strictly fewer than open nodes -- never the last byte of the headroom, which every later commit to a SIBLING part leaves untouched but which the seal itself consumes by 57 B exactly. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0064 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1: sealing a part that still owns open work

## Context

`docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md` reads **0.0 transactions** on
`scripts/task_part_pressure_probe.py`'s ROLLOVER leg: **374 B of headroom** against a 23,136 B
quantum, under the **frozen** 585,728 B per-part ceiling that
[`0036`](0036-readme-landing-page-restoration.md) §(c) and `.17` forbid raising. The next
ordinary update to the tree does not fit — and the tree in question is the one that wrote the
rollover rule.

[`0062`](0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) §(a) set the
trigger at **one** transaction rather than zero precisely because *"the rollover is itself a
write to the part it seals"*, and pinned that write at **1,735 B** — the cost of its own first
execution. Against 374 B, the remedy this repository designed for exactly this situation read
as no longer applicable, which is how the blocker was written.

Two things were unsettled, and `UNGATED-PRACTICE-AUDIT.10` recorded both rather than letting
the next session re-derive them: whether 1,735 B is a **structural minimum** or merely where
that leaf put its narrative, and whether a rollover may **re-home open nodes** at all — a
question `0062` never had to ask, because the one part it sealed was at an empty frontier.

## Decision

### (a) The mandatory seal write is 57 B, not 1,735 B, and it is derived from the checks rather than from the precedent

`scripts/rollover_minimal_cost_probe.py` costs a seal from the only two writes anything
actually reads, **imported from the modules that own them** so a rename is a floor failure and
not a silent under-count:

| Write | Read by | Cost here |
| --- | --- | ---: |
| `- Status: ` + the sealed value | `task_part_pressure_probe.SEAL_TOKEN` | **+0 B** |
| `- Successor: ` + the successor id | `gen_task_index.CONTINUATION_FIELDS` (the `ENUMERATION-PARITY` identity tuple, `0062` §(d)) | **+57 B** |
| **minimal seal** | | **+57 B** against **374 B** |

The status change is **free**: `active` and `sealed` are both six characters. That is not a
convenience, it is the whole reason the remedy still fits, and it is asserted by control row
**R1** rather than assumed — **R2** sweeps a status word of a different length and shows the
delta is computed.

So **1,735 B was never a floor.** It is `.16b3a`'s narrative — a dated `- Sealed:` paragraph
and a note above the retained frontier — and no tracked check reads any of it. The probe
reports that narrative as **optional**, priced (`+23 B` for a dated field, `+103 B` for a
reader-safety clause), so the choice stays a choice instead of being inherited.

**The consequence is that the option set collapses.** The three disposals recorded in
`DEVELOPMENT_NOTES.md` were: accept a declared ceiling breach, land a preparatory commit
outside the part, or re-derive the ceiling (which `.17` forbids as a repair). Option one costs
**no breach at all** and is therefore strictly dominant; option three is never reached. What
remains of option two is preserved for a different reason — see §(e).

### (b) A rollover MAY seal a part with open nodes, and the open nodes are ADOPTED, never moved

`0062` sealed a tree at its own no-frontier boundary, so it never met this case; the
`docs/TASK_TREE.md` *Status Vocabulary* it wrote says `sealed` means closed to new writes *"at
an empty frontier"*. This part has **28 of 67 nodes open — 20 leaves and 8 containers**. A leaf
cannot be completed without writing its `Verification:` into the file that owns it
(`COMMIT.md` step 2), so a naive seal **strands** every one of them.

The rule is therefore stated in the direction the arithmetic allows:

> **The successor adopts the predecessor's open work. The sealed part records nothing about
> it beyond the one `- Successor:` field that names where the work went.**

Adoption means the successor mints **its own** ids for the work that continues, and each names
the predecessor id it continues. It does **not** mean copying the predecessor's node records:
their `Goal` and `Acceptance` fields hold thousands of bytes of earned traps, they stay
resolvable in the sealed file and in
[`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md), and a copy would be the shadow
[`0033`](0033-shadow-enumeration-classification.md) repairs by deletion —
the non-goal `STRUCTURED-EMISSION-EXPANSION-2` already carries in those words.

### (c) The asymmetry is the point: O(1) in the sealed part, O(n) in the successor

Every alternative disposal writes into the part, and that is what disqualifies them:

| Disposal of the open nodes | Cost **in the sealed part** | Verdict |
| --- | --- | --- |
| Mark each open node `superseded` naming its replacement (*ID Rules*' re-ordering clause) | 28 status edits **plus a reason each** — the reasons alone exceed the headroom | rejected |
| Move the node records into the successor | deletion of landed layer-B bytes — [`0038`](0038-changes-md-position-repair-by-pointer.md), [`0031`](0031-ssd-volume-exclusivity.md) forbid it | rejected |
| Adopt in the successor, one `- Successor:` field in the part | **57 B** | **taken** |

The general form, and the reason this is a decision record rather than a note: **the part that
must be sealed is by definition the part with no room, so any rollover step whose cost scales
with the work being re-homed must land in the successor.** A protocol that puts the migration
record in the departing file is unexecutable exactly when it is needed. This is `0062` §(a)'s
own lesson — *a rule whose remedy is a write must leave room for that write* — applied one
level down, to the remedy's own internals rather than to its trigger.

### (d) The predecessor's node statuses become frozen boundary facts, and this extends `0062` §(c) rather than contradicting it

`0062` §(c) already ruled that a rollover **changes no node status**, and left the first seal's
six un-closed containers exactly as they landed. That reading is kept and widened: after the
seal, a `pending` node in the sealed file states *what was true at the boundary*, not *what a
session may pick up*. The authoritative live frontier is the **successor's**.

**The wart is accepted and named rather than hidden**, on `0063` §(d)'s precedent. The sealed
file retains a `## Current Frontier` table with ordered rows, and nothing rewrites it —
`scripts/frontier_integrity.py` asserts single-valuedness and node agreement, not liveness, so
it stays silent by design and not by luck. What stops a reader acting on it is the
`- Successor:` field in `## Metadata`, the first section of the file and inside the 4,096-byte
window every tree reader already reads. That is a weaker guarantee than a gate, and it is
stated as such: the gate question belongs to `.16b3d` and `UNGATED-PRACTICE-AUDIT.10`, neither
of which this record pre-empts.

### (e) The settlement lands BEFORE the seal, in a commit that touches the part by zero bytes

`UNGATED-PRACTICE-AUDIT.10` required that the open-node question be settled *"before, not
during, any seal"*. This record and the *Status Vocabulary* amendment therefore land in a
**preparatory commit that writes nothing into the part** — which is what survives of disposal
option two, not as a way to buy bytes (§(a) removed that need) but as ordering. The atomic
transition follows as its own commit, per the doctrine's *"commit the transition atomically so
no durable state exposes half a move"*.

One consequence is deliberate and is flagged rather than discovered: between the two commits
the successor tree exists as a live member of `docs/tasks/` **without a row in
`docs/TASK_TREE.md`'s live window**. That window's own *Completeness contract* routes
completeness to the generated `docs/TASK_TREE_INDEX.md`, held at exact parity by
`ENUMERATION-PARITY`, so the member is never unlisted — and the row is deferred by one commit
because the window has **384 B** of headroom while a row costs ~252 B, and spending it before
the sealed predecessor's 235 B row departs would re-create the registration blocker `.12a`
spent a whole leaf clearing. `0063` §(e) refused the same trade for the same reason.

### (f) A correction, made additively: the count in the entry that opened this question was wrong

The `DEVELOPMENT_NOTES.md` entry recording fact 1 states *"29 open nodes, 28 of them leaves"*.
Re-derived twice — once by the parse `frontier_integrity.py` uses and once by the probe's own
census — the part has **67 nodes, 28 open: 20 leaves and 8 containers**. Neither figure is the
claimed one, and the difference is material rather than cosmetic: the adoption table §(b)
requires is **20 rows**, and the 8 containers are structural facts that need no successor id at
all.

Amended in the form [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md) fixes: the
new figure is written beside the old with its derivation, and the landed entry is **not**
rewritten. The lesson is the one the count itself illustrates — *a number quoted from a
recollection while three other numbers in the same entry were measured is the one that is
wrong*, and the probe now makes this one re-derivable.

## Consequences

- `docs/TASK_TREE.md`'s *Status Vocabulary* no longer requires an empty frontier for `sealed`;
  it requires a named successor that **adopts** any node still open.
- `scripts/rollover_minimal_cost_probe.py` is tracked, so the measurement that licensed this
  decision is re-runnable rather than a recollection (`.28`'s lesson, applied at registration
  rather than after a challenge).
- The live blocker is disposable inside its bound: minimal seal **57 B** of **374 B**, leaving
  **317 B**. No ceiling is breached, raised, or re-derived, and `.17`'s prohibition is never
  approached.
- `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2` owns the rollover and, after it, the 20 adopted
  leaves. The predecessor's ids keep resolving in the sealed file and in the generated index
  ([`0058`](0058-a-resolution-table-cannot-be-archived-by-removal.md)).
- **There is still no gate.** A part may cross its rollover trigger with every check green;
  that is `UNGATED-PRACTICE-AUDIT.10`'s subject and this record does not close it.

**Transferable rule: when a bounded resource forces a migration, put the migration's record in
the destination, never in the source — the source is the thing that ran out.**
