---
id: a-debt-pinned-part-sheds-one-allowance-per-commit
title: A transition-debt baseline caps how much of the debt one commit may REPAY — `_debt_row` rejects a measurement more than one owned allowance below the pin, so a part can only shed `drift + allowance` bytes at a time while `0084` §(a) keeps the re-pin in a later commit
answers:
  - "how much may I shrink a live-document part in one commit"
  - "why does --debt fail after I made a surface smaller"
  - "what is stale headroom and why is it a failure"
  - "may I lower a transition-debt baseline in the same commit as the reduction"
  - "why can I not route a whole oversized section out of a governed part at once"
  - "how do I find the landable reduction window for a part"
  - "what blocks a large repair of USER_GUIDE.md's tool matrix sweeps part"
date: 2026-08-27
status: current
tags: [live-docs, live-document-containment, transition-debt, ratchet, gotcha, measurement, honest-limits]
evidence: "scripts/tool_matrix_part_budget.py (the producer — its WINDOW mode probes the bound by calling the gate's own predicate); scripts/live_doc_inventory.py `_debt_row`'s `actual + quantum < base` clause and `_debt_ratchet`; docs/decisions/0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md §(a) (the two-commit shape); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.md `-5.35` (the leaf that owns the contradiction, deferred under the cap) and `-5.66a` (the measurement)"
reverify: "python3 scripts/tool_matrix_part_budget.py; echo budget-exit=$?; python3 scripts/tool_matrix_part_budget.py --self-test; echo selftest-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the --self-test leg was unreachable until REVERIFY-EXECUTABILITY.6c2. LEG 1: the WINDOW block prints the minimum and maximum landable reduction, and the maximum is negative-controlled IN LINE -- the leg must be observed to FIRE one byte past it, else the run trips a floor at exit 2, so a window that has stopped discriminating cannot report a clean one. LEG 2: the self-test, where W4 deletes the subject and W5 is its silent half; READ THAT PAIR rather than the row total, which grows as rows are added. THE ROW COUNT IS A DATED OBSERVATION AND NOT AN EXPECTATION (0114): 21 rows when this card landed. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c2 per 0056; this card prose is UNTOUCHED."
---

A live document's per-part **transition debt** pins a baseline so the ceiling can only ratchet
**down**. The clause that enforces the direction has a consequence nothing states in prose:

> `live_doc_inventory._debt_row` **fails** when `actual + allowance < baseline` — *"more than
> one transaction quantum of stale headroom; lower the baseline so the ceiling can ratchet
> down"*.

So the largest reduction a commit may land, without touching the pin, is

```text
max_reduction = (actual − baseline) + allowance        # i.e. drift + one allowance
```

and [`0084`](../decisions/0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md)
§(a) rules that the pin moves in a **later** commit than the reduction it measures — *"a ratchet
that fires in the same commit as the thing it measures cannot show that anything moved"*. The
two together mean **a repair larger than one allowance is unlandable in the shape the decision
record prescribes**. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.35` owns that contradiction and
is `deferred` under the cap ([`0104`](../decisions/0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md)).

## Why this bites exactly where the repair is biggest

The mechanism is proportional to the **allowance**, which is one *ordinary* update — while the
gap between a part and its health target is what a debt record exists to quarantine, and is
routinely one to two orders of magnitude larger. `USER_GUIDE.md`'s `Tool matrix sweeps` part
measured **73,215 B** against a **2,048 B** health target and a **73,728 B** debt-sized ceiling,
with a **1,292 B** allowance: the landable window is **779–2,524 B**, while the part's largest
prose paragraph — one banked Phase-4 gate bank the text itself calls *older … historical
evidence*, whose canonical home under `README.md`'s own routing table is `docs/evidence/` — is
**27,123 B**, **10.7×** the window on its own.

## The two things to do rather than re-derive

1. **Ask the instrument, not the arithmetic.** `scripts/tool_matrix_part_budget.py` reports the
   window by *calling* `_debt_row` at candidate cuts, so it cannot drift from the predicate the
   driver runs, and it floors if the leg is ever observed not to fire past the bound it reports.
2. **Size the operation before naming its owner.** `0061`'s general check — *write down the
   figure the record pins, then ask what the operation does to that figure* — has a companion
   here: also ask whether the figure may move that far **in one commit**.

## What the window is NOT

It is not a health target and not a plan. Reducing a part by the maximum leaves it still far
above its target; it buys transactions of headroom, which is what unblocks the next mandatory
edit, not compliance. And an **empty** window (minimum above maximum) is reachable only where a
record's ceiling quantum and its owned allowance have drifted apart — with the two equal, the
bounds reduce to `baseline ≤ ceiling`, which `_derive_debt_ceiling` guarantees by construction.
See [[a-fixpoint-converges-for-content-not-for-history]] for the sibling property of the pin
itself, and [[a-delegated-bound-expires-when-its-owner-closes]] for what happens to the
remediation owner when a repair lands.
