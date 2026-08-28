---
id: a-bounded-index-inside-an-unbounded-file-is-not-bounded
title: A bounded index inside an unbounded file is not a bounded index — the maintained_reference clause binds the artifact a reader OPENS, and this repository measures that adjective nowhere
answers:
  - "which file is a collection's bounded complete mandatory index"
  - "is a bounded section inside a big file a bounded index"
  - "why can docs/knowledge/ still not be maintained_reference after the map was sharded"
  - "what does bounded mean in the maintained_reference containment clause"
  - "does anything check that a collection's index is readable in one call"
  - "why is docs/knowledge/README.md not really named by the knowledge map"
  - "how do I tell whether a front door NAMES a member or merely mentions its filename"
  - "what is scripts/mandatory_index_bound_probe.py"
  - "how do I state a blocker as a condition instead of as a leaf id"
date: 2026-08-16
status: accepted
tags: [containment, registry, maintained-reference, read-path, measurement, honest-limits, knowledge-map]
evidence: "scripts/mandatory_index_bound_probe.py (the tracked producer, 16 rung-R1 --self-test rows); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md `-2.4b` (the owning leaf) and `-2.33` (the registered residue); docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md §(d) (the blocker this record re-states as a condition); docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md §(5) (`KNOWLEDGE_MAP.md` AS A WHOLE is not bounded, said by the record that bounded its root view); docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md §(c) (the checker-mode migration trap); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the `maintained_reference` row and the *Core invariant*); scripts/live_doc_inventory.py `authority_report()` / `navigation_state()` / `front_door_completeness()` (the four navigation legs, none of them a size, and the naming predicate); docs/live-doc-registry.json → the `knowledge-map` surface's own `root_view.honest_limit`"
reverify: "python3 scripts/mandatory_index_bound_probe.py; echo probe-exit=$?; python3 scripts/mandatory_index_bound_probe.py --self-test; echo selftest-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the --self-test leg was unreachable until REVERIFY-EXECUTABILITY.6c4. LEG 1 expects FOUR collections selected FROM THE REGISTRY front-door completeness declarations, never a list. READ THE STABLE CLAIMS, not the byte counts, which drift with every record and every card: KNOWLEDGE_MAP.md is the ONLY declared complete index over the hard refusal ceiling, docs/decisions/INDEX.md is over the estimated truncation ceiling, and exactly ONE member of one collection is reached by no resolving link -- docs/knowledge/README.md, which is not a fact card. This record is FALSIFIED the day scripts/live_doc_inventory.py --authority grows a leg that measures a declared index SIZE: the whole ruling is that the adjective is unmechanized, so a mechanism for it retires the finding. IN LEG 2 read S3/S3b and S7/S7b as PAIRS rather than singly -- the first pair proves the link resolver live in both directions on ONE member, and the second records that a foreign URL ENDING in a member basename still satisfies the --partitions fallback, which is the finding arriving inside its own control. S1/S1b sweep both ceilings so a leg returning a constant passes neither. Its row total is a dated observation per 0114 and grows. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0077 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4b`: a bounded index inside an unbounded file is not a bounded index

## Context

[`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) §(d) blocked
`-2.4b` on one sentence: `docs/knowledge/` cannot take `maintained_reference` because *"the
class requires a **bounded** complete mandatory index"* and its declared index —
`KNOWLEDGE_MAP.md` — was not one. `-2.5b2` then sharded that map, and
`--operations` now reads `root_view` and `shards` both **`reused`**, bounded over actual
bytes on every commit.

So the blocker's stated condition is discharged and the leaf's question is no longer
*"is the index bounded?"* but **which file the clause is about**. The root index is
**3,708 B** over 45 entries; the file that carries it is **321,286 B**, because
**317,167 B — 98.7 %** of it is the `Facts (by id)` catalog that
[`0076`](0076-a-bounded-shard-set-must-be-allowed-to-grow.md) §(5) put out of its own
scope and left to `-2.5c`.

The acceptance offered those two readings and required the leaf to **decide, not assume**.

**The measurement basis is stated, because this record is one of its own inputs** —
`0076`'s treatment, reused rather than rediscovered. This file carries nine `answers:`
keys, so landing it grows the very catalog it measures: the figures were first taken at
**317,916 B / 313,797 B**, before it existed, and **re-taken after it did**. What did *not*
move is the root index — **3,708 B over 45 entries**, unchanged across the addition,
because a new fact adds catalog and adds rows to a shard, and only splits a trie node when
one outgrows the bound. That invariance is the ruling's own evidence: the bounded thing and
the growing thing are separable, and they are not separated by the file boundary.

## Decision

### (a) The clause binds the artifact a reader OPENS

Not a section inside it, and not an abstraction over a set.

The ground is the doctrine's own *Core invariant*, which is about documents and not about
regions: **"No surface may be both an indefinitely growing history and a mandatory current
read."** `KNOWLEDGE_MAP.md` is exactly that today — the mandatory entry point of
`docs/knowledge/`'s read path, carrying an id-keyed catalog that grows one section per
fact forever.

And the consequence is not rhetorical. Measured `2026-08-16` and **observed rather than
extrapolated**: at 321,286 B the file is **refused outright** by the hard single-read
ceiling `--census` declares (262,144 B, *observed, exact* — the loud ceiling, not the
estimated token one). A reader cannot open it. Whatever is at the top of it is not
reachable in one call, so a 3,708 B index sitting there is bounded in a sense no reader
can spend.

> **A bound on a region of a document is not a bound on the document.** The class asks for
> a *bounded index* because a reader must be able to load it; the unit that gets loaded is
> the file.

### (b) `-2.4b` is therefore still blocked — and the blocker is re-stated as a CONDITION, not a leaf id

The unblock condition is: **the file carrying `docs/knowledge/`'s complete mandatory index
is itself within the single-read ceiling.**

`-2.5c` is the leaf most likely to discharge it, since the catalog is 98.7 % of the file —
but naming a leaf as the blocker is the promise [`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md)
§Consequences warns against: `-2.5c` may legitimately rule that the catalog **stays**
(`-2.5a` made it the only in-file home of the stripped `reverify` field), and a blocker
pinned to that id would then read as discharged when nothing had changed. A condition
cannot go stale that way; it is re-measured by the probe on demand.

### (c) The adjective `bounded` is mechanized NOWHERE, and the class already has a member that fails it

This is the half nothing would have asked, and it is what makes (a) a ruling rather than a
preference. `authority_report()` compares four navigation fields per record — `index`,
`index_depth`, `index_entries`, `entry_hops` — and **not one of them is a size**. So:

| Collection | complete mandatory index | bytes | single-read verdict |
| --- | --- | ---: | --- |
| `docs/tasks/` | `docs/TASK_TREE_INDEX.md` | 48,325 | ok |
| `docs/decisions/` | `docs/decisions/INDEX.md` | **135,813** | **truncated** |
| `docs/evidence/` | `docs/evidence/README.md` | 7,119 | ok |
| `docs/knowledge/` *(candidate)* | `KNOWLEDGE_MAP.md` | **321,286** | **REFUSED** |

`docs/decisions/` entered this class at `-2.4a`, in this tree, four commits ago, with its
navigation legs *measured before they were declared* — and its index is already past the
truncation ceiling. Nothing was wrong with that leaf's method; the leg simply does not
exist. **A clause enforced by an author reading prose is `DOCTRINE_ENFORCEMENT.md` §1's
*"trust me"* compliance, and this one had been enforcing `-2.4b`'s own blocker for two
days.**

The two ceilings are **not summed and not conflated**: the byte refusal is exact and
observed, the truncation ceiling is extrapolated from a handful of samples. `docs/knowledge/`
fails the certain one.

### (d) The COMPLETE leg has a live vacuity, and it is on the same member the subject leg already flagged

`front_door_completeness()` accepts a member as *named* when its path **or its basename**
occurs in the index text. That fallback is load-bearing and may not simply be deleted: an
index sitting beside its members links **relatively**, so the repo-relative path never
appears — **170 of 263** checked members (`docs/tasks/` 93, `docs/decisions/` 77) are proved
only through it.

It is also what lets a member the index does not index at all pass on an ordinary English
word. `docs/knowledge/README.md` is a **91-byte authoring note, not a fact card** — it is
the one member of that collection with no `answers:` block, which
`collection_bound_operation_probe.py` already reports as *"1 with NO state recorded"* — and
at `HEAD` it appeared **nowhere** in `KNOWLEDGE_MAP.md`. It passed because the string
`README.md` occurred 13 times there, in `git show HEAD:README.md`, in
`docs/evidence/README.md`, and in prose about other files.

**AND THEN THIS RECORD SATISFIED THE WEAK PREDICATE BY DESCRIBING THE DEFECT.** One of the
`answers:` keys above is *"why is docs/knowledge/README.md not really named by the knowledge
map"*, and the generator renders every question key into the catalog and into a shard — so at
the resulting tree that member's **full path** appears in the map twice and `--partitions`
now reads it as *named by path* rather than *named by basename*. **Nothing about the
collection changed.** The `link` verdict is unmoved: **no link in the map or in any shard
resolves to that member.** That is the argument for the stronger predicate in one line — a
completeness test a record can satisfy by *writing about* a member is not a completeness
test. Measured at the commit that publishes it, in the spirit of the basis note above, and
left in the front matter rather than edited out: the masking is the evidence.

`DOCTRINE_ENFORCEMENT.md` §9's acceptance test is *delete the subject and re-run it*. Here
the subject is already deleted and the clause still passes.

**A repair was measured before being registered**, so `-2.33` inherits a candidate rather
than a complaint: require the index to carry a markdown link whose target **resolves** to
the member, relative to the index's own directory. It reads **93/93**, **77/77** and
**92/93** — every load-bearing relative link kept, zero cry-wolf, and it isolates exactly
the one real case. What it cannot decide is the second half: whether
`docs/knowledge/README.md` is a *member* of that collection at all, or its front matter's
authoring note, which `docs/decisions/` answers by **excluding** `INDEX.md` from its part
selector.

## Consequences

- **`-2.4b` stays `blocked`** and leaves the ordered frontier; `-2.5c` takes order 1. The
  leaf's Verification records the ruling, on this tree's own precedent for `-2.4` and
  `-2.5`, which recorded a `SPLIT` while staying open.
- **`scripts/mandatory_index_bound_probe.py` joins the toolbox** as the re-runnable form of
  §(c) and §(d). Its universe is derived from each record's **front-door completeness
  declaration**, never from the lifecycle — because a collection is a *candidate* for this
  class before it is a member, so selecting on `maintained_reference` would be blind to the
  exact surface a reclassification leaf is deciding about. That is
  [`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md)'s own
  amendment — *executing a ruling must not shrink the record's falsifier* — applied at mint
  time instead of after.
- **`SESSION_BOOTSTRAP.md` Tier 3 carried a claim this record falsifies** and is repaired
  in the same commit: *"Since `-2.5b2` the rows live in bounded shards, so **every file on
  that path is readable in one call**."* Every file **after** the first is. The first is
  `KNOWLEDGE_MAP.md`, and it is refused. The sentence landed two commits ago in a **Tier-1
  mandatory read**, under all 11 doctrines green — `CLAIM_VERIFICATION.md`'s local note
  says in its own words that *no gate reads a claim published in prose*, and this is that
  class arriving in the file that routes every session's read.
- **Registered rather than swept: `-2.33`**, owning both mechanizations — the missing
  `bounded` leg and the naming predicate — with the measured candidate repair above. They
  are one leaf because they are one doctrine sentence read by two modes; **split it if they
  diverge**, which is `.19`'s condition and `0068`'s practice.
- **What this record does NOT claim.** It does not rule on the catalog — that is `-2.5c`'s,
  untouched here, and `0076` §(5)'s scope stands. It moves no ceiling, no baseline and no
  registry limit. It does not say `docs/decisions/` was misclassified: `-2.4a`'s ruling is
  unaffected, and what is new is a leg its class never had. And the probe is **not a gate**
  — the BOUND verdict moves with an environment fact and with ordinary growth, so gating it
  is `-2.33`'s decision to make with a controlled predicate, not this record's to assume.
- **Honest limit.** The naming leg proves a link **resolves**, never that it is *reachable*
  — a resolving link inside a fenced example would count. The class is measured empty
  today (all **262** resolving links survive a `strip_fences()` mask), and closing it needs
  that mask wired in, which is `-2.33`'s rather than this probe's to half-do.

---

## Amendment, `2026-08-16` (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4b`, audit of this record's own numbers)

**Additive. Not one byte above is rewritten** (`0038`, `0031`; the `0064` §(f) treatment `-2.24`
used on `0067` and `-2.4a` on `0068`). Two published figures are wrong, both found by re-deriving
them on request rather than by any mechanism — which is `CLAIM_VERIFICATION.md`'s local note in
one line: *no gate reads a claim published in prose.*

### (i) *"four commits ago"* is **44 commits ago**

§(c) says `docs/decisions/` entered the class *"at `-2.4a`, in this tree, four commits ago"*.
Re-derived: `-2.4a` is `ade0345`, `2026-08-14`, and `git rev-list --count ade0345..4824830`
returns **44**. The cause is transcription, not arithmetic — the leaf id `-2.4a` was read as
*four* — and it is exactly the class `CLAIM_VERIFICATION.md` §3 leg 1 exists for: a number
quoted from the project's own vocabulary rather than run.

**The finding is unaffected and is in fact stronger.** §(c)'s point is that a class member sat
past the truncation ceiling with no leg able to see it; **44** commits of that is a longer
unobserved window than **four**, not a shorter one. Nothing else in §(c) moves: the four
compared navigation fields are still `index` / `index_depth` / `index_entries` / `entry_hops`,
and `nav_state()` contains the string `bytes` **zero** times.

### (ii) *"13 occurrences"* describes the tree AFTER this record landed, not the tree the defect was measured on

§(d) attributes **13** occurrences of the string `README.md` to `HEAD`. Measured: **11** at
`1d688f0`, the parent — the commit where the defect was found — and **13** at `4824830`, this
record's own. The two added occurrences are the **full path**, introduced by this record's
`answers:` and `reverify:` fields, which is the masking §(d) already reports.

So the honest split, and it sharpens the point rather than softening it: the clause passed on
**11 foreign occurrences of a bare basename**, and then this record's own text supplied **2**
occurrences of the **full path** — which is why `--partitions` moved from *named by basename* to
*named by path* while the collection did not change. The `link` verdict is unmoved at both
commits: **no link in the map or in any shard resolves to that member.**

### What was re-derived and HELD

`--authority`'s four fields, none a size (structural, read from the source); the probe's naming
figures **93/93 · 77/77 · 92/93** with one `name`-only member; **170 of 263** members carried by
the basename fallback; `SESSION_BOOTSTRAP.md`'s declared `max_line_bytes` ceiling of **768** and
the **787 B** breach; and both red controls, re-run **by direct execution at `HEAD~1`** rather
than inferred — `control_operation_declarations.sh` **21 passed / 3 failed**,
`km_consumer_census.py` **16 rows / 1 failed**.
