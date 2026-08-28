---
id: the-tier-1-read-budget-is-a-bound-nothing-summed-to
title: The Tier-1 read budget is a reviewed bound that nothing ever summed to — measured at 141.8 % of it, with two files carrying 114 %, while the census asked only whether each file could be opened one at a time
answers:
  - "why are two tier-1 documents unreadable in one read"
  - "what is the Tier-1 read budget and who set it"
  - "is a per-file openability check enough for the read path"
  - "why does 262144 mean two different things in this repository"
  - "how much of the bootstrap budget does TOOLBOX.md use"
  - "may the tier table be edited to make a read-path breach disappear"
  - "what does a compaction cycle cost against the tier budget"
date: 2026-08-20
status: accepted
tags: [live-document-containment, read-path, bootstrap-contract, budget, honest-limits, measurement]
evidence: "python3 scripts/live_doc_inventory.py --census — its new TIER-1 READ BUDGET leg, parsed from 0049 §(a) rather than typed; decisions 0049 §(a) (the derivation, the 55 % headroom and the PostCompact multiplier), 0036 §(c) and 0040 §(c) (a bound is not fitted to what exists), 0098 (the collection-part ruling TOOLBOX.md's repair rests on); LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.3's five-axis census and its single-observation truncation estimate."
reverify: "python3 scripts/live_doc_inventory.py --census   # THE STABLE CLAIMS, which are what an annotation is for: a TIER-1 READ BUDGET line exists and is computed over the set 0049's own reverify sums — SESSION_BOOTSTRAP.md is IN it and docs/TASK_TREE.md is NOT; the budget is PARSED from docs/decisions/0049, so point TIER_BUDGET_RECORD at a missing file, re-word either pattern, or aim the set pattern at the record's retired L=[...] list (it names CHANGES.md, retired at 0053), and the mode FLOORS rather than defaulting. THE FIGURES MOVE, AND ARE WRITTEN HERE AS DATED OBSERVATIONS RATHER THAN AS EXPECTATIONS: on 2026-08-20, when this record landed, the line read 141.8 % (371,793 B against 262,144 B), with TOOLBOX.md at 83.4 % of the budget, DOCTRINE_ENFORCEMENT.md at 30.9 %, and 3 READ-PATH BREACHES; on 2026-08-28 it reads 71.9 % (188,459 B), 32.6 %, 10.7 % and 2. The fall is the repair this record PROMPTED, landing. The command is the authority for today; these two points only say which way it has travelled.   AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.2, replacing this field outright on the 0030 precedent (git show 45cb334) and non-silently per 0056. The record's own dated measurement in its prose is UNTOUCHED — what was repaired is the annotation's SPEECH ACT, not its numbers. `expect X` is a prediction about a future run, and it went stale the moment the repair 0099 asked for landed, leaving a reader who runs the command unable to tell the repair worked from something broke. An observation about a named date cannot go stale."
---

# 0099 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.62`: the bound was already there, and nothing added the files up

## Context

`-4.4`'s census diff found the read-path breach set had gone **2 → 3** with the tier-1 half
doubling: `DOCTRINE_ENFORCEMENT.md` and `TOOLBOX.md` had joined `docs/tasks/`. `-4.62` was
registered to rule the three, and its acceptance said they are **not the same act** — three
surfaces, three anatomies, three admissible outcomes including demoting the obligation.

Running the numbers first says something else: **they are one act, because they breach one bound,
and the bound already exists.**

## Decision

### (a) The three breaches are symptoms of a budget that was derived, reviewed, and never summed to

[`0049`](0049-the-bootstrap-read-is-scoped-to-the-work.md) §(a) derived a budget for the **whole
Tier-1 set** — *"that, doubled, rounded up to the next binary round number: 256 KiB = 262,144 B"* —
from a demonstrated-sufficient **114,689 B**, explicitly **not** fitted to the file set, and landed
it at **120,178 B = 45.8 %** with *"~55 % headroom"*.

Measured today, with the tier membership derived from `SESSION_BOOTSTRAP.md` by the census itself:

| Tier-1 surface | bytes | % of budget |
| --- | ---: | ---: |
| `TOOLBOX.md` | 218,571 | **83.4 %** |
| `DOCTRINE_ENFORCEMENT.md` | 81,098 | **30.9 %** |
| `MEMORY_ARCHITECTURE.md` | 26,104 | 10.0 % |
| `COMMIT.md` | 22,264 | 8.5 % |
| `SESSION_BOOTSTRAP.md` | 13,251 | 5.1 % |
| `README.md` | 10,218 | 3.9 % |
| `MEMORY.md` | 287 | 0.1 % |
| **total** | **371,793** | **141.8 %** |

**+109,649 B over, and 3.09× what `0049` landed.**

> **CORRECTED `2026-08-20` ON AN OWNER RE-RUN, ADDITIVELY PER [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md).**
> The table above is the corrected one; **the first version of this record published 376,397 B =
> 143.6 %** and listed `docs/TASK_TREE.md` at 6.8 % instead of `SESSION_BOOTSTRAP.md` at 5.1 %.
> **The set was wrong, which is worse than the number being wrong.** It summed the surfaces
> `read_tiers()` derives from `SESSION_BOOTSTRAP.md`'s Tier-1 **table**, and compared them against a
> budget whose denominator is the set `0049`'s own `reverify` sums. Those differ in **both**
> directions and for principled reasons — `SESSION_BOOTSTRAP.md` is in the budget and not in the
> table (a contract does not list itself, but the `PostCompact` hook re-injects it), and
> `docs/TASK_TREE.md` is in the table and not in the budget (Tier 1 reads only its *rule* sections,
> which is what `0049` §(a) calls *"the tree-specific items"*). **This is §(c)'s own failure mode,
> committed one paragraph after §(c) was written:** two sets wearing one name. The verdict, the
> direction, the apportionment and every consequence below are unchanged — `TOOLBOX.md` is still
> 83.4 % of the budget and the tier is still past it by more than a third. What changed is that the
> figure is now the one `0049`'s `reverify` produces when run, which is what should have been run
> in the first place. The census measured whether each file could be
*opened*; it never added the tier up. A per-file axis cannot see a set breach, and this one has been
standing while every gate was green.

### (b) Two files carry 114 % of the budget, and the other five fit inside 30 % of it

That is where the repair is, and it is not spread evenly enough to argue about. It is also exactly
the two surfaces `-4.4` found newly truncated — the same finding arriving on two axes.

### (c) `262144` names two different quantities in this repository, and that is how one hid behind the other

`live_doc_inventory.READ_LIMIT_BYTES = 262_144` is the **observed per-FILE hard refusal**.
`0049` §(a)'s budget is **262,144 B for a SET of seven**. Same integer, different quantities, and a
reader who greps the number finds the wrong bound. They are named apart in the code now.

### (d) The compaction multiplier makes the ratio an under-statement

`0049` §(a): the `PostCompact` hook re-injects the contract and *"a session that compacts N times
pays Tier 1 N+1 times."* At 45.8 % of budget that is sustainable, which is what the record says. At
**143.6 %**, one compaction cycle costs more than the entire reviewed budget.

### (e) The budget is PARSED from the record, never re-typed, and a missing figure FLOORS

A constant in the checker would be a hand-maintained copy of an already-authoritative number —
[`0033`](0033-shadow-enumeration-classification.md)'s three-part test on all three counts. So
`--census` reads it out of `0049` itself, and an unparseable or missing figure aborts by name
instead of defaulting: **a budget that silently reads as absent is a bound nobody is held to.** Both
refusals are proved at rung R1 by sweeping the record path and the pattern.

**The SET is parsed from the same record too, and that is the correction above made mechanical.**
The budget's denominator is the file list `0049`'s own `reverify` sums, so the leg reads `F=[…]` out
of it rather than substituting the tier table — and it **floors on an untracked member**, because a
set that silently loses a file under-counts the tier and an under-counted tier reads as compliance.
That floor is proved at rung R1 against the record's *other* list, the retired section-1 mandate
`L=[…]`, which still names `CHANGES.md` — gone since [`0053`](0053-changes-md-retirement.md) — so the
refusal is demonstrated on a real set rather than a constructed one. **The two sets are now printed
side by side with their symmetric difference**, so the substitution that produced the wrong figure
cannot be made silently again.

### (f) What may not be done

- **The budget may not be raised.** `0036` §(c) and `0040` §(c) both refuse a bound fitted to what
  exists, and this one was derived precisely to avoid that.
- **The tier table may not be edited to demote a member.** `-4.17`'s acceptance forbids that move in
  its own words — *"it may not raise the entry_hops target to make the breach disappear"* — and the
  same reasoning binds here. The obligation is not the defect; the size is.
- So the repair is to **reduce the members**, which is what §(g) apportions.

### (g) Per surface, and they remain three acts even though they breach one bound

- **`TOOLBOX.md` — 83.4 % of the budget, and the answer `-4.63b` was blocked waiting for.**
  [`0098`](0098-a-part-whose-contract-is-one-row-per-member-is-bounded-at-the-member.md) bounded its
  catalogue per member and deliberately did not say where the members live. This does: **they leave
  the file.** A Tier-1 read cannot carry a 136 KB member list whose growth law is one row per
  instrument. `-4.63b` is unblocked and promoted by this record, and its act is a **move**, not an
  in-place partition.
- **`DOCTRINE_ENFORCEMENT.md` — 30.9 %.** It is a *portable* standard whose section set answers to
  the standard rather than to this repository, so deleting sections is not admissible. But **§10 is
  `The live ANVIL instance (this repo's registry)` at 59,525 B — 73 % of the file** — and that is
  ANVIL's own instance, not the portable body. Moving the instance out preserves the standard
  exactly and removes three quarters of the surface. Owned by `-4.65`.
- **`docs/tasks/` [tier2_full] — the sharpest instance, and it is about a trigger rather than a
  file.** The obligation is *"open its owning `docs/tasks/<TREE>.md` in full"*, and the **active**
  tree measures **302,936 B — past the 262,144 B hard refusal**, so the one member Tier 2 names
  unconditionally cannot be opened at all. Meanwhile the rollover trigger fires on a frozen per-part
  ceiling of **585,728 B = 2.2× that refusal**. **The containment regime's own trigger is calibrated
  to a ceiling the read path does not share**, so a part stops being readable long before anything
  says so. Owned by `-4.64`.

## Consequences

- **`--census` now reports the tier against its budget**, per surface and as a share. It stays a
  report, not a gate: the census's contract is instrument health, and `.3` gave the reason — *"a
  census that failed whenever it found something would be unrunnable on the day it is most
  needed."* Whether the budget becomes a registered doctrine is `-4.66`'s.
- **`-4.63b` is unblocked and promoted** in this record's own commit, which is
  [`0096`](0096-until-unblocked-names-an-actor.md)'s requirement that unblocking is an act.
- **Honest limit — the truncation ceiling is still an estimate, and a second reading path refuses
  earlier than it.** `.3` estimated 60,609 B from **one** observation of the file-read path. Measured
  this session on the shell-output path a session also uses, `DOCTRINE_ENFORCEMENT.md`'s content is
  delivered at **20,000 B** and **refused at 30,000 B** — between **33 % and 49 %** of the modelled
  ceiling. So the estimate is not conservative for every path, the honest form is a **bracket per
  path** rather than one number, and the breach set is a lower bound. This does not change any
  verdict above, because the budget leg does not depend on it.
- **Honest limit — the budget's own denominator is a context window, which varies.** `0049` derived
  it against a 4 MiB window at 6.25 %. A session with a different window has a different complement,
  and the record says the number that matters is the complement. The budget is held fixed anyway,
  because a bound that moves with the environment is not a bound — but the reader should know which
  half is environment.
