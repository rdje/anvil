---
id: a-delegated-bound-expires-when-its-owner-closes
title: A declaration that delegates its bound to another work unit — *"bounded by the transition owned by `.10`"* — becomes false the moment that unit closes without delivering it, and no gate re-reads it
answers:
  - "why did a registry role claim a bound that never happened"
  - "how do I record that another task owns a surface's limit"
  - "a task tree closed but the thing it promised did not land"
  - "why does no doctrine check catch a stale role field"
  - "can a check verify a promise about a future commit"
  - "docs/tasks/ aggregate is not bounded by anything"
  - "did .10's seal shrink the task-tree collection"
  - "why is a headline metric improving while the thing it measures gets worse"
  - "surface granularity hid a member-level regression"
  - "how should a registry name a bounding operation"
date: 2026-08-12
status: current
tags: [containment, doctrine-enforcement, gate-quality, honest-limits, measurement, gotcha, registry]
evidence: docs/live-doc-registry.json (the `task-trees` record's `role`, which still reads *"bounded by the CLOSED-TREE ARCHIVE TRANSITION owned by .10"*); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.10` Closure (which repeats the claim at the moment of closing) and `.4b2`'s split (which measured it false, and registered `.16`); LIVE_DOCUMENT_SIZE_CONTAINMENT.md *Registry and mechanical enforcement* (the minimum fail list has no clause for a bound whose operation never ran); DOCTRINE_ENFORCEMENT.md §9 (a deterministic check reads the tree, and a promise about a future commit is not in it)
reverify: "git ls-files --with-tree=8928e05 docs/tasks/ | wc -l; git ls-files docs/tasks/ | wc -l; git log --oneline --diff-filter=D -- docs/tasks/; echo deletions-exit=$?; python3 -c 'import json,sys;d=json.load(open(sys.argv[1]));print([s[sys.argv[2]][:80] for s in d[sys.argv[3]] if s[sys.argv[4]]==sys.argv[5]])' docs/live-doc-registry.json role surfaces path docs/tasks/; echo role-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the registry leg was unreachable until REVERIFY-EXECUTABILITY.6c2. That leg also had to be REWRITTEN rather than merely moved: it was held as python3 -c plus escaped double quotes, which would have become .1 defect the moment it entered the command region, so it now passes every string through argv and carries no quote a YAML double-quoted scalar cannot hold. THE STABLE CLAIM IS THAT THE DELETION LOG IS EMPTY -- .10b seal removed 70 rows from docs/TASK_TREE.md and ZERO files from the collection that index names -- and that the registry still describes this surface as one unique work record per unit, read by lookup. WHAT THE FIRST TWO LEGS ASSERT IS THEIR EQUALITY, NOT THEIR VALUE, AND THE MECHANISM IS MEASURED RATHER THAN ASSUMED: git ls-files --with-tree=T re-adds paths REMOVED since T, so the two counts differ by exactly the number of files deleted since 8928e05 and are equal iff none was. Re-derived on scripts/, which HAS a deletion where docs/tasks/ has none: the two listings there differ by exactly 1 and the deleted path is in the first and not the second. THE VALUES THEMSELVES ARE DATED OBSERVATIONS AND NEVER EXPECTATIONS (0114): 89 and 89 when this card landed, 100 and 100 on 2026-08-28. BOTH grow together as trees are registered, so a larger pair is the collection growing; only a DIFFERENCE between them is a finding. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c2 per 0056; this card prose is UNTOUCHED."
---

`docs/live-doc-registry.json` declared `docs/tasks/`'s containment by **pointing at another
leaf**: *"its long-term aggregate is bounded by the CLOSED-TREE ARCHIVE TRANSITION owned by
`.10`, not by a cap on the live collection."* That was a reasonable thing to write. `.10`
then ran, executed a real atomic seal, and **closed** — its own Closure text repeating the
claim — and the collection was **not bounded by any of it**.

| What `.10b` actually did | What the delegated bound needed |
| --- | --- |
| removed **70 rows** from `docs/TASK_TREE.md` | remove **members** from `docs/tasks/` |
| collection: **89 files before, 89 after** | fewer files, or a declared file-count bound |
| files ever deleted from `docs/tasks/`: **0**, over the repository's whole history | a bounding *operation* that can run again |

A row leaving an index removes nothing from the collection the index names. The two
surfaces were never bounded by one operation, and the aggregate is monotone across every
sampled revision — 2 files / 10,891 B at the first commit to `docs/tasks/`, 89 files /
3,800,181 B at the leaf that discovered this.

**Why no gate saw it, and why that is structural rather than an oversight.** The
containment instrument has three modes with teeth — `--classify` (every derived surface has
a record), `--axis-liveness` (declared arithmetic re-derives), `--debt` (a pin is monotone
and owned) — and **none reads a `role` field**, because a role is prose. The one clause
inside it that *is* mechanical, *"bounded by X"*, is a promise about a **future** commit,
and `DOCTRINE_ENFORCEMENT.md` §4(3) requires a check to be a deterministic function of the
tree it is handed. A tree does not contain what a later tree will do.

**So the repair is not a prose gate** — [`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md)
measured what one of those is worth. It is to make the delegation **resolvable**: carry the
bounding operation as a **leaf id in its own field**, the way `transition_debt` already
carries `remediation_owner` and `--debt` already resolves owner ids against `docs/tasks/`
rather than trusting the string. Then *"the operation that bounds this surface has reached a
terminal status while the surface is still over its limit"* is a **derivation**, not a
reading — and it fires at exactly the moment this one went quiet.

**The second half is a measurement lesson and it travels further than this doctrine.** The
same commit that cleared the 262,144 B hard-refusal ceiling on `docs/TASK_TREE.md`
(`.10c2`) pushed the containment tree's *own* work record past that ceiling — refused
members of `docs/tasks/` going **2 → 3**. Its Verification Log's *"repository read-path
breaches fall 2 → 1"* is **true**, and it is measured at **surface** granularity, where a
collection that is already breaching cannot breach harder. The headline improved while the
thing it summarizes got worse. That is not a wrong number; it is a number answering a
different question than the reader's, and the fix is to report the **granularity** beside
any count whose subject is a collection.

Related: [[a-clean-residual-only-covers-its-own-universe]] — there the *set of subjects* was
too narrow; [[a-capacity-ceiling-is-rarely-one-number]] — there the *set of failure modes*
was. Here it is the **set of moments**: the claim was checked when written and never again.
[[shadow-enumeration-classification]] is the sibling shape — a copy that goes stale — of
which this is the *forward-dated* case, a copy of something that had not happened yet.
