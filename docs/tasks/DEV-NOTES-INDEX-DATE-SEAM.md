# DEV-NOTES-INDEX-DATE-SEAM: a bucket declared closed and shrinking took 68 entries in one month

## Metadata

- Tree ID: `DEV-NOTES-INDEX-DATE-SEAM`
- Status: `done`
- Roadmap lane: `Live-doc hygiene / retrieval-layer quality`
- Created: `2026-08-31`
- Last updated: `2026-08-31`
- Owner: repo-local workflow (opened on a defect found while appending a `DEVELOPMENT_NOTES.md` entry for `CLAIM-SHAPE-SHADOW-RUN.2b`)

## Goal

[`DEVELOPMENT_NOTES_INDEX.md`](../../DEVELOPMENT_NOTES_INDEX.md) is the **complete,
mandatory front door** of a 438-section ledger, and `LIVE_DOCUMENT_SIZE_CONTAINMENT.md`
accepts it as one of three proofs that the ledger is navigable at all. Its trie keys on the
heading's **own ISO date** — `YYYY` / `MM` / `DD` — with a single `undated` key for
everything else, and it tells its reader that key holds *"the early-era topical sections that
predate that convention"* and is *"a closed, shrinking bucket."*

**It is neither.** The splitter reads a date only at the **start** of a heading. The ledger
writes dates in **two** positions, and the trailing-date shape is not historical: **68 of the
78** trailing-dated headings are from `2026-08`, the newest dated `2026-08-31`. So the
current era's entries are routed to the key that says they predate the current era, and a
reader descending the front door **by date** — the descent the file instructs — cannot reach
them.

This tree owns the class: size it, decide where the defect actually is, and repair the
published sentences that assert otherwise.

## The measurement, `2026-08-31`, on the landed tree

Re-derivable in one command each, against the generated shard and the ledger:

| population | count | producer |
| --- | ---: | --- |
| `## ` headings in `DEVELOPMENT_NOTES.md` | 438 | `grep -c '^## ' DEVELOPMENT_NOTES.md` |
| …carrying a **leading** ISO date (routed by date) | 349 | `grep -cE '^## [0-9]{4}-[0-9]{2}-[0-9]{2}' DEVELOPMENT_NOTES.md` |
| …carrying a **trailing** ISO date (routed to `undated`) | 78 | `grep -cE '\([0-9]{4}-[0-9]{2}-[0-9]{2}\)[[:space:]]*$' DEVELOPMENT_NOTES_INDEX-shards/undated.md` |
| …carrying no date at all | 11 | the remainder, and the only members the `undated` key describes |
| trailing-dated headings from `2026-08` alone | 68 | `grep -cE '\(2026-08-[0-9]{2}\)[[:space:]]*$' DEVELOPMENT_NOTES_INDEX-shards/undated.md` |

**`10` of the 78 are from `2026-04` and the other `68` are from `2026-08`.** The shape did
not fade out; it came back, and it is what most recent entries use.

## THREE PUBLISHED SENTENCES ARE FALSE, AND THE THIRD IS THE ROOT

1. **`DEVELOPMENT_NOTES_INDEX.md`** (generated, so the text lives in
   `scripts/gen_dev_notes_index.py`): *"the single key `undated` for the early-era topical
   sections that predate that convention"* and *"`undated` is a closed, shrinking bucket."*
   Measured: **78 of 89** members of that bucket are dated, **68** of them this month.
2. **`docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md`** (`-3.4b`, landed layer-B):
   *"it is closed and shrinking, **because `COMMIT.md` step 4's entries carry dates**."*
3. **The reason in (2) names a requirement that does not exist.** `COMMIT.md` step 4 reads,
   in full: *"Did the slice introduce any of: new design decision, rejected alternative,
   non-obvious gotcha, new invariant, or a new calibration knob? If yes, **append an
   entry**."* It mandates **no date**, in **no position**. The index's own header repeats
   the citation — *"the dated entries `COMMIT.md` step 4 mandates"* — and it is not there to
   be read.

**[CORRECTED `2026-08-31` at `.1`, additively — it is FOUR SITES, not three.** `docs/live-doc-registry.json` carries the same sentence **twice more**, in the `derivation` of the `DEVELOPMENT_NOTES_INDEX-shards/` record and again, byte-identically, in the `DEVELOPMENT_NOTES_INDEX.md` record — a duplicated paragraph inside one file, which is a [`0033`](../decisions/0033-shadow-enumeration-classification.md) shadow in its own right. `.2` repairs four sites, and the count was wrong in the direction that under-states the work.]**

**That third one is the class `UNGATED-PRACTICE-AUDIT.9` is named after** — *the explanation
was a constraint that did not exist* — and it is why the seam was declared closed rather than
watched. A prediction resting on a rule nobody wrote is not a prediction.

## Non-Goals

- **Not a rewrite of 78 landed headings.** Retro-editing layer-B and an append-only ledger
  is what [`0031`](../decisions/0031-ssd-volume-exclusivity.md) and
  [`0038`](../decisions/0038-changes-md-position-repair-by-pointer.md) forbid. Whether the
  repair is at the **splitter**, at the **convention**, or at the **claim** is `.1`'s
  ruling, and a mass heading rewrite is presumptively refused.
- **Not a doctrine.** Whether anything should watch a routing seam is part of `.1`'s ruling,
  not an assumption this tree starts from.
- **Not a claim that the index is incomplete.** It is not: `ENUMERATION-PARITY` holds every
  heading against the union of the shards in both directions, and it passes. Every section
  **is** named. What fails is the **route** — the file says descend by date, and for 78
  members that descent does not arrive.

## Acceptance Criteria

- The population is stated with its producer, split by date position, and the `undated`
  bucket's real composition (dated / genuinely undated) is a number rather than a
  description.
- **The read-path cost is measured, not asserted**: how many sections a reader descending by
  date cannot reach, and whether the alphabetical fallback inside `undated` makes them
  reachable by any other stated route.
- The treatment is ruled with the refusals recorded — at least: teach the splitter to read a
  date in **either** position; declare one heading convention and gate new entries on it;
  correct the three sentences and leave the routing as it is; retire the date key for a
  different partition. The ruling states what each costs, and a **mass retro-edit of landed
  headings is refused unless it is argued for explicitly**.
- The three false sentences are repaired under [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md):
  the **generated** text is regenerated from a corrected generator, the **landed layer-B**
  claim takes an additive correction and is not rewritten, and the false `COMMIT.md`
  citation is removed rather than made true by editing `COMMIT.md` to match it.

## Task Tree

- ID: `DEV-NOTES-INDEX-DATE-SEAM`
  Status: `done`
  Goal: `The front door of a 438-section mandatory index routes every section to a key a reader can actually reach, and no sentence in it asserts otherwise.`
  Children: `DEV-NOTES-INDEX-DATE-SEAM.0`, `DEV-NOTES-INDEX-DATE-SEAM.1`, `DEV-NOTES-INDEX-DATE-SEAM.2`

- ID: `DEV-NOTES-INDEX-DATE-SEAM.0`
  Status: `done`
  Goal: `Register the class: a bucket declared closed and shrinking took 68 entries in one month, and the reason given for the declaration names a rule COMMIT.md does not contain.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, docs/TASK_TREE.md carries its row, and the measurement is recorded with a re-runnable producer per number and with what it does and does not establish.`
  Verification: `DONE 2026-08-31. Found by USING the ledger rather than by auditing it: an entry appended for CLAIM-SHAPE-SHADOW-RUN.2b landed in the undated bucket, under a heading carrying a 2026-08-31 date, because the splitter reads the date only at the START of a heading. MEASURED AT THE MOMENT OF WRITING, one command per number: 438 headings, 349 leading-dated, 78 trailing-dated, 11 with no date; the undated shard holds 89 members of which 78 are dated and 68 are from 2026-08 alone, the newest 2026-08-31. THE SHAPE DID NOT FADE OUT, IT CAME BACK -- 10 of the 78 are from 2026-04 and the rest are this month. WHAT IS ESTABLISHED: the bucket is neither closed nor shrinking, and three published sentences say it is. WHAT IS NOT: where the defect belongs. The splitter reading one position, the ledger writing two, and the front door describing one are three different repairs with different costs, and .1 rules between them rather than this leaf assuming. THE ROOT IS THE THIRD SENTENCE: -3.4b argued the seam was closed BECAUSE COMMIT.md step 4 entries carry dates, and step 4 mandates no date in any position -- re-read verbatim in this leaf. That is UNGATED-PRACTICE-AUDIT.9 exactly: the explanation was a constraint that did not exist. THE INDEX IS NOT INCOMPLETE and this leaf does not claim it is: ENUMERATION-PARITY holds all 438 headings against the shard union in both directions and passes. What fails is the ROUTE the file instructs. NO src/ CHANGE.`
  Commit: `this DEV-NOTES-INDEX-DATE-SEAM.0 commit`

- ID: `DEV-NOTES-INDEX-DATE-SEAM.1`
  Status: `done`
  Goal: `Measure the read-path cost, then rule the treatment with the refusals recorded.`
  Acceptance: `MEASURE FIRST, AND THE MEASUREMENT IS OF THE ROUTE, NOT OF THE FILE. State how many of the 438 sections a reader descending the front door BY DATE cannot reach, and whether any other STATED route reaches them -- the undated shard's own ordering is a route only if the file says so, and a route a reader has to infer is not one. THEN RULE, AT LEAST FOUR OPTIONS AND THE LEAF OWES THE ENUMERATION: (i) teach the splitter to read a date in EITHER position, which reroutes 78 members and changes no landed byte of the ledger; (ii) declare ONE heading convention and gate new entries on it, which fixes the future and leaves the 78; (iii) correct the three sentences and leave the routing, which is honest and gives up the chronological read for 17.8 percent of the ledger; (iv) retire the date key for a partition the headings actually share. EACH OPTION STATES WHAT IT COSTS AND WHAT IT LEAVES BEHIND. A MASS RETRO-EDIT OF THE 78 LANDED HEADINGS IS PRESUMPTIVELY REFUSED (0031, 0038) and may only be adopted with an explicit argument, because an append-only ledger's history is not the place a routing bug gets fixed. WHETHER ANYTHING WATCHES THE SEAM IS PART OF THE RULING, and if the answer is nothing, the accepted risk is stated beside the decision -- a bucket that grew by 68 in one month while three sentences called it shrinking is the evidence for how long an unwatched seam stays unnoticed.`
  Verification: `DONE 2026-08-31. THE ROUTE IS MEASURED AND THE COST ARGUMENT INVERTED. READ-PATH COST, against the descent the front door instructs (YYYY / MM / DD, or the key undated): 349 of 438 sections (79.7 percent) are reachable by date; 89 (20.3 percent) are not; of those, 78 (17.8 percent) CARRY a date the reader could have descended by and 11 (2.5 percent) genuinely have none -- which is exactly what the key describes and exactly what it should hold. THE OTHER STATED ROUTE REACHES ALL 89 AND MISDIRECTS: the undated key exists and its shard is ordered by the heading's own tokens, so the 78 are reachable BY TITLE; the front door tells the reader that key holds sections that PREDATE the dating convention, so a reader looking for a 2026-08 entry has no reason to descend it. The route exists; the description is what fails. OPTION (i) MODELLED AGAINST THE REAL PLANNER, not estimated -- scripts/shard_planner.py driven through gen_dev_notes_index.render with the key reading a date in EITHER position: undated 89 -> 11 (precisely the genuinely undated), shards 5 -> 26, depth 2 -> 3, worst shard 26,623 B (81.2 percent of the 32,768 B bound) -> 16,216 B (49.5 percent). NO LANDED LEDGER BYTE CHANGES. AND THE COST THAT LOOKED LIKE OPTION (i)'s IS THE CURRENT KEY'S, WHICH IS THE MEASUREMENT THAT DECIDED THE RULING. Depth 3 and a ~25-shard set look like what (i) buys with the fix; they are not. Synthetic leading-dated August sections appended until the node splits: at +60 the tree is still 5 shards at depth 2 (2026__08.md = 32,493 B); at +70 it is 25 shards at depth 3, day-split. So the current key reaches the same shape in roughly 65 more August entries -- and August took 68. AT THE OBSERVED RATE THAT IS ABOUT ONE MONTH. Option (i) does not add depth, it arrives there now and for the right reason, and it takes the worst shard from 81.2 percent of its bound to 49.5. NO DECLARED TARGET IS BREACHED: re-derived from docs/live-doc-registry.json, neither DEVELOPMENT_NOTES_INDEX.md nor DEVELOPMENT_NOTES_INDEX-shards/ declares index_depth, entry_hops, a depth target or a member count, so the depth change costs no declaration -- checked rather than assumed, because raising a target to make a breach disappear is what LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.17 forbids and it was worth knowing there was nothing to raise. RULED: (i) AND (iii) TOGETHER; (ii) SURFACED, NOT ADOPTED; (iv) AND THE RETRO-EDIT REFUSED. (iii) is not optional under any option -- four sites assert something false and correcting them is the floor. (ii) declare ONE heading convention and gate new entries: REFUSED HERE, and the reason is authority rather than cost. It changes what every future author must write, COMMIT.md step 4 mandates no date today, and a tree does not get to mint a workflow rule for the owner; it is surfaced. It also buys less after (i) than before: both shapes then route correctly, so what remains is uniformity, which is taste with an author cost. (iv) retire the date key for another partition: REFUSED ON A MEASUREMENT -- 427 of 438 headings carry a date, so the date IS the shared boundary 0090 already ruled, and replacing a working partition to fix a reader of it is the wrong end. A MASS RETRO-EDIT OF THE 78 LANDED HEADINGS: REFUSED, and now for a better reason than the doctrinal one .0 stated in advance -- (i) reaches identical routing while touching zero landed bytes, so the retro-edit buys nothing at all (0031, 0038). WHAT WATCHES THE SEAM, because .1's acceptance requires an answer: a FLOOR IN THE GENERATOR, not a doctrine. After (i), a heading carrying an ISO date in ANY position that still routes to `undated` is a contradiction the generator can assert in one line -- deterministic, network-free, and already the shape MEMBER_FLOOR uses. ACCEPTED LIMIT, STATED BESIDE IT: it fires only when the generator runs, which .githooks/pre-commit does with derive-and-stage on every commit, so it is E3-gated and not E4-gated. That is weaker than a registered doctrine and stronger than the nothing that watched it while the bucket took 68 entries. ONE THING THE MEASUREMENT SETTLED THAT NOBODY ASKED: EVERY NUMBER IN THOSE REGISTRY PARAGRAPHS NAMED ITS BASIS AND IS STILL TRUE AS HISTORY -- `MEASURED AT THE RESULTING TREE of -3.4c2 ... 301 sections ... 5 shards, largest 16,216 B (49.5 percent), depth 2` -- while the ONE sentence in the same paragraph that named no basis is the one that went false. CLAIM_VERIFICATION.md section 4's command-at-basis rider and 0067, paying off in the same paragraph that breached them. NO REPAIR EXECUTED HERE, deliberately: .2 owns it. CHECKS RUN: the route measurement and both plan models through scripts/shard_planner.py in-process at .cache/scratch/; the synthetic-growth sweep at +0/10/20/30/40/50/60/70/80/100; the registry re-read for declared navigation targets; scripts/frontier_integrity.py; scripts/index_frontier_agreement.py; scripts/check_doctrines.sh. NO src/ CHANGE, and no generated index regenerated -- the models ran in memory.`
  Commit: `this DEV-NOTES-INDEX-DATE-SEAM.1 commit`

- ID: `DEV-NOTES-INDEX-DATE-SEAM.2`
  Status: `done`
  Goal: `Execute .1's ruling and repair the three false sentences under 0056.`
  Acceptance: `THREE REPAIRS, THREE DIFFERENT RULES, AND CONFLATING THEM IS THE FAILURE. (a) DEVELOPMENT_NOTES_INDEX.md is GENERATED, so its text is repaired in scripts/gen_dev_notes_index.py and the artifact regenerated -- editing the artifact is editing a derived surface and will be overwritten. (b) LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md carries the claim as a LANDED layer-B Verification field: it takes an ADDITIVE correction and is not rewritten (0056), because the landed verdict is what that record is for. (c) THE FALSE COMMIT.md CITATION IS REMOVED, NOT MADE TRUE. Editing COMMIT.md to mandate the date the index claims it mandates would be fitting the rule to the sentence that misread it, which is the shape 0036 (c) and 0040 (c) refuse in a different unit; if a date convention SHOULD be mandated, that is a separate owner-facing decision with its own record, not a repair. VERIFY AT THE RESULT: the regenerated index carries no falsified sentence; ENUMERATION-PARITY still holds in both directions; the shard set is re-derived and its member counts reported before and after; and if the splitter changed, a negative control proves the new key routes a trailing-dated heading by date AND still routes a genuinely undated one to undated.`
  Verification: `DONE 2026-08-31. THE KEY READS BOTH EDGES AND THE SEAM IS A FLOOR. scripts/gen_dev_notes_index.py: LEADING_DATED and TRAILING_DATED behind one date_of(), and a SEAM_DATED floor that refuses any heading looking dated at an EDGE that the key cannot read. RESULT: undated 89 -> 10 -- exactly the ten headings that carry no date at all -- shards 5 -> 26, depth 2 -> 3, worst shard 26,623 B (81.2 percent of bound) -> 16,216 B (49.5 percent), 440 sections, NO LANDED LEDGER BYTE TOUCHED. THE FLOOR DOES NOT MANDATE A DATE, which .1 refused as the owner's call: it fires only on the CONTRADICTION between two independent readings of one string. An undated heading is legal and renders. ONE HEADING STOPPED THE FLOOR SHIPPING WITH A LIVE FALSE POSITIVE. Drafted against a trailing `(YYYY-MM-DD)`, it fired on Construction-time CSE via Module::intern_gate (2026-04-15 -> 2026-04-16) -- a date RANGE. A heading dated by a range is dated, so the trailing pattern now matches a parenthesis that STARTS with a date. RUN A NEW FLOOR OVER THE WHOLE LIVE POPULATION BEFORE LANDING IT: one member was all it took. FIVE SITES REPAIRED, NOT FOUR, AND THE FIFTH IS THE LESSON. .0 said three, .1 corrected to four by census, and .2 found a fifth by opening a record for an unrelated reason: docs/toolbox/gen-dev-notes-index.md says the same thing in DIFFERENT WORDS (`undated` for the pre-convention sections -- so the levels read chronologically) and no string in the census could reach it. A PHRASE-KEYED CENSUS CANNOT SEE A PARAPHRASE. The same run was wrong in the other direction too: 6 raw hits for a real population of 5, because two were TRUE sentences about a real COMMIT.md requirement (a new entry on five named triggers). Resolve hits by reading; report the resolved count. EACH SITE UNDER ITS OWN RULE, as the acceptance requires: the generated prose repaired in the GENERATOR and regenerated; the LANDED layer-B claim in LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md corrected ADDITIVELY and not rewritten (0056); the two byte-identical registry derivation copies repaired in place, since they describe the OPERATION in the present tense; the two docs/toolbox/ records repaired as live catalogue (0039 (a)). THE FALSE COMMIT.md CITATION IS DELETED, NOT MADE TRUE -- editing COMMIT.md to mandate the date the index claimed it mandated would be fitting the rule to the sentence that misread it. THE CONTROL IS 30 ROWS, 0 FAILED, EIGHT OF THEM NEW, AND WHAT THEY ASSERT IS THE KEY'S EQUIVALENCE RATHER THAN A SHARD FILENAME. The first draft pinned 2026__05.md and FAILED: the planner is path-compressed, so a month holding one member emits as 05.md, and the rows were asserting the planner's arithmetic instead of the key's. Rewritten to assert that a trailing-dated heading and its leading-dated twin land in the SAME shard and it is not undated -- immune to any future change in how a node is named. K5 fires the seam floor on a THIRD convention ([2026-09-01] ...), K6 stays SILENT on a date quoted MID-heading (the cry-wolf the anchoring exists to avoid), K7 proves an undated heading is legal, and K8 proves the emitted MEMBER set is identical under the old leading-only key and the new one -- so the change is a RE-ROUTE and nothing else. THE SIBLING INDEX DOES NOT HAVE THIS CLASS, CHECKED RATHER THAN ASSUMED (this tree's second open question): scripts/gen_task_index.py keys each node id on its OWN hyphen and dot tokens terminating in the full id -- a total sequence derived from the member, with NO catch-all key. The seam needs a bucket whose description can go false. CHECKS RUN: python3 scripts/control_dev_notes_index.py 30/30 with the working tree proved byte-identical either side; python3 scripts/gen_dev_notes_index.py --check exit 0 over 440 sections and 26 shards; bash scripts/check_enumeration_parity.sh (pair 10 exact parity, both directions); python3 scripts/check_live_doc_containment.py -- which CAUGHT a 534 B line against the 512 B per-part toolbox ceiling before it could land; bash scripts/check_doctrines.sh 14/14; python3 scripts/frontier_integrity.py; python3 scripts/index_frontier_agreement.py. NO src/ CHANGE.`
  Commit: `this DEV-NOTES-INDEX-DATE-SEAM.2 commit`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `DEV-NOTES-INDEX-DATE-SEAM.1` | `done` | **Ruled `2026-08-31`: `(i)` + `(iii)`.** **349 of 438** sections are reachable by a date descent; **78** carry a date and are not. The either-position key takes `undated` **89 → 11** and the worst shard **81.2 % → 49.5 %** of its bound — and **depth 3 is the CURRENT key's trajectory**, reached in ~65 more August entries against 68 last month. |
| — | `DEV-NOTES-INDEX-DATE-SEAM.2` | `done` | **Landed `2026-08-31`; tree closed, no frontier.** The key reads both edges: `undated` **89 → 10**, worst shard **81.2 % → 49.5 %** of its bound, **no landed ledger byte touched**. **Five** sites repaired, not four — the fifth was a paraphrase no phrase-keyed census could reach. Control **30/30**. |
| — | `DEV-NOTES-INDEX-DATE-SEAM.0` | `done` | **Registered `2026-08-31`.** 438 headings · 349 leading-dated · **78 trailing-dated** · 11 undated; the `undated` bucket is **89**, of which **78 are dated and 68 are from `2026-08`**. |

## Decisions

- `2026-08-31` (`.0`): **The defect is the route, not the completeness, and saying so
  precisely is what keeps the repair honest.** `ENUMERATION-PARITY` holds all 438 headings
  against the shard union in both directions and passes — every section **is** named. What
  fails is the descent the front door instructs. A tree that opened on *"the index is
  incomplete"* would have chased a green gate.
- `2026-08-31` (`.0`): **The reason is the root, not the number.** A seam was declared
  *closed and shrinking* **because** `COMMIT.md` step 4's entries carry dates. Step 4
  mandates no date, in no position — re-read verbatim rather than recalled. An explanation
  resting on a rule nobody wrote cannot fail loudly, which is why 68 entries accumulated
  with three sentences asserting the opposite.
- `2026-08-31` (`.0`): **A mass retro-edit of the 78 landed headings is presumptively
  refused.** `DEVELOPMENT_NOTES.md` is append-only and its headings are what a landed entry
  was called. Rewriting history to make a splitter's key work is the operation
  [`0038`](../decisions/0038-changes-md-position-repair-by-pointer.md) forbids, and it is
  named here in advance so `.1` has to argue for it rather than reach for it.

- `2026-08-31` (`.1`): **The ruling is `(i)` + `(iii)`, and the measurement that decided it
  was of the CURRENT key, not of the fix.** Reading a date in either position looks like it
  buys routing at the price of depth 3 and 26 shards. It does not: appending synthetic
  leading-dated August sections splits `2026__08` at **+70** (25 shards, depth 3, day-level),
  so the present key reaches the same shape in about **65** more August entries — and August
  took **68**. The fix arrives at a cost the status quo pays anyway, roughly one month out,
  and takes the worst shard from **81.2 %** of its bound to **49.5 %** on the way.
- `2026-08-31` (`.1`): **`(ii)` — declare one heading convention and gate new entries — is
  refused here on AUTHORITY, not on cost, and is surfaced instead.** It changes what every
  future author must write; `COMMIT.md` step 4 mandates no date today; and a tree does not
  mint a workflow rule for the owner. It also buys less *after* `(i)` than before, because
  both heading shapes then route correctly — what is left is uniformity.
- `2026-08-31` (`.1`): **`(iv)` — retire the date key — is refused on a measurement.** **427
  of 438** headings carry a date, so the date *is* the shared boundary
  [`0090`](../decisions/0090-rule-5s-three-choices-are-applied-per-class-not-per-file.md) already
  ruled. Replacing a working partition to repair a reader of it is the wrong end.
- `2026-08-31` (`.1`): **The seam is watched by a FLOOR IN THE GENERATOR, not by a doctrine —
  and the limit is stated beside it.** After `(i)`, a heading carrying an ISO date in any
  position that still routes to `undated` is a contradiction the generator can assert in one
  line, deterministic and network-free, in the shape `MEMBER_FLOOR` already uses. It fires
  only when the generator runs — which `.githooks/pre-commit` does with derive-and-stage on
  every commit, so it is **E3-gated and not E4-gated**. Weaker than a registered doctrine;
  stronger than the nothing that watched while the bucket took 68 entries.
- `2026-08-31` (`.1`): **Every number in the registry's paragraphs named its basis and is
  still true; the one sentence that named none is the one that went false.** *"MEASURED AT
  THE RESULTING TREE of `-3.4c2` … 301 sections … 5 shards, largest 16,216 B (49.5 %), depth
  2"* is honest history and reads correctly today. *"the early-era topical sections that
  predate that convention"* named no basis and is false. `CLAIM_VERIFICATION.md` §4's
  *command @ basis* rider and [`0067`](../decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md)
  paying off **inside the same paragraph that breached them**.

## Open Questions

- **Is the `undated` key worth keeping at all?** Eleven headings carry no date, and the trie
  needs a total key sequence. Whether those eleven deserve a named bucket or fall through to
  the alphabetical tokens is `.1`'s, and it is the question the current key's *description*
  was silently answering.
- ~~**Does the same seam exist in the sibling index?**~~ **ANSWERED `2026-08-31` at `.2`, by
  reading the key rather than by assuming.** `scripts/gen_task_index.py` keys each node id on
  its **own** hyphen and dot tokens, terminating in the full id — a total sequence derived
  from the member itself, with **no catch-all key at all**. The seam needs a bucket whose
  description can go false, and that index has none.
- ~~**Is the `undated` key worth keeping at all?**~~ **ANSWERED `2026-08-31` at `.2`:
  yes, and it now holds what it says.** Ten headings carry no date and the trie needs a total
  key sequence; after the repair the bucket's membership *is* its description.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-31` | `DEV-NOTES-INDEX-DATE-SEAM.2` | **Repair, then try to break the repair.** `python3 scripts/control_dev_notes_index.py` (**30 rows, 0 failed**, working tree proved byte-identical either side); `python3 scripts/gen_dev_notes_index.py --check`; `bash scripts/check_enumeration_parity.sh`; `python3 scripts/check_live_doc_containment.py`; `bash scripts/check_doctrines.sh`; `scripts/frontier_integrity.py`; `scripts/index_frontier_agreement.py`. No `src/` change. | **`undated` 89 → 10, shards 5 → 26, depth 2 → 3, worst shard 26,623 B (81.2 %) → 16,216 B (49.5 %), 440 sections, no landed ledger byte touched.** **One live heading stopped the floor shipping with a false positive** — a trailing date *range*, `(2026-04-15 → 2026-04-16)`, so the trailing pattern matches a parenthesis that **starts** with a date. **Five sites, not four**: the fifth is a **paraphrase** in `docs/toolbox/gen-dev-notes-index.md` that no string in the census could reach, and the same census was wrong the other way too — **6 raw hits for a real population of 5**, two being true sentences sharing a phrase. **The control's first draft failed for a reason unrelated to its claim**: it pinned shard filenames, and the planner is path-compressed, so it now asserts the key's **equivalence** instead. **And the containment gate caught a 534 B line against the 512 B per-part toolbox ceiling** before it could land. |
| `2026-08-31` | `DEV-NOTES-INDEX-DATE-SEAM.1` | **Measure the route, then model each option against the REAL planner rather than estimating it.** The reachability split over the registry's own part selector; `gen_dev_notes_index.render` driven in-process through `scripts/shard_planner.py` under both keys; a synthetic-growth sweep at `+0/10/20/30/40/50/60/70/80/100` leading-dated August sections; the registry re-read for declared navigation targets; `scripts/frontier_integrity.py`; `scripts/index_frontier_agreement.py`; `scripts/check_doctrines.sh`. No `src/` change, and **no generated index regenerated** — the models ran in memory. | **349 of 438 (79.7 %) reachable by date · 78 (17.8 %) carry a date and are not · 11 (2.5 %) genuinely undated.** The either-position key takes `undated` **89 → 11**, shards **5 → 26**, depth **2 → 3**, worst shard **26,623 B (81.2 % of bound) → 16,216 B (49.5 %)**, and changes **no landed ledger byte**. **THE MEASUREMENT THAT DECIDED THE RULING IS OF THE CURRENT KEY.** Its apparent price — depth 3, ~25 shards — is reached by the *present* key at **+70** synthetic August sections (still 5 shards at +60, `2026__08.md` = 32,493 B), so about **65** more August entries against the **68** August actually took. The fix arrives at a cost the status quo pays anyway, ~one month out. **No declared target is breached** — neither index surface declares `index_depth`, `entry_hops` or a member count, checked rather than assumed because raising a target to dissolve a breach is what `.17` forbids. **And every based number in the registry's paragraphs is still true while the one unbased sentence beside them is false** — `CLAIM_VERIFICATION.md` §4 and `0067` paying off inside the paragraph that breached them. |
| `2026-08-31` | `DEV-NOTES-INDEX-DATE-SEAM.0` | **Re-derive every number at the moment of writing, one command each**, over the landed tree: `grep -c '^## ' DEVELOPMENT_NOTES.md`; `grep -cE '^## [0-9]{4}-'`; `grep -c '^- Section: '` and the two dated greps over `DEVELOPMENT_NOTES_INDEX-shards/undated.md`; `COMMIT.md` step 4 read **verbatim** rather than recalled; `python3 scripts/gen_dev_notes_index.py --check`; `bash scripts/check_enumeration_parity.sh`; `scripts/frontier_integrity.py`; `scripts/check_doctrines.sh`. No `src/` change. | **438 headings — 349 leading-dated, 78 trailing-dated, 11 undated — and the `undated` shard holds 89 of which 78 are dated.** `68` of those are from `2026-08` and the newest is `2026-08-31`, so the bucket three sentences call *closed and shrinking* took **68 entries in one month**. **The root is a citation, not a count**: `-3.4b` argued the seam was closed *because `COMMIT.md` step 4's entries carry dates*, and step 4 mandates **no date in any position**. **The index is not incomplete and this leaf does not say it is** — `ENUMERATION-PARITY` holds all 438 in both directions and passes; what fails is the route. Found by **using** the ledger, not by auditing it: an entry appended this session landed in `undated` under a `2026-08-31` heading. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `DEV-NOTES-INDEX-DATE-SEAM.2` | `DEV-NOTES-INDEX-DATE-SEAM.2 — a phrase-keyed census cannot see a paraphrase` | Either-edge key + seam floor + 8 control rows; five sites repaired. **Tree closed.** **No `src/` change.** |
| `DEV-NOTES-INDEX-DATE-SEAM.1` | `DEV-NOTES-INDEX-DATE-SEAM.1 — the fix costs what the status quo costs, one month out` | Measures the route, models both keys, rules `(i)` + `(iii)`. **No repair executed.** **No `src/` change.** |
| `DEV-NOTES-INDEX-DATE-SEAM.0` | `DEV-NOTES-INDEX-DATE-SEAM.0 — a bucket declared closed and shrinking took 68 entries in one month` | Registers the class. **No `src/` change.** |

## Changelog

- `2026-08-31` (`.2`, **a phrase-keyed census cannot see a paraphrase**): the key reads the heading's ISO date at **either edge**, `undated` falls **89 → 10** — exactly the ten headings that carry no date — and the worst shard drops from **81.2 %** of its bound to **49.5 %**, with **no landed ledger byte touched**. A heading that *looks* dated at an edge the key cannot read is now a **hard floor**; requiring a date at all stays refused, because `COMMIT.md` step 4 mandates none. **Three things cost more than the diff.** A real heading ending `(2026-04-15 → 2026-04-16)` — a date **range** — would have made the floor cry wolf on the day it landed. The false sentence had **five** sites and the fifth was a **paraphrase**, unreachable by any string the census used, while two of its six raw hits were true sentences sharing a phrase. And the control's first draft asserted **shard filenames** against a path-compressed planner, so it failed for a reason unrelated to its claim and now asserts the key's **equivalence** instead. **Tree closed**: both open questions answered, the sibling index checked and free of the class.

- `2026-08-31` (`.1`, **the cost of the fix is the cost of the status quo, one month out**):
  the route is measured — **349 of 438** reachable by date, **78** carrying a date and
  unreachable by it, **11** genuinely undated — and the treatment is ruled `(i)` + `(iii)`.
  The either-position key takes `undated` **89 → 11**, the worst shard **81.2 % → 49.5 %** of
  its bound, and **changes no landed ledger byte**. Its apparent price — depth 3, 26 shards —
  is what the **current** key reaches at **+70** synthetic August entries, against **68**
  actually written last month. `(ii)` is refused on authority and surfaced; `(iv)` and the
  retro-edit are refused on measurement. The seam gets a **generator floor**, E3-gated, with
  the limit stated. **And the count in `.0` was wrong in the direction that under-states the
  work**: the false sentence has **four** sites, not three — `docs/live-doc-registry.json`
  carries it twice, byte-identically.

- `2026-08-31` (`.0`): **registered.** The mandatory front door of a 438-section ledger tells
  its reader to descend **by date** and routes **78** dated sections to a key it describes as
  *"the early-era topical sections that predate that convention"* — **68** of them from this
  month. The splitter reads a date only at the **start** of a heading; the ledger writes them
  in two positions. The root is not the count but the **reason**: the seam was declared closed
  *because `COMMIT.md` step 4's entries carry dates*, and step 4 mandates no date at all.
