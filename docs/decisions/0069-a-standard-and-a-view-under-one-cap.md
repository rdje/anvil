---
id: a-standard-and-a-view-under-one-cap
title: A normative standard and a per-member view sharing one byte cap is a MIXED surface — so registering a task tree is priced against prose about ID rules, and the repair is separation, never a cap, a rollover, or a raised ceiling
answers:
  - "why can no new task tree be registered in docs/TASK_TREE.md"
  - "what do I do when a live document is out of headroom and its ceiling may not be raised"
  - "is docs/TASK_TREE.md still a mixed surface after 0042 was executed"
  - "why is a rollover the wrong repair for docs/TASK_TREE.md"
  - "why can the Active Task Trees frontier not move into docs/TASK_TREE_INDEX.md"
  - "how much of the task-tree index row is already held elsewhere"
  - "who owns docs/TASK_TREE.md's headroom debt"
  - "how do I tell a cap that is too small from a cap measuring the wrong thing"
date: 2026-08-14
status: accepted
tags: [live-docs, containment, task-tree, mixed-surface, shadow, honest-limits, doctrine-policy]
evidence: "docs/decisions/0042-task-tree-index-is-a-mixed-surface.md (the first mixture in this file and the separation-not-a-cap rule this record applies a second time); docs/decisions/0033-shadow-enumeration-classification.md rule (a) (the three-test shadow classification applied to four of the row's five cells); docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md (the rollover this record declines and why); docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md (ask what the operation does to the figure it is pinned on); scripts/gen_task_index.py header point (2) (`NEVER a frontier restatement`, the generator's own rule that rejects the merge alternative); docs/live-doc-registry.json -> docs/TASK_TREE.md (the 20,480 B inclusive ceiling and its rollover state); docs/tasks/CAPABILITY-BREADTH-EXPANSION.md `.5b` (the slice that consumed 169 of the last 244 B and measured the composition)"
reverify: "python3 scripts/reverify_0069.py; echo leg-exit=$?; python3 scripts/reverify_0069.py --self-test; echo selftest-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE, so a heredoc opened in one can never be terminated. TWO INDEPENDENT DEFECTS, STACKED, EACH HIDING THE OTHER, measured at REVERIFY-EXECUTABILITY.6a and .6b before any edit. ONE: this field held the program inline as python3 - <<PY plus thirteen literal backslash-n, so bash reported a syntax error and exited 2. TWO, AND IT IS THIS RECORD OWN RULING THAT CAUSED IT: the program zipped FIVE column names — tree, status, lane, frontier, file — against each row cells, and 0069 IS THE RECORD THAT CUT THAT ROW FROM FIVE CELLS TO TWO, holding Status, Roadmap lane and File at parity in the generated docs/TASK_TREE_INDEX.md instead. So zip stopped after two and the final line raised KeyError: frontier — reproduced, exit 1. The heredoc meant nobody could reach the KeyError, and the KeyError meant repairing the heredoc alone would not have produced a number. THE COLUMN NAMES ARE NOW DERIVED FROM THE TABLE OWN HEADER, never pinned, which is 0115 rule and 0114 amendment .5c one level up: a two-name list would have failed SILENTLY, reporting a smaller duplicated-cell total and flattering this record own conclusion. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6b, replaced outright on the 0030 precedent and non-silently per 0056; this record prose is UNTOUCHED and its published figures are KEPT. DATED OBSERVATIONS, never expectations (0114): 20,417 B total with the section at 37.7 pct over 20 rows when this record landed; 19,424 B with the section at 32.2 pct over 20 rows on 2026-08-28 — the fall IS the repair this record prompted, landing. READ THE VERDICT, NOT THE BYTES: the stable claim is that the STANDARD is the majority and the open-tree-count section the minority, and row S6 of the self-test FALSIFIES it on a constructed oversized section so that HOLDS is a measurement rather than a constant."
---

# 0069 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.27`: a standard and a view under one cap

# Context

`docs/TASK_TREE.md` reached **20,417 B against a 20,480 B inclusive ceiling** —
**63 bytes** of headroom — after `CAPABILITY-BREADTH-EXPANSION.5b` reopened one tree and
added its row. The table holds **open trees only**, so **the next task tree that opens
cannot be registered**: the row budget is 384 B and the smallest honest row is ~235 B.

Decision [`0042`](0042-task-tree-index-is-a-mixed-surface.md) already classified this file
once, as a **mixed surface** — a bounded status view with an unbounded per-leaf journal
inside it — and ruled that *"the repair is separation before instrumentation, never a
cap."* That separation was executed: `.10b` sealed 70 closed rows into an archive and
`.10c2` restored the five-cell row contract, taking the file **246,172 → ~20,000 B**. A cap
was then placed on the separated view, which `0042` permits: it forbade capping the
**mixture**, not the result.

The file has now hit that cap. The question this record answers is *which* repair the
doctrine actually prescribes — because three obvious ones are wrong, and one of them was
this author's first choice.

# The measurement

Composition of `docs/TASK_TREE.md` at the commit that landed this record:

| part | bytes | share | grows with |
| --- | ---: | ---: | --- |
| the **workflow standard** (`## Purpose` … `## Copying This Workflow`) | **12,714** | **62.3 %** | *nothing* — it changes when the workflow changes |
| the **`## Active Task Trees` view** | **7,703** | **37.7 %** | **one row per open tree** |
| — of which the 20 data rows | 5,704 | | mean **285 B/row** |
| headroom against the 20,480 B inclusive ceiling | **63** | | |

And within a row, per cell across all 20 rows:

| cell | bytes | also held, at exact parity, in the generated `docs/TASK_TREE_INDEX.md`? |
| --- | ---: | --- |
| `Tree` | 553 | **yes** |
| `Status` | 164 | **yes** |
| `Roadmap lane` | 1,011 | **yes** |
| `File` | 853 | **yes** |
| `Current frontier` | **2,783** | **no** — the only cell that is not |

**2,581 B of 5,704 — 45 % of the row bytes — is a second copy** of an already-generated,
`ENUMERATION-PARITY`-gated set.

# Decision

**(a) `docs/TASK_TREE.md` is STILL a mixed surface, in a second and different way — and
the cap is binding the wrong quantity.** A **normative standard**, invariant of how many
task trees exist, shares one byte cap with a **view that grows one row per open tree**. The
cap binds their **sum**, so *registering a task tree is priced against prose about ID
rules*, and the only levers a cornered author has are deleting rules or deleting rows.
That is exactly the category `0042` named, on a different pair — and its ruling applies
unchanged: **separation, never a cap.** The 63 B is not a document that needs trimming; it
is a measurement telling us two things with different growth laws are sharing one bound.

**(b) The repair is to move the view out, and the standard stays put.** `docs/TASK_TREE.md`
keeps the workflow standard — the thing `SESSION_BOOTSTRAP.md` Tier 1 mandates and every
harness pointer routes to. The `## Active Task Trees` table moves to its own tracked
surface with its own registry record and a limit **derived from the open-tree count**,
which is the quantity it actually tracks. Afterwards, opening a tree costs **zero bytes**
in the standard.

**(c) Four of the five cells go with it as a DELETION, not a move** — `0033` rung R1. Test
the shadow: `Tree`/`Status`/`Roadmap lane`/`File` are **derivable** (the generator already
derives all four), **growth-coupled** (one row per open tree), and **silent** (nothing
compares the hand-kept copy against the generated one — `frontier_integrity.py` checks
*within* a tree, and `ENUMERATION-PARITY` holds the *generated* index, not this table). All
three tests pass, so the repair is to remove the copy. The moved view is
`Tree | Current frontier`, and the drift nobody watches today stops being representable.

**(d) The merge alternative — put a derived frontier column in the generated index — is
REJECTED, by the generator's own contract rather than by taste.** It was this author's
first choice, and `scripts/gen_task_index.py`'s header forbids it in terms:

> *"One identity row per member (tree, status, lane, node count, live-or-sealed locator)
> and **nothing else**. **NEVER a frontier restatement**: `0042` measured 416 of 508 leaves
> re-stated into `docs/TASK_TREE.md`, and 88 rows of that prose is how that surface reached
> 337,138 B."*

The frontier is precisely the content that must not go there. **The rule that reads as
bureaucracy is the one holding the repair from recreating the defect** — a merge would have
put the 337 KB shape back into a file that cannot depart. Recorded as a rejected
alternative rather than silently not taken, because the next author will have the same idea.

**(e) The rollover is REJECTED, and `0061`'s question is why.** `0062` rolls over *a part
that cannot absorb one more update*. Ask what the operation does to the figure it is
pinned on: a rollover **freezes** 20,417 B and adds a seal declaration — it does not stop
the next tree needing a row, so the successor inherits the identical problem on its first
registration. Worse, it would seal the **workflow standard**, a Tier-1 mandatory read, for
a reason that has nothing to do with the standard: 62.3 % of the file would be sealed
because the other 37.7 % grew. **A rollover is right when the growing thing IS the part;
here the growing thing is a passenger.**

**(f) Raising the ceiling is REJECTED** — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.17`
forbids it, and `0036` §(c) / `0040` §(c) both refuse fitting a cap to current size. **No
number in this record is a new limit**; the executing leaf derives the view's bound from
its own contract.

**(g) The debt is effectively UNOWNED and that is a gap in the check, not a bookkeeping
slip.** `--debt` names the owner of this surface as `.12a` — a leaf that is **`done`, in
the sealed predecessor tree**. The owner id *resolves* (it is a real id in a real file), so
the mode's resolution leg is green, while the leaf it names **cannot act**: a sealed part
is closed to writes. **A resolvable owner is not a live owner**, and nothing currently
distinguishes them. This record's executing leaf takes ownership; whether `--debt` should
require a *non-terminal* owner is left registered, not decided here.

# Consequences

- Predicted, and the executing leaf must verify it at the **result** rather than the
  intent (`0062`'s discipline): the standard stays at **12,714 B**, the view departs at
  roughly **5.1 KB** (7,703 − 2,581), and `docs/TASK_TREE.md` lands near **12.7 KB against
  20,480 B** — about **7.8 KB** of headroom, with the ratchet running **down**. If the
  measured result differs, the number is the truth and this paragraph is the error.
- Two pointers move with the table and must land in the same commit or a cold session is
  sent to the wrong file: `SESSION_BOOTSTRAP.md` Tier 1 (the *rule* sections) and Tier 2
  (*"that tree's single row in `docs/TASK_TREE.md`'s Active Task Trees table"*).
- A new tracked document with no registry record makes `live_doc_inventory.py --classify`
  exit 1, and **nothing in the driver re-runs that mode** (`TOOLBOX.md` §10). The record
  therefore lands in the same commit and `--classify` is run by hand.
- Nothing is retired: the view keeps its contract, its 384 B row budget and its ordering.
- **Transferable rule: when a cap binds and the document is not obviously bloated, decompose
  the file by GROWTH LAW before reaching for a bigger number, a rollover, or a trim. A cap
  over two quantities that grow differently is measuring their sum, which is nobody's
  contract** — and the part that gets squeezed is the one that happened to be second.

---

# Amendment — `2026-08-15`, on executing this at `-2.27`

**The repair that landed is SMALLER than the one decided above, and the reason is a
measurement this record did not have.** `scripts/task_tree_index_recoverability_probe.py`
— the instrument this repository already built to license exactly this kind of removal —
was run first, and it reports **residue 0.0 %, 20 of 20 rows fully recoverable** from
`docs/tasks/` alone. So §(c)'s claim that four of five cells are duplicated is an
**under-statement**: the *frontier* cell is duplicated too, and by the strictest corpus
the whole table is.

**That did not license deleting the table, and the reason is the sharpest thing this
amendment records.** The probe scores **words**. A table's rows also carry an **ORDER**,
and order is a property of the sequence, not of any word — so a 0 % word-residue is
silent about it. `## PNT Selection Rules` says *choose the first active tree in the
table*, which means the priority sequence is content that exists **nowhere else**. **A
residue instrument cannot see structure, and reading its zero as "everything here is
duplicated" would have deleted the one thing that was not.**

So `-2.27` removed the three cells that save nothing — *Status*, *Roadmap lane*, *File*,
all held at exact `ENUMERATION-PARITY` in the generated index — and **kept** `Tree |
Current frontier` in place, rather than moving the view to a new surface as §(b)
proposed. The frontier cell stays as a deliberate **materialized view** on
[`0059`](0059-a-projection-that-must-outlive-its-source.md)'s precedent: duplicated
content whose copy earns its keep because reading it here costs one file where
re-deriving it costs twenty, at exactly the moment a session is choosing what to do next.

**Measured result**, against §(c)'s prediction of ~12.7 KB:

| | predicted | actual |
| --- | ---: | ---: |
| `docs/TASK_TREE.md` | ~12,700 B | **18,069 B** |
| headroom under the 20,480 B ceiling | ~7,800 B | **2,411 B** |
| mean row | — | **173 B** (was 285 B) |

**The prediction was wrong and the number is the truth** — §(c) said so in advance, and
this is that clause being honoured rather than quoted. It was wrong because it assumed
the whole 7,703 B section departs; keeping the frontier cell and the section's contract
prose in place leaves ~5 KB of it behind. The headroom is nonetheless enough for **~13
more rows**, where before there was room for **none** — which is what the leaf existed
to buy, and `--debt` now reports the surface `fits` on the allowance clause where it read
`OVER`.

**Two consequences worth carrying, both found by executing rather than by planning:**

- **The instruments that read the table were part of the subject.** The probe floored
  immediately (5-cell parser, 2-cell table) and its control failed 2 rows — correctly.
  The parser now reads **both** shapes, because the control replays a **pre-seal**
  five-cell revision and a parser that only understood today's table would have taken the
  control's strongest row down with it. The File target is **derived** from the tree id
  when the cell is absent, which is precisely why that cell was removable.
- **A control row written against a SHAPE expires when the shape moves** — `-2.26`'s
  lesson, arriving one slice later on a different axis. Row `N` asserted *"both parsers
  agree on the live worktree"*; after the collapse that premise is false **by
  construction**, and the row was failing for a correct reason. It was **rewritten
  against the surviving invariant** — the repaired parser reaches every declared row while
  the baseline reaches none — with the expected count **derived** from the file. Its first
  run then read *20 of 29*, because `docs/TASK_TREE.md` holds other tables whose rows also
  open with `` | ` `` — a floor firing on correct input, which carries no information, so
  the count is now scoped to the section.
