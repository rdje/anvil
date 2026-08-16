---
id: a-proved-duplicate-is-removed-with-a-rule-not-a-smaller-table
title: A proved-duplicate id-keyed catalog is removed with a RULE, not with a smaller table — and a rule replaces a table only once precedence and a totality-plus-injectivity gate are part of it
answers:
  - "should the Facts (by id) catalog be deleted from the knowledge map"
  - "what does rule 5's removed with a link actually owe"
  - "how does a reader resolve a fact id to a file without an id-keyed index"
  - "why is the knowledge map's id catalog not replaced by a smaller id to path table"
  - "when may a generated index be replaced by a resolution rule instead of a bounded shard set"
  - "why is exact match precedence part of the id to path rule"
  - "is a total filename convention enough to resolve an id"
  - "what checks that a fact id resolves to exactly one file"
  - "do the dangling double-bracket cross-links block removing the catalog"
  - "why does 0059's outlive argument not apply to the fact-id catalog"
date: 2026-08-17
status: accepted
tags: [live-document-containment, knowledge-map, generated-projection, read-path, portable-standard, measurement, honest-limits]
evidence: "scripts/km_catalog_duplication_probe.py (the tracked producer, 25 rung-R1 --self-test rows; `-2.5c1` added the resolution-rule block and rows S9/S9b/S9c/S9d/S9e); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md `-2.5c` (the two-leg duplicate proof this record rests on), `-2.5c1` (the owning leaf), `-2.5c2` (the executor) and `-2.36` (the registered cross-link residue); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (rule 5, and the `generated_projection` row's *bounded root view and shards* / *no unique facts* pair); docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md (the trie a relocation would have to inherit, and the §5/§7 rewrite requirement); docs/decisions/0077-a-bounded-index-inside-an-unbounded-file-is-not-bounded.md (the clause binds the artifact a reader OPENS); docs/decisions/0059-a-projection-that-must-outlive-its-source.md (the outlive test that licenses a materialized projection, and that fails here); docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md (the resolution obligation 0059 answers); docs/decisions/0033-shadow-enumeration-classification.md (repair by deletion); docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md and LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.19 (a bound may not be minted from today's member count); knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md §1/§3/§5/§7/§9 (the read path this ruling changes)"
reverify: "python3 scripts/km_catalog_duplication_probe.py   # READ THE STABLE CLAIMS, never the byte counts — every figure below drifts with each card added, and this record was itself one of them. Stable: LEG 1 reproduces EVERY entry byte-for-byte with 0 orphans; LEG 2's only survivors against a card's own file are the `source:` pointer; and LEG 3's rule block resolves every id to EXACTLY ONE file that is the fact's own — 0 to nothing, 0 to more than one, 0 to the wrong file — while the precedence-free glob is ambiguous wherever one id is a hyphen-suffix of another. Then: python3 scripts/km_catalog_duplication_probe.py --self-test   # expect 25/25 with S0 first, and read S9/S9b as a PAIR: S9 asserts the live rule total and injective, S9b pins the MECHANISM on constructed input because the live naive-glob figure is a statement about a defect and would expire the day the two nesting ids are renamed (the `-2.26` class). Prove S9 live rather than inert by rebinding `resolve` to the precedence-free form in-process: S9 must go PASS -> FAIL on the real tree. This record is FALSIFIED if the rule ever resolves a live id to zero or to more than one file without the ruling being amended, or if a reader is found that needs a mirrored front-matter field the catalog was the only in-file home of."
---

# 0078 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5c1`: a proved duplicate is removed with a RULE, not with a smaller table

## Context

[`-2.5c`](../tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md) proved the `Facts (by id)`
catalog a duplicate on two legs and then **split rather than delete**, because the containment
doctrine's rule 5 removes a proved duplicate *"with a link"* — and the catalog's only non-card
content **is** the link. What that link becomes is a policy choice, which is this leaf's.

**The measurement basis is stated, because this record is one of its own inputs.** It carries
ten `answers:` keys, so landing it makes it a fact and grows the very catalog it rules on —
`0077`'s treatment, reused rather than rediscovered. Every figure below was taken at
`d4c5335`, `2026-08-17`, **before** this file existed.

And it was **re-taken after it did**, because the ruling's central property is one an added card
could break: at the regenerated map the rule reads **170 of 170** — 93 exact, **76 → 77** suffix,
this record itself resolving behind `0078-` — with 0 to nothing, 0 to more than one and 0 to the
wrong file. That is not a second proof of the property; it is one observation that adding a fact
did not disturb it, which is precisely why §(c) makes it a per-commit assertion rather than a
finding.

### Re-confirmation, which the acceptance requires and which found the ruling's hinge

Every leaf of this tree that ran its acceptance's first measurement step falsified something.
This one is no exception, and the correction is not a number — it is *what the subject is*.

- The map is **324,345 B**; the catalog **320,121 B — 98.7 %** of it. The root view plus the
  generated header is **4,207 B over 46 entries**; `0077` published **3,708 B over 45**, the
  same quantity one card earlier.
- **Leg 1 holds:** **169 of 169** entries reproduce **byte for byte** from their own card's
  front matter by an independent second parse — **0** differ, **0** facts lack an entry,
  **0** entries lack a card.
- **Leg 2 holds:** **0 of 4,184** catalog words survive against the fact cards; **7** survive
  against a card's *own* file, and they are `source`, `docs`, `knowledge`, `decisions` and
  three record numbers — the **pointer, and nothing else**.

**What re-confirmation added: the catalog is not an id→path table.** It is a full front-matter
mirror, and the routing information is a small minority of it. Split by line kind:

| Part of the section | Bytes | Share |
| --- | ---: | ---: |
| `### <id>` headings + `- **source:**` lines — **the route** | 30,128 | **9.4 %** |
| the mirror: `evidence:` 97,610 · `answers:` 92,765 · title 30,580 · `reverify:` 60,859 · `date:` 7,841 | 290,010 | **90.6 %** |

So nine tenths of the section is duplication with no preservation obligation of any kind, and
the tenth that rule 5 protects is a stored copy of a filename convention. That is what turns
this from *"delete or keep"* into *"what replaces the route"*.

## Decision

### (a) The ruling is DELETE — and *with a link* is discharged by a stated RESOLUTION RULE

The link is **not** removed. Two surfaces survive the catalog and between them carry every
link it held:

1. **The shard rows, unchanged.** Each is `"question" -> [id](path) · date`. Reachability is
   total **by construction rather than by count**: a fact *is* a file with a non-empty
   `answers:` list, so every fact publishes at least one question and therefore at least one
   row. (**1,646** question keys over **169** facts today, but the guarantee does not rest on
   that number.)
2. **A resolution rule for the id-keyed direction** — the one thing the catalog alone
   provided, and the subject of (b).

This is `-2.4c`'s shape, reused rather than minted: a door that declares an enumeration
inapplicable **must name the rule that bounds it instead**. Here an enumeration is withdrawn
and a rule takes its place; the obligation is the same one, and it is discharged the same way.

### (b) The rule — and PRECEDENCE is part of it, not a detail

> **A fact's file is the tracked `.md` under the scan directories whose basename is
> `<id>.md`; if there is none, the one whose basename ends `-<id>.md`.**

Measured over the live set: **169 of 169 resolve to exactly one file, and that file is the
fact's own** — **93** by the exact branch, **76** by the suffix branch, **0** to nothing,
**0** to more than one, **0** to the wrong file.

Precedence is load-bearing, and the case is **live rather than hypothetical**: without it the
rule is ambiguous on **1 of 169**. `mux-if-emit` is a hyphen-suffix of `case-mux-if-emit` and
of `casez-mux-if-emit` — all three live cards — so the precedence-free glob returns **three**
files, and it is the exact branch that separates them.

**The pre-existing leg could not see this, and the reason generalizes.** It asked whether each
id *matches some* filename (`93 + 76 + 0 = 169`, total), and a lookup returning three files
answers that question **yes**. **Totality is not sufficiency.** A stored table gave uniqueness
for free — one row, one path — so nothing had ever had to ask for it, and the figure that
looked like a green light was measuring the weaker property.

**And the branch is a SUFFIX match, not a prefix strip** — a second correction, to a claim
this repository has been carrying in two places. `-2.5c`'s measurement and `TOOLBOX.md` both
record the 76 as sitting *"behind a `NNNN-` prefix"*, which would license the cheaper
implementation *"drop four digits and a hyphen"*. It is **false for one of them**:
`bootstrap-read-is-scoped-to-the-work` lives in `0049-the-bootstrap-read-is-scoped-to-the-work.md`,
behind `0049-the-`. One counter-example is enough — the prefix is **not a fixed shape**, so the
rule must anchor at the **end** of the basename and nowhere else.

### (c) A rule replaces a *checked* table only once the rule is *checked*

The removal must land with this assertion or it swaps a checked fact for a convention:

> for every fact, the rule resolves to **exactly one** file under the scan directories, and
> that file is **the fact's own**.

The second clause is not redundant. The rule resolves *into* a directory, and the scan
directories hold **3** `.md` that are not facts — `docs/decisions/INDEX.md`,
`docs/decisions/0053-changes-md-retirement.md`, `docs/knowledge/README.md`. A rule can land on
one of those where a table could not, so the assertion is written in a form that **cannot be
satisfied by resolving to the wrong file**.

Where that assertion lives is `-2.5c2`'s to decide — a leg of `check_knowledge_map.sh`, which
already asserts id uniqueness, is the obvious host. What is ruled here is that **the removal
does not land without it.**

### (d) (b) RELOCATE as a bounded id-keyed index — REJECTED, on `0059`'s test, not on taste

169 rows of id→path is small *today*, and that is exactly the reasoning `.19` and
[`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) forbid: a bound may
not be minted from today's member count. [`0076`](0076-a-bounded-shard-set-must-be-allowed-to-grow.md)
then settles the rest — a *fixed* partition cannot bound a growing index — so this answer
**inherits the trie or it inherits nothing**: a second key domain in the generator, a second
shard set with its own unstable paths, and a second set the derive-and-diff gate must cover in
both directions.

It buys nothing measurable. The index would materialize a function of the filename that one
glob computes from the id alone — [`0033`](0033-shadow-enumeration-classification.md)'s shadow
exactly: derivable, growth-coupled, silent.

**The one precedent that licenses materializing a derivable index does not reach here.**
[`0059`](0059-a-projection-that-must-outlive-its-source.md) keeps `TASK_TREE_INDEX.md`
generated rather than deleted because that copy must **outlive** the set it mirrors — a commit
subject's work-unit id goes on resolving in a closed tree forever, so deleting it would make
the collection unsealable. **A fact card has no afterlife of that kind**: it is the canonical
source, and when it is removed its id stops resolving in the same commit that removes it. The
discriminator is the outlive property, not the row count — which is why (b) is rejected here
and `0059`'s subject was not.

### (e) (c) KEEP — REJECTED, and the class requirement it fails is not the one the acceptance named

The acceptance asked (c) to record why *"no unique facts in generated output"* does not bite.
**It does not bite**: leg 1 proves 169 of 169 reproduce byte for byte, so that clause is
**satisfied**, and answering (c) on it would have been answering the wrong question.

What the catalog fails is the **other half of the same cell** — *"bounded root view **and
shards**"*. It is a third region, in neither the root view nor a shard, growing one section
per fact with no bound, inside the file the read path enters.
[`0077`](0077-a-bounded-index-inside-an-unbounded-file-is-not-bounded.md) already ruled that
the clause binds **the artifact a reader opens**, so the region's location inside a bounded
file buys it nothing.

The honest argument for keeping is `-2.27`'s **materialized view** — the frontier cell was
kept because one read at selection time beats twenty — and it **inverts** here: the derivation
this view materializes is one glob on a filename, **cheaper than opening the file that stores
it**. A view that costs more than its own derivation is not a view. And keeping it *bounded*
is answer (b), rejected above.

### (f) The read-path consequence, decided here and executed at `-2.5c2`

`KNOWLEDGE_MAP_ARCHITECTURE.md` is a **portable standard other repositories replay**, so these
are stated **without project nouns** — `0076`'s requirement for §5/§7, reused:

- **§5** — the emitted set becomes *a bounded root index and a trie of bounded question
  shards*. The third item goes, and the sentence gains a pointer to §5.2.
- **§5.2 (new)** — the rule, its precedence, and the gate. The reason precedence exists is
  written as a **property** (one id may be a hyphen-suffix of another, so the suffix branch
  alone is ambiguous) rather than as this repository's instance of it.
- **§7** — the read path gains its id-keyed entry: a reader holding an **id** rather than a
  question applies §5.2 and **does not open the map at all**. §1 and §9 already say the map is
  a convenience cache and that facts must stay greppable without it; this states what that
  means in the direction the catalog used to serve.
- **§9** — one anti-pattern: *❌ Emitting an id-keyed catalog beside the question index — it
  is a stored copy of a resolution rule, and it grows without bound inside the file the read
  path enters.*

The wording above is the ruling. `-2.5c2` executes it; it does not re-decide it.

### (g) The `[[id]]` cross-link population, classified — and what the catalog never did

**426** occurrences over **93** distinct targets; **86** resolve to a fact; **7** do not, and
the acceptance required these classified rather than counted:

| Target | Where it occurs | Class |
| --- | --- | --- |
| `bin` | `CODEBASE_ANALYSIS.md`, `DEVELOPMENT_NOTES.md`, `docs/tasks/AGENT-INTROSPECTION-MCP.md` | **not a link** — TOML `[[bin]]`, a homograph no lexical scan can separate from a wiki-link |
| `id` | this tree's own `-2.5c1` acceptance | **not a link** — prose about the syntax; the self-inflicted class `-2.5c` predicted |
| `links` | `knowledge-map/FAQ.md` | **not a link** — prose about the syntax |
| `other-fact-id` | `knowledge-map/templates/FACT_TEMPLATE.md` | **not a link** — template placeholder |
| `other-id` | `knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md` §3 | **not a link** — the standard's own placeholder |
| `negative-control-carrier` | `docs/knowledge/flat-lane-motif-metrics.md:86` | **a real dangling link** — the intended target is `negative-control-carrier-is-the-mutation` ([`0047`](0047-negative-control-carrier-is-the-mutation.md)); the id is **truncated** |
| `work-unit-id-domain-gap` | `docs/knowledge/a-registration-commit-cannot-name-a-resolvable-id.md:47` | **a cross-domain reference** — `WORK-UNIT-ID-DOMAIN-GAP` is a **task tree**, not a fact; §3's `[[other-id]]` names a fact |

**5 of 7 are not links at all; 2 are — and both survived under a full catalog.** That is the
finding that bears on the ruling. The catalog is generated *from* front matter and enumerates
the ids that **exist**; it has never read an `[[id]]` **occurrence**, so it could not tell
anyone that one resolves to nothing. **Removing it therefore loses no cross-link checking,
because there was none to lose** — the appearance of an id-keyed route was doing work the route
never did.

Registered as **`-2.36`**, appended not inserted: repair the truncated id, rule what a
cross-domain `[[TREE-ID]]` reference is, and decide whether `[[id]]` resolution is gated at
all. Deliberately **not** folded into `-2.5c2`, whose subject is the removal — the two are
independent, and one is not a precondition of the other.

### (h) What this record does not claim

- **Nothing is removed.** The generator, the map, the shards, the registry, the check and
  every ceiling are untouched. `-2.5c2` executes.
- **`-2.4b` is not unblocked.** Its blocker is a **condition** on the resulting artifact,
  testable only once the removal lands. The prediction is that the map becomes **4,207 B** —
  the file minus the section, measured — and `-2.5c2` must **re-measure** it with
  `scripts/mandatory_index_bound_probe.py` rather than inherit that number.
- **The rule is total and injective over the live fact set, not over every possible id.** That
  is precisely why (c) requires the gate: it is a property of a set that changes with every
  card, so it must be re-asserted on every commit rather than proved once here.

## Consequences

- **`-2.5c2` is unblocked**: its unblock condition was *"`-2.5c1`'s decision record has landed
  and names the route"*, and (b) names it. It inherits (c)'s gate, (f)'s four edits and (h)'s
  re-measurement, and it still owes the four machine readers of the section that `-2.5c`
  measured and reported.
- **A transferable rule for this class:** *a proved-duplicate index is replaced by a rule
  when the rule is cheaper than the copy AND the copy has no afterlife; it is replaced by a
  bounded generated set only when the copy must outlive its members.* The two questions are
  independent and both must be asked — `0059` answered the second `yes` for a different
  surface and is routinely misread as a general licence to materialize.
- **And a sharper one, which cost this leaf its own re-measurement:** *when a stored table is
  withdrawn, ask what the table was giving away for free.* Uniqueness was never asserted here
  because nothing had ever needed to assert it; the metric that read `169 of 169` was
  measuring existence and was **silent** about the property the replacement actually turns on.
- **Honest limit.** The gate in (c) can only assert the rule over the facts that exist at the
  commit it runs on. A repository that renames `mux-if-emit.md` away — leaving its two
  nesting siblings behind — reintroduces the ambiguity, and the gate is what catches it, on
  that commit. This ruling does not make the filename convention safe; it makes its failure
  **loud**.

## Amendment, `2026-08-17` (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5c2`, executing this ruling)

Additive; no clause above is rewritten (`0038`, `0031`).

**The prediction in §(h) was measured and is right to the byte, against the tree it was
predicted on.** `KNOWLEDGE_MAP.md` went **328,295 → 4,206 B (−98.7 %)** — §(h) said 4,207 B
from a 169-fact tree and the executed tree carries 170, one card larger, this record itself.
`-2.4b`'s condition is therefore **discharged on the bound axis**, re-measured rather than
inherited: `scripts/mandatory_index_bound_probe.py` reads the index **`ok`** where it read
**REFUSED**, and `check_knowledge_map.sh` now bounds the FILE rather than a section of it —
the honest limit that check carried in a comment is deleted, not restated.

**§(c)'s gate landed as check 5** of `check_knowledge_map.sh`, asserting total + injective +
own-file every run, with five new rows in `scripts/control_knowledge_map_shards.sh`. Row `M`
is the one to read: the same nesting as the firing row `L`, plus the exact file, must stay
**silent** — the live `mux-if-emit` shape, so a check consulting both branches at once would
fire on a compliant repository.

**Executing this ruling found FOUR things the ruling did not predict, and they are recorded
because each is a defect the removal exposed rather than caused.**

1. **The control's own fixture violated the convention it replays.** `build_fixture` wrote
   `facts/f1.md` carrying `id: fact-1`, so check 5 fired on the *unmutated* fixture the
   moment it existed. The fixture was wrong and the check was right. A fixture that cannot
   satisfy the standard it replays is not a neutral background.
2. **A percentage was being computed against the wrong surface, and the catalog's bulk was
   hiding it.** `km_projection_profile.py` divided question-text and repeat-copy bytes by the
   MAP FILE while `-2.5b2` had already moved the rows into the shards. At 328 KB that read a
   plausible 26 %; at 4 KB the same arithmetic printed **2051.5 %**. A ratio is only a ratio
   when both sides measure the same surface — the denominator is now map + shard set.
3. **Two more machine readers of the map existed than the census could see, and the reason
   generalizes.** `km_consumer_census.py` classifies a reader by the **section name** it
   mentions; `live_doc_inventory.py --partitions` and `mandatory_index_bound_probe.py` both
   parse the map for member names **without naming a section**, so they were invisible to it
   and reported `names 0 of 94` and `0/0/94` respectively when the catalog left. **A census
   keyed on section names cannot see a reader that never says one.** Both are repaired
   through one imported page walk, never a fork.
4. **The front door had become a SET and its completeness reader had not followed** — the
   same lesson `check_knowledge_map.sh` learned for its sync gate at `-2.5b2`, arriving one
   leaf later on a different leg. The walk is transitive (one hop reached **92 of 94**; the
   stragglers sat four levels down) and **never steps into a member**, so a member named only
   by another member still cannot count. `docs/knowledge/` now reads **93 link / 1 name / 0
   absent of 94**, reproducing `0077` §(d)'s finding exactly.

**And two of this ruling's own instruments' legs retired with the section they licensed the
removal of.** `km_catalog_duplication_probe.py`'s REPRODUCTION and RESIDUE legs have no
subject; their last readings are in §Context above and in the module docstring, and the code
is in git history. Its ROUTE leg — the one this record rests on — survives, so
every citation in the `reverify` above still runs. Keeping the dead legs as a `0` was the
alternative and it is the worse one: an extractor with nothing to extract reports exactly
what a clean surface reports.
