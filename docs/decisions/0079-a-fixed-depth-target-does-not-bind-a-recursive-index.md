---
id: a-fixed-depth-target-does-not-bind-a-recursive-index
title: A fixed navigation-depth target does not bind a RECURSIVE index — depth ≤ 2 over a trie IS the flat partition, so the per-file bound and the fixed target cannot both hold
answers:
  - "why is docs/knowledge/ index_depth 3 against a target of 2"
  - "what does a recursive index owe a navigation-depth target"
  - "why is fixed_index_depth_target inapplicable"
  - "can the knowledge map be flattened to depth 2"
  - "what bounds navigation depth when there is no fixed target"
  - "is index_depth a minimum or a maximum over routes"
  - "what is scripts/km_navigation_depth_probe.py"
  - "how deep does a reader actually descend the knowledge map"
  - "why was the navigation depth target not raised"
  - "is a navigation depth breach a debt or a misclassification"
date: 2026-08-17
status: accepted
tags: [live-document-containment, knowledge-map, navigation, measurement, honest-limits, portable-standard]
evidence: "scripts/km_navigation_depth_probe.py (the tracked producer, 14 rung-R1 --self-test rows since the 2026-08-17 amendment); scripts/control_paged_index_shape.py (11 rows, the negative control for the ELIGIBILITY narrowing the 2026-08-17 amendment makes; M1/M2 are its anti-vacuity pair); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md leaf -2.37 (the owning leaf and its own first measurement, corrected here); docs/live-doc-registry.json (the `knowledge-cards` record's `navigation` block and `class_limits.maintained_reference.index_depth_target_scope`); scripts/live_doc_inventory.py (`nav_state`, `navigation_state`, `index_shape`, `authority_report` — the measurement and the four gated legs); scripts/control_authority_declarations.sh rows H0/H1/H1b/H2/H3/H4 (the control, of which H2 and H3 are the FLAT case); docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md §(1) and §(5) (the ruling this is a consequence of); docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md (the unreachable-target precedent, and the test applied here); docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md (the same finding on the aggregate axis); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the `maintained_reference` row: 'bounded complete mandatory index and navigation depth')"
reverify: "python3 scripts/control_paged_index_shape.py; echo paged-shape-exit=$?; python3 scripts/km_navigation_depth_probe.py --self-test; echo depth-self-test-exit=$?; python3 scripts/km_navigation_depth_probe.py; echo depth-exit=$?; bash scripts/control_authority_declarations.sh; echo authority-control-exit=$?   # AMENDED 2026-08-29 by REVERIFY-EXECUTABILITY.4c, replaced outright on the 0030 precedent and non-silently per 0056. WHAT WAS BROKEN: this field OPENED with prose — READ THE ELIGIBILITY AMENDMENT FIRST — and its four commands were spread through that prose and through the trailing comment, so a reader pasting it got a bash syntax error at the first parenthesis and NONE of the four ran. A reverify: is ONE LINE: everything before the single trailing hash is EXECUTED and everything after it is INERT, so a command in either place was unreachable. All four are now legs, in the order the record wants them read, each echoing its own exit status. THE COMMANDS ARE UNCHANGED. READ THE 2026-08-17 ELIGIBILITY AMENDMENT FIRST: section (d)'s predicate was narrowed from paged to distributes_members, which is why control_paged_index_shape.py is leg 1 rather than an aside — its M1 and M2 are the anti-vacuity pair. In leg 2 the load-bearing rows are F6 and F7, the BASIS cross-check in both directions and against the live tree, S6, where a split node carrying a member of its own BREAKS the equivalence so the leg is measured rather than a restatement of its own definition, and S3, because min and max are different quantities and a leg returning one number passes neither half. CORRECTION, ADDITIVE AND NOT ABSORBED: the replaced text said leg 4 expects 36/36; it is 38, and the two extra rows were added to that control after this line was written. A fixture row count moves only on a reviewed edit, so it is CORRECTED here rather than re-dated — the distinction .6c5 recorded. THE COUNTS DRIFT BY CONSTRUCTION AND THIS RECORD IS ONE OF THEIR INPUTS: every fact card and every decision record's answers keys move the member count, the bucket bytes and the shard set, so do NOT pin 93, 62667 or 232, and QUOTE THE BASIS LINE the probe prints above every figure. READ THE STABLE CLAIMS: the equivalence holds, the minimal flatten exceeds the bound, and the reported depth is a minimum while the worst route exceeds it. In leg 4 read H2 and H3, the FLAT case in both directions, which are what prove a record cannot adopt the route this record opens. DATED OBSERVATION, never an expectation: on 2026-08-29 leg 1 reads 11 passed 0 failed, leg 2 reads 14 passed 0 failed, leg 3 reads IDENTICAL: True with flattening AVAILABLE: False, and leg 4 reads 38 passed 0 failed. This record is FALSIFIED the day a flatten set fits inside the bound, or the day the equivalence leg reads False."
---

# 0079 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.37`: a fixed depth target does not bind a recursive index

## Context

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` bounds a `maintained_reference` collection with, among
other things, *"bounded complete mandatory index **and navigation depth**"*. ANVIL derives
that depth target — **2** — from `book/src/SUMMARY.md`, and `live_doc_inventory.py` re-measures
the anchor on every run so the number can never drift upward to meet a surface.

[`0076`](0076-a-bounded-shard-set-must-be-allowed-to-grow.md) then bought `KNOWLEDGE_MAP.md`
a **bounded** index by making it **recursive**: a trie of shards, each ≤ 32,768 B. A recursive
index has depth by construction, so when `-2.4b2` moved `docs/knowledge/` into the class it
entered declaring `index_depth: 3` against a target of `2`, with the tension registered as
`-2.37`.

Neither clause is wrong, and that is the whole difficulty. The bound is what makes each step
readable in one call; the depth target is what keeps a member findable. The class states both
and says nothing about what happens when satisfying one costs the other.

## Decision

### (a) The premise was re-measured before anything was ruled, and it moved in two particulars

`-2.37`'s acceptance required the measurement to be re-derived rather than inherited, and
this tree's standing instruction is that *every predecessor leaf that ran its own first
measurement step falsified something*. Both corrections make the repair **cheaper** and
neither moves the conclusion — which is the direction worth recording, because it is the one
an author is least motivated to look for.

| `-2.37`'s own first measurement | Re-derived here | Cause |
| --- | --- | --- |
| the deep members reach via `what.md → what__does.md` and `how.md → how__many.md`, so the repair set is **{`what`, `how`}** | the repair is a **set cover** over each deep member's top-level ancestors, and the minimal set is **{`what`} alone** | it read **one** minimal parent per deep member where there are **2** and **4**. Naming one implies a uniqueness that does not hold |
| subtree bytes **64,490** / **62,222** | **64,121** / **61,852** (and `why`, unmentioned, at **47,770**) | it counted the **LF** the doctrine's own *"excluding LF and an optional preceding CR"* excludes — exactly one byte per row, over 369 and 370 rows |

**The figures are now reproducible, which they were not.** They came from ad-hoc work that
left no producer — the leg-3 breach [`0075`](0075-a-proximity-predicate-is-not-an-endpoint-binding.md)
ruled on and `0076` repaired for the shard-boundary measurement — so they are promoted into
`scripts/km_navigation_depth_probe.py` here, which reads the **emitted** shard set rather
than a cost model.

### (b) Outcome (a) FLATTEN is unavailable, and it was tested rather than passed over

The acceptance said to measure flattening **first**, *"because the shard bound is what forces
the split and a wider node may simply breach it, in which case (a) is unavailable rather than
merely costly."* Re-derived over the emitted set: **46** top-level nodes, **3** of them split.

| node | subtree row content bytes | × the 32,768 B bound |
| --- | ---: | ---: |
| `how.md` | 64,121 | 1.96 |
| `what.md` | 61,852 | 1.89 |
| `why.md` | 47,770 | 1.46 |

The **minimal** flatten is `what.md` alone — `bug-hunt-cli.md`'s only top-level ancestor, so
it is forced, and it happens to cover the second deep member too — at **1.89×** the bound.
Flattening breaches the very bound the trie exists to hold.

**Note the shape of the cause, because it is the transferable half.** Those top-level nodes
are **tiny** (`how.md` is 1,145 B, `what.md` 4,866 B) precisely because they are *index*
nodes. Reading a node's own size instead of its subtree's would have reported flattening as
free.

### (c) The target is not merely missed — over a recursive index it is UNSATISFIABLE, and that is measured

This is the step the ruling rests on, so it is measured rather than argued:

> **A member sits at the depth target iff at least one of its question keys' first tokens
> falls in a bucket that did NOT have to split.**

Re-derived: **91** members reachable from an unsplit top-level node, **91** measured at the
target, and the two sets are **identical**. The probe's `S6` row proves that leg is not a
restatement of its own definition — give a split node a member of its own and the identity
**breaks**.

So *"every member at depth ≤ 2"* is *"no bucket splits"* is **a one-level trie** — exactly
the flat partition `-2.5b` refuted and `0076` §(1) rejected, on the finding that *a shard's
extent is the questions falling in it, and that grows with the fact count exactly as the root
view does*. **The per-file bound and the fixed depth target cannot both hold**, and the
conflict widens with the collection rather than closing.

Therefore outcome **(c) — accept the debt permanently — is refused**, and refused on
[`0066`](0066-a-target-no-admissible-derivation-can-reach.md)'s own test rather than on
preference: compute the ceiling of the space the repair can reach, and if the floor sits
above it, the number was never the problem. A debt needs an operation that can repay it and
this one has none. **A debt with no possible repayment is not a debt, it is a
misclassification** — [`0060`](0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md)'s
finding on the aggregate axis, arriving on the navigation one.

### (d) The ruling: outcome (b), scoped to the SHAPE — and it is the vocabulary this class already has

The fixed depth target binds a **flat** index and not a **recursive** one.

This is not a new mechanism. `-2.4c` already established the pattern one field over: a
`query_contract` front door names no member, so `--authority` measures its `index_entries` as
**`inapplicable`** and the record must then name `index_entries_replaced_by` and
`index_entries_authority`. The doctrine's *"explicitly inapplicable rather than silently
unlimited"* is the same sentence, and `fixed_aggregate_target` is the same move a third time.
So the depth axis takes the same shape:

- `navigation.fixed_index_depth_target` is `2`, or `"inapplicable"`;
- **the value is measured from the TREE, never declared.** `index_shape()` reports whether the
  index actually pages, and the declaration is drift-checked against it in **both**
  directions — a flat door claiming the route fails, and a recursive one declaring the number
  fails too. A record cannot adopt this;
- an `"inapplicable"` record owes `index_depth_governed_by` and `index_depth_authority`, and
  a **flat** record may not carry either, because a replacement named where nothing was
  replaced reads as a waiver the record does not have;
- the class policy is declared **once**, at `class_limits.maintained_reference.index_depth_target_scope`,
  and its absence is a hard failure — the same treatment `fixed_aggregate_reason` already has.

### (e) What governs a recursive index's depth instead — three properties, not a constant

A constant says how deep the index is allowed to be *today*. These say what is true at every
fact set:

1. **The per-file bound.** Every emitted file is ≤ 32,768 B, asserted set-wide in three
   directions plus the bound by `KNOWLEDGE-MAP` on **every commit** (E3 and E4). Each *step*
   of the descent is one call — which is the property a depth number was standing in for.
2. **Minimality of the split.** `gen_knowledge_map.sh` divides a node only where its own rows
   exceed that bound, and the tree is pure recomputation with no state between runs
   (`0076` §(3)). **No level exists that the bound did not force.** The predicate is read from
   the **producer** rather than from a description of it.
3. **A reader-keyed descent.** Each level consumes one token of the question the reader
   already holds (`KNOWLEDGE_MAP_ARCHITECTURE.md` §7), so depth follows how many tokens
   separate one question from another — **1,656** keys at min **3** / median **9** / max
   **19** — and **not** the fact count, which is the growth law a fixed target would have to
   be raised against.

### (f) Why this is not the move `.17` forbids, stated exactly

`-2.37`'s acceptance warned that (b) *"is one keystroke from the forbidden move"* and is
admissible **only** as a different measurement for a different artifact. Four things are
therefore true and each is checkable:

- **The number did not move.** `INDEX_DEPTH_TARGET` is still `2`; the anchor is still
  `book/src/SUMMARY.md`; `--authority` still re-measures it every run and still **fails**
  rather than following it upward.
- **The target still has a subject.** `USER_GUIDE.md` is still over it, with owner `.11`.
  A scoping that emptied the target would be `DOCTRINE_ENFORCEMENT.md` §9's vacuous pass.
- **The anchor is the wrong shape for the exempted artifact, and that is measured.**
  `SUMMARY.md` carries **29** link targets, **29** distinct, **0** duplicated — a
  hand-authored index naming every member exactly once. It is this class's reviewed instance
  for the **flat** shape and for no other; ANVIL has no reviewed recursive instance, and
  fitting one to the map is the move `0036` §(c) forbids.
- **Nothing is hidden.** `index_depth: 3` stays declared, stays drift-checked, and
  `--authority` prints the affected surface **with its measured depth** under its own heading
  rather than dropping it from the report.

### (g) The honest limit, stated rather than discovered — and it does not change the ruling

`index_depth` is a **minimum over routes**. That is correct where a member is indexed once,
which is why the question never arose for the anchor. It **understates** a question-keyed
index, where the reader's route is chosen by *their* question and not by the index.

Re-derived: reported depth **3**, worst actual route **5**, and **68 of 93** members
(**73.1 %**) pay more than the reported number. The aggregation is registered as `-2.38`.

**The ruling above does not depend on which number is used** — both 3 and 5 exceed 2, and
§(c)'s equivalence uses neither.

## Consequences

- `docs/knowledge/` leaves the *"index deeper than the target"* class and enters a named
  third class in `--authority`'s navigation footer; `USER_GUIDE.md` remains the sole member
  of the first.
- `--authority` gains **five** gated legs (the drift check on `fixed_index_depth_target`, the
  two companion requirements, their flat-side prohibition, and the class-scope statement) and
  `control_authority_declarations.sh` goes **29 → 36** rows (counted from the script, not
  quoted: `TOOLBOX.md` §10 still said **23**, and the `-2.5a` note said **31**).
  **`H0` and `H2` are the pair to read**: they assert opposite verdicts on two records in one
  run, so an eligibility predicate returning a constant passes neither half.
- **Three control rows went stale in the commit that added the field they sit beside** — `B`,
  `G2b` and `G2f` carry the registry's literal key order, and inserting a key between
  `index_depth` and `index_entries` stopped their substitutions matching. `negative_control.sh`
  reported it as **exit 9, the mutation never landed**, which is the loud half of the `-2.26`
  class doing its job. Repaired in the same commit.
- Two leaves open: **`-2.38`** (the min-over-routes aggregation) and **`-2.39`**
  (`DOCTRINE_ENFORCEMENT.md` §10 quotes a token read ceiling of **≈ 60,609 B** that
  `TOOLBOX.md` §10 and [`0070`](0070-a-pointer-file-is-bounded-by-its-section-set.md) §(c)
  refined to **≈ 71,227 B** at `-2.12`; the derived cap is unaffected at either value, the
  quoted input is stale — found while re-deriving a figure this record nearly published from
  memory).
- **Honest limit, stated rather than implied.** None of this is in
  `scripts/check_doctrines.sh`: no mode of `live_doc_inventory.py` is registered in the driver
  until `-2.8`, so these five legs run when someone runs them. That is `0066`'s own conceded
  limit, unchanged.

## Amendment `2026-08-17` — the byte figures above were taken BEFORE this record existed, and this record is one of its own inputs

**Additive, per [`0038`](0038-changes-md-position-repair-by-pointer.md) / [`0031`](0031-ssd-volume-exclusivity.md): nothing above is rewritten.** Raised by the owner asking
whether the published findings were signoff-grade; re-derived rather than defended, and the
answer is that **four figures were not**. `-2.40` owns the repair.

**What went wrong.** The Knowledge Map is generated from the `answers:` front matter of every
record under `docs/decisions/` — *including this one*, which carries ten keys. So writing this
record **moves the basis every figure in it is a function of**. The figures in §(a)/§(b)/§(e)
were measured at **170 facts / 1,656 question keys**, and the commit that publishes them
(`20abc0c`) had already regenerated the map to **171 / 1,666**. They therefore reproduce **at
no commit at all** — [`0051`](0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)'s
*stale on arrival*, arriving through a generated artifact.

**This trap was already on the record and was not heeded.** [`0076`](0076-a-bounded-shard-set-must-be-allowed-to-grow.md)
§Context hit exactly this — *"this record has nine keys … so the figures were first taken at
1,618 rows, before this file existed, and then re-taken after it did"* — and its `reverify:`
names the stable claims for the same reason. Reading that and repeating the mistake is the
finding, not the arithmetic.

| figure | published | at `20abc0c`, the publishing commit | at `9c1fb5a` |
| --- | ---: | ---: | ---: |
| `how.md` subtree row bytes | 64,121 | **64,334** | **64,334** |
| `what.md` subtree row bytes | 61,852 | **62,479** | **62,667** |
| `why.md` subtree row bytes | 47,770 | **48,386** | **48,386** |
| minimal flatten, × the bound | 1.89 | **1.91** | **1.91** |
| question keys (§(e)) | 1,656 | **1,666** | **1,669** |

**Every correction moves the cost UP, so the ruling is strengthened rather than weakened** —
flattening was already unavailable at 1.89× and is unavailable at 1.91×. **That is not a reason
the error was harmless.** A figure nobody can reproduce is unusable whichever way it errs, and
had it moved the other way the conclusion would have been reached on a number that never
existed. Unchanged and re-confirmed at both commits: **93** members, **91** at the target,
**2** past it, **46** top-level nodes, **3** split, the equivalence **91 = 91**, and the token
distribution min **3** / median **9** / max **19**.

**The repair is mechanical, not a resolution to be careful.** `km_navigation_depth_probe.py`
now reads the basis out of the map's own header and **prints it above every figure**, with the
one-of-its-own-inputs warning beside it; and it **cross-checks** the declared shard count
against the walk, so a basis that does not describe the tree is a floor rather than a footnote.
Rows `F5`/`F6`/`F7` hold all three, `F6` in both directions and `F7` against the live tree.

**Transferable rule, and it is the sharper half of this record: an instrument that measures a
generated artifact must print the basis its figures are a function of, because the author most
likely to quote a stale one is the author who is changing that basis in the same commit.**

**Transferable rule: when two clauses of one contract cannot both be satisfied, check whether
satisfying one is *equivalent* to a design the project has already rejected — if it is, the
missed clause is not a debt and not a target to raise, but a measurement that does not apply
to the artifact, and the honest repair is to say which shapes it binds and name what governs
the rest.**

---

## Amendment `2026-08-17` — the eligibility read the wrong bit, and the second paged shape is what exposed it (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6b1`)

**Additive. Not one byte above is rewritten** (`0038`, `0031`; the `0064` §(f) treatment
`-2.24` used on `0067` and `-2.40` used on this record). The **ruling is unchanged** — a fixed
depth target does not bind an index that distributes its members across a recursive shard set,
and `docs/knowledge/` is exactly that. What is narrowed is the **predicate** §(d) made the
eligibility test.

### The bit §(d) chose could not tell two paged shapes apart

§(d) reads *"`fixed_index_depth_target` is 2 or `inapplicable`, **MEASURED FROM THE TREE** by
`index_shape()`'s new `paged` bit"*, and that was sound while the only paged surface in the
repository was the one this record is about. `_paged_index_shape` answers **"is a generated page
reachable from this index?"** — and `-2.6b` measured, by execution on constructed input, that two
different shapes answer it the same way:

| constructed case | `paged` | member depth | what §(d) would declare |
|---|---|---:|---|
| every member named in the **ROOT**, plus a generated page carrying only a **lookup** set | `True` | **1** | `inapplicable` — **wrong** |
| the members themselves live **on the pages** (`docs/knowledge/`'s shape) | `True` | **2** | `inapplicable` — correct |
| a flat index, no page at all | `False` | 1 | `2` — correct |

**The first row is the defect, and it is `0080`'s subject arriving here.** That record rules
`docs/TASK_TREE_INDEX.md` into exactly that shape: the id domain leaves the root for a trie of
bounded shards while **every member stays named in the root**. Under §(d)'s predicate that
surface would have declared a depth target it plainly **reaches** `inapplicable` — which is the
move §(f) of this record forbids by name, and `DOCTRINE_ENFORCEMENT.md` §6.1's classification
asserted ahead of its measurement.

### The narrowing, and why it is the property this record actually argued

`_paged_index_shape` now derives a **second** bit in the **same walk over the same data** —
`distributes_members`, true when some member is reachable only *through* a page — and
`navigation_state()` reads **that** for the eligibility. Two facts from one derivation, so there
is no step to keep in sync.

It is the property §(c) argued rather than a new one: the per-file bound and the fixed target
*cannot both hold* precisely when bounding the shards **moves a member**. An index that pages a
lookup set moves nothing, so both clauses hold and the target binds.

**The alternative was measured and rejected.** Making `_paged_index_shape` return `None` for that
shape (so the flat model applies) reads `entries` **93** and `depth` **2** for a sharded task
index — the declared values — but only because the flat branch counts `INDEX_ENTRY_RE` lines and
a shard entry rendered `- **label** → [link](…)` is not one. Render it `- [label](…)` and the
same branch reads **147**. That is a pass on an accident of the render, which is the vacuity
class [`0037`](0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) measured; the
paged branch counts **members** and is render-independent.

### What did not change, and how that is known

`python3 scripts/live_doc_inventory.py --authority` is **byte-identical** either side of the
narrowing — the requirement `-2.4b1` imposed when it added the branch. On the live tree
`docs/knowledge/` reads `paged: True` / `distributes_members: True` and keeps `inapplicable`;
`docs/tasks/`, `docs/decisions/` and `docs/evidence/` read both bits `False` and keep the fixed
target. **Every figure in this record stands**, including §(g)'s honest limit and `-2.40`'s
corrected byte figures, none of which the eligibility bit feeds.

**Negative-controlled, and the pair to read is `M1`/`M2`.**
`scripts/control_paged_index_shape.py` (11 rows, rung R1 throughout — constructed fixtures and an
**in-process** rebind, so `0047`'s *the mutation never landed* cannot occur) rebinds the
eligibility to the **old** bit and requires case A's verdict to **flip**, while case B's stays
put. Every other row would pass for a predicate narrowed to a constant; only that pair would not.

**Transferable rule: a flag that selects WHICH MODEL measures a surface is a classification, so
it must be scoped to the case it actually changes — and a predicate written while one shape
existed cannot be assumed to discriminate the second. Before emitting a new artifact shape, ask
which of the checker's branches it selects, and whether that branch's ruling is about your
shape.**
