# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION: only 2 tracked documents are capped, they are the two smallest, and every one of the 10 destinations the size gates route overflow into is uncapped

## Metadata

- Tree ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`
- Status: `active`
- Roadmap lane: Workflow / doctrine adoption — live-document containment
- Created: `2026-08-08`
- Last updated: `2026-08-08` (`.4a` **done** — derivation method settled and calibrated; **both** hand-derived cap pairs have a **vestigial line axis**; `.4` split into `.4a`/`.4b`; frontier `.4b`. Previously `.3` **done** — 35 surfaces measured on five axes; the read ceiling turned out to be **two** ceilings, the binding one **4.3× tighter** than the acceptance criterion named; **2** read-path breaches; frontier `.4`)
- Owner: repo-local workflow — **opened on an explicit owner directive**, not on an agent's noticing

## Goal

Adopt and mechanically enforce the **Live-Document Size-Containment** doctrine
([`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../../LIVE_DOCUMENT_SIZE_CONTAINMENT.md), decision
[`0052`](../decisions/0052-live-document-size-containment-adoption.md)), so that every long-lived
ANVIL document stays usable as a bounded working set while its durable history stays recoverable.

**The registration census** (at `47ac5ce`, `2026-08-08` — the *motivating* measurement; the governed
census is `.3`'s):

| Surface | Lines | Bytes | Longest line |
| --- | ---: | ---: | ---: |
| all tracked `*.md` (**279** files) | — | **11,035,621** | — |
| `CHANGES.md` | 49,314 | **2,669,993** | 1,307 |
| `docs/tasks/*.md` (85 files) | 25,801 | **3,285,728** | 33,890 |
| `DEVELOPMENT_NOTES.md` | 18,124 | **1,138,689** | 845 |
| `docs/decisions/*.md` (52 files) | 12,977 | 877,422 | 5,139 |
| `book/src/*.md` (30 files) | 15,174 | 752,754 | 2,007 |
| `KNOWLEDGE_MAP.md` (derived) | 2,422 | 729,941 | 2,348 |
| `docs/knowledge/*.md` (81 files) | 5,218 | 359,982 | 1,488 |
| `docs/TASK_TREE.md` | 386 | 304,714 | **39,591** |
| `CODEBASE_ANALYSIS.md` | 2,874 | 292,661 | **24,991** |
| `ROADMAP.md` | 2,904 | 185,517 | 3,653 |
| `USER_GUIDE.md` | 2,631 | 163,444 | 512 |
| **`README.md`** (capped 250 / 12,288) | 162 | 10,676 | 378 |
| **`MEMORY.md`** (capped 50 / 6,144) | 30 | 5,175 | 994 |

**Two of 279 are capped, and they are the two smallest.** ANVIL bounded its landing page and its
resume pointer and left ~11 MB unbounded — the signature of a size rule derived from whichever file
hurt first.

**The defect, not merely the gap.** `MEMORY-ARCH`'s cap-failure routing hint names four destinations
— `docs/decisions/`, `docs/knowledge/`, `docs/tasks/`, `CHANGES.md` — and **every one is unbounded**.
Decision [`0040`](../decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md)
did not overlook that; it *argued* for it, on the grounds that append-only records *"are supposed to
grow and are never capped."* The doctrine's core invariant answers directly: *"a bounded file that
sends overflow to an unbounded neighbor has not contained anything."* ANVIL's most-exercised
containment mechanism moves bytes from a capped file into uncapped ones and records it as compliance.

> **`.1` enlarged this figure and the correction is the interesting part.** Deriving both route kinds
> from the *whole* enforcement surface shows `README-GROWTH` emits an overflow hint as well — never
> examined, because `.0` read the one enforcer that was under discussion. The measured figure is
> **10 distinct live-document overflow destinations, 0 capped**, totalling **8,683,015 B** against
> the **16,115 B** the two caps actually bound: a **539×** ratio. *A hand-read sample of a mechanism
> reports the mechanism you were already looking at.*

**And a read path has already failed.** `docs/TASK_TREE.md` — a Tier-1 bootstrap read — **could not be
opened** by this session's file-read tool (296.3 KB against a 256 KB limit), and its worst single line
is **39,591 B**. That is the maximum-line-width axis `0040` named as *"the axis nobody measures"* and
then measured on exactly one file.

## Non-Goals

- **Not a rewrite of ANVIL's history.** [`0031`](../decisions/0031-ssd-volume-exclusivity.md) forbids
  it. Sealing, partitioning and archiving preserve record order and identity; they never edit landed
  entries. [`0038`](../decisions/0038-landed-changes-entries-are-immutable.md) stands.
- **Not a revocation of [`0040`](../decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md).**
  It is subsumed and extended. Its non-licenses — above all *raising a cap needs a new decision
  record* — remain in force for every cap this tree sets.
- **Not a licence to delete anything to hit a number.** The doctrine requires duplication proved
  before deletion and archive retrieval proved before a live copy is removed. Nothing is dropped on
  size grounds alone.
- **Not an import of another project's numbers.** No threshold, lifecycle, registry entry, migration
  outcome or task id is copied from any other adoption; the neutral body forbids it and ANVIL derives
  its own. The originating copy is a **template, not an upstream**.
- **Not a claim of compliance.** `.0` registers a standard; it classifies nothing and fixes nothing.

## Acceptance Criteria

- Every tracked live document, generated view, collection, route and historical terminal is
  inventoried, with routes followed **transitively** — including the route edges implied by
  enforcers' emitted failure hints, which the doctrine counts as real pressure edges.
- Every surface is classified by lifecycle and its actual canonical source named.
- Every surface is measured on **five** axes: lines, bytes, maximum content-line bytes, collection
  file-count/aggregate, and read path.
- Health targets are **derived from ANVIL's own reviewed survivors**, with separate inclusive
  enforcement ceilings and two ordered milestones; no number is copied from elsewhere and no current
  legacy size is called healthy merely because it was measured.
- Every surface already past warning is entered as **transition debt** with an exact pinned baseline
  and a **named** remediation owner; the baseline never widens.
- One ANVIL-local data registry plus one deterministic, **unconditional** checker, registered in
  `scripts/check_doctrines.sh`, `.githooks/pre-commit`, CI, the bootstrap documentation and
  `DOCTRINE_ENFORCEMENT.md` §10.
- The checker obeys `DOCTRINE_ENFORCEMENT.md` §4's contract, is **count-floored** so it cannot pass
  vacuously, and is **negative-controlled** — including the §9 acceptance test: *delete the subject
  and re-run it.*
- No mandatory live file is left growing indefinitely, and no pressure is relieved by routing into an
  uncontained neighbour.

## Task Tree

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`
  Status: `active`
  Goal: `Every long-lived ANVIL document stays a bounded working set; durable history stays recoverable and leaves that working set by a declared operation.`
  Children: `.0`–`.7` (adopt + build the control plane; `.6` split into `.6a`/`.6b`), `.8`–`.12` (per-surface migrations)

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.0`
  Status: `done`
  Goal: `Register the doctrine: the ANVIL-owned copy, the decision, this tree, and discoverability.`
  Acceptance: `LIVE_DOCUMENT_SIZE_CONTAINMENT.md exists at the repo root with the neutral body copied VERBATIM (proved, not asserted) and an ANVIL-specific local-adoption note replacing the donor's; a donor-residue scan over that note is clean; decision 0052 records why ANVIL needs a doctrine 0040 does not supply; README.md gains one navigation row and stays inside both caps.`
  Verification: `Neutral body proved byte-identical by SHA-256 over the region after the local-adoption END fence: donor 16,673 B / 6c4e8a51dcd735dd == ANVIL 16,673 B / 6c4e8a51dcd735dd. Local note proved fully replaced and scanned clean over 12 donor tokens (project names, decision numbers, task ids, registry filenames, migration counts). Registration census measured at 47ac5ce over 279 tracked *.md = 11,035,621 B, of which 2 files are capped. Routing-hint defect confirmed by reading scripts/check_memory_architecture.sh: all four hint destinations are uncapped — ENLARGED at .1 to 10 of 10, by deriving the same fact from the whole enforcement surface instead of the one enforcer under discussion. Read-path failure OBSERVED, not predicted: docs/TASK_TREE.md (296.3 KB) was refused by this session's file-read tool at its 256 KB limit during the Tier-1 bootstrap read. bash scripts/check_doctrines.sh green on all 11.`
  Commit: `d0426bd`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.1`
  Status: `done`
  Goal: `Inventory every live document, generated view, collection, route and historical terminal — completely, and mechanically.`
  Acceptance: `A complete enumeration derived from the tree (git ls-files), never hand-listed — a hand-listed inventory is precisely the 0033 shadow this project repairs by deletion. Routes are followed TRANSITIVELY and BOTH route kinds are separated per the doctrine: reader navigation vs author overflow, the latter derived from enforcers' emitted failure hints as well as hand-authored links, since an undeclared path-shaped hint is a real pressure edge. Output: one machine-readable inventory + the count of surfaces and route edges, with the residual (files present, files inventoried) proven zero.`
  Verification: `Delivered as scripts/live_doc_inventory.py — a DERIVATION, not a list: git ls-files is the authority and every later leaf reads the script rather than a copy of it. Census at d0426bd: 282 tracked *.md = 11,106,985 B across 32 surfaces (27 singletons + 5 collections), RESIDUAL 0 — the identity every *.md is either a singleton or a member of exactly one collection holds, so nothing is silently omitted. Routes: 843 reader-navigation edges, 22 author-overflow edges, the two kinds separated as the doctrine requires. Determinism proved: two --json runs byte-identical by SHA-256 (b69f2e7913effb12...). Extractors carry the lessons other ANVIL extractors paid for — whole-file not line-wise (a link text may wrap across a newline: BOOK-LINK-INTEGRITY.3), fence-masked (a link inside a fence is an example, not a route), and count-floored by the residual identity. THE FINDING, AND IT IS LARGER THAN .0 RECORDED: .0 measured MEMORY-ARCH's routing hint at 4-of-4 uncapped. The derivation finds README-GROWTH ALSO emits an overflow hint, which nobody had examined, so the true figure is 10 distinct live-document overflow destinations — CHANGES.md, ROADMAP.md, TOOLBOX.md, USER_GUIDE.md, book/src/, docs/TASK_TREE.md, docs/decisions/, docs/evidence/, docs/knowledge/, docs/tasks/ — of which 0 ARE CAPPED. Mechanically confirmed: grep over scripts/*.sh finds exactly two cap constants in the repository (README-GROWTH 250/12,288 and MEMORY-ARCH 50/6,144), and neither governs any of the ten. ANVIL therefore bounds 16,115 B of surface and routes its overflow into 8,683,015 B of unbounded surface — a 539x ratio. Extractor deliberately OVER-collects (7 further candidates: ENUMERATION-PARITY sync targets, NO-BOOT-VOLUME-REFS forbidden paths, 2 prose artifacts), because the doctrine makes an undeclared path-shaped hint fail closed; separating a genuine pressure edge from a sync target is a DECLARATION and belongs in .6's registry, not a hand-curated exclusion list here. One filter only, a parse fix not a judgement: a single-character path segment, since the hint text "layer B" yields a spurious "B/". bash scripts/check_doctrines.sh green on all 11.`
  Commit: `this commit`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.2`
  Status: `done`
  Goal: `Classify each inventoried surface by lifecycle and name its actual canonical source.`
  Acceptance: `Every surface carries exactly one of the doctrine's eight classes (or a locally defined one that makes growth stop, partition under fixed bounds, or be governed by exact fresh authority). Each classification cites the information ROLE that produced it, per "choose the storage topology from the information role" — not a line count. MEMORY.md enters already classified bounded_snapshot by 0051. Renaming an append-only blob is not a new lifecycle, and classification alone never waives existing debt.`
  Verification: `DONE — 35 SURFACES CLASSIFIED, AND THE FIRST FINDING WAS THAT THE SET HANDED TO THIS LEAF WAS TWO SHORT. THE UNIVERSE CORRECTION, WHICH CAME BEFORE ANY CLASSIFYING: .1 proved `residual 0`, and the proof was sound over the set it walked — every tracked *.md is inventoried. But the doctrine's checklist step 2 says INVENTORY EVERY LIVE DOCUMENT, and .cursorrules and .windsurfrules are tracked prose bootstrap pointers that carry no extension, so a *.md universe cannot see them and the residual read 0 while two live documents were missing. This is 0055's finding in a SECOND instrument and a second author: a clean residual proves an extractor covered ITS universe, never that the universe was the right one. Neither a count floor nor a residual can catch it, because the universe is chosen before either mechanism runs. REPAIRED BY DERIVATION, NOT BY WIDENING A GLOB BY HAND: live_doc_inventory.py now reads the bootstrap set out of scripts/check_memory_architecture.sh's own BOOTSTRAP_FILES array — the list MEMORY-ARCH enforces, and the same enforcement surface flow_edges() already mines — so a seventh pointer needs no edit here and no hand-list appears (0033). Scripts, hooks and .gitignore stay OUT and the script says so: the doctrine governs documents. BASELINE-CONTROLLED (0047 rung R1, git show — no match step to no-op): the pre-repair extractor reports 287 *.md / 33 surfaces / residual 0 / ZERO rows for the two pointers; the repaired one reports 289 live docs / 35 surfaces / residual 0 / both pointers present. THAT CONTROL RAN VACUOUSLY ON ITS FIRST ATTEMPT AND IS RECORDED RATHER THAN SMOOTHED OVER: run from .cache/scratch/ the copied baseline printed 0 surfaces / 0 bytes, because it resolves its repo root from its own __file__ — the identical defect UNGATED-PRACTICE-AUDIT.4 found in commit_slice.sh's first cut, and it would have read as "the repair changed everything" instead of "the experiment did not run". Re-run from scripts/ under a dot-prefixed temp name, then deleted. THE CLASSIFICATION IS DATA, NOT PROSE: docs/live-doc-registry.json, one record per surface carrying surface_id / path / kind / lifecycle / canonical_source / owner / role, where ROLE is the information role that produced the class per "choose the storage topology from the information role" — never a line count. It is the SEED of .6b's registry rather than a second registry, so .6b extends these records instead of re-typing them (a copy would be the 0033 shadow). WHAT IS ABSENT IS DECLARED IN THE FILE ITSELF: no limits, no milestones, no debt, no route declarations — a record with no limit is UNMEASURED, never COMPLIANT, and .4/.5/.6b own those fields. TALLY: 14 maintained_reference, 13 bounded_snapshot, 5 partitioned_canonical, 1 rolling_ledger, 1 generated_projection, 1 archive_terminal. TWO CLASSES ARE DECLARED UNUSED WITH REASONS, because silently skipping a class is how a class set becomes decorative: external_terminal (ANVIL retains nothing in an independently managed system — `origin` appears in the archive descriptor as a REACHABILITY guarantee, not a retention authority) and frozen_legacy (it requires an exact write prohibition and no surface carries one; DEVELOPMENT_NOTES.md is the surface a reader would expect there and it was APPENDED TO IN THIS COMMIT, so declaring it frozen would be false). THREE CLASSIFICATIONS WHERE THE OBVIOUS ANSWER IS WRONG, EACH WITH THE REJECTED ALTERNATIVE RECORDED IN THE DATA: (1) ROADMAP.md is partitioned_canonical, NOT bounded_snapshot — that class forbids embedded chronology while the neutral body states closure facts legitimately put old dates in current roadmaps, so a roadmap forced to drop them is misclassified, not overweight. (2) CODEBASE_ANALYSIS.md is maintained_reference, NOT generated_projection — it is hand-authored and not mechanically derivable, and 0039 measured 9 of 13 per-file claims stale, so calling it a projection would promise a freshness proof nothing can supply and convert an owned staleness problem into an implied guarantee. (3) docs/TASK_TREE.md is bounded_snapshot even at 316,151 B with a 39,591 B line — the ROLE is a one-row-per-tree index, and 0042 measured 81.9 % of leaves re-stated there, so the size is the row contract being violated, which is exactly what transition debt at .5 and the migration at .10 exist for. Classification never waives debt, and the registry says so. OPEN QUESTION ANSWERED ON THE EVIDENCE: docs/knowledge/ IS partitioned_canonical with KNOWLEDGE_MAP.md as its generated_projection — the map holds no unique fact and can be deleted and rebuilt, a card cannot. .6a's INSTRUCTION DISCHARGED AT THE RIGHT PLACE: the archive_terminal record NAMES ARCHIVE-RETRIEVAL as its retrieval control and the registry does not re-implement digest verification. THE JOIN IS MECHANICAL, so the classification cannot drift from the derivation it classifies: live_doc_inventory.py --classify checks BOTH residuals (a derived surface with no record; a record naming no surface), duplicate paths, a lifecycle outside the doctrine's eight, missing required fields, and an unused class left unexplained. NEGATIVE-CONTROLLED FIVE WAYS, every mutation proved to have landed by scripts/negative_control.sh (which refuses a zero-count substitution): a non-doctrine lifecycle FIRES; an emptied owner field FIRES; a record repointed at a nonexistent path FIRES (on both legs at once — orphan record AND unclassified surface); a reworded role is SILENT; and the registry moved away FIRES, carried by mv rather than a substitution. bash scripts/check_doctrines.sh green on all 10. Docs + one instrument mode; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.`
  Commit: `this commit`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.3`
  Status: `done`
  Goal: `Measure every surface on all five axes, deterministically and reproducibly.`
  Acceptance: `Lines, bytes, maximum content-line bytes (raw content bytes, excluding LF and an optional preceding CR), collection file-count/aggregate, and read path. The maximum-line axis is measured on EVERY surface, not one: 0040 named it and measured it once, and docs/TASK_TREE.md's 39,591 B line plus CODEBASE_ANALYSIS.md's 24,991 B line are what that omission cost. Read path includes whether an ordinary reader/tool can open the file at all — a Tier-1 read that exceeds a 256 KB tool limit has already failed.`
  Verification: `DONE — 35 surfaces on five axes via scripts/live_doc_inventory.py --census, and THE ACCEPTANCE CRITERION AS WRITTEN WOULD HAVE UNDER-REPORTED THE ANSWER BY HALF. THE FINDING, AND IT WAS OBSERVED RATHER THAN REASONED: the acceptance says "a Tier-1 read that exceeds a 256 KB tool limit has already failed", which models ONE ceiling. There are TWO, and the 256 KB one is not the binding one. Both were hit while executing this leaf. (1) HARD REFUSAL at 262,144 B: docs/TASK_TREE.md was refused outright during the Tier-1 bootstrap read — the third such observation, and it has GROWN across them (296.3 KiB at .0, 310.7 KiB here, i.e. 318,169 B — the surface that opened this tree gained ~22 KB while the tree that exists to contain it was being built). (2) SILENT TRUNCATION far below that: docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md — THIS FILE, the Tier-2 read SESSION_BOOTSTRAP.md requires "in full" — returned a PARTIAL view at 74,746 B, 3.5x UNDER the byte ceiling, because its 30,831 tokens exceeded a 25,000 cap. The byte ceiling announces itself with a message naming its own limit; the token ceiling reports SUCCESS and paginates, so it is invisible unless someone subtracts "showing lines 1-320" from "465 total". MEASURED COST OF MODELLING ONLY THE LOUD ONE: 2 of 86 task trees unreadable, against 16 for the ceiling that binds — an 8x under-count, and the file this leaf was written from sits in the 14 it missed. Carded as [[a-capacity-ceiling-is-rarely-one-number]]; it is the same family as [[a-clean-residual-only-covers-its-own-universe]] one step earlier — there the set of SUBJECTS was too narrow, here the set of FAILURE MODES was, and neither a count floor nor a residual sees either because both are fixed before those mechanisms run. THE AXIS IS A JOIN, NOT A THRESHOLD, and that is what stops it pre-empting .4: 833 KB reached by grep (KNOWLEDGE_MAP.md) is a non-event, 75 KB a session must read in full is a failure, so the predicate is MANDATORY-IN-FULL ∧ NOT-READABLE-IN-ONE-READ. Three derived legs: OPENABLE (bytes vs both ceilings), TIER (the obligation), REACH (navigation hops from README.md, the tool-neutral entrypoint — a surface no route reaches has no reader path whatever its size). THE OBLIGATION IS DERIVED FROM THE CONTRACT, NEVER TYPED HERE (0033): tiers are parsed out of SESSION_BOOTSTRAP.md's own tier tables — tier1=7, tier3=7 — and Tier 2, which has NO table, would have been skipped by a table-only parser and would have lost the binding case. Its item 1 names one unconditional in-full read, "open its owning docs/tasks/<TREE>.md in full", so Tier-2 items carrying that phrase contribute their PLACEHOLDER-BEARING path tokens: <TREE> is the "one member chosen per leaf" shape, it resolves to the collection, and it CANNOT reach a plain filename — which matters because item 2 also says "in full" while naming CODEBASE_ANALYSIS.md, where the phrase attaches to the SOURCE and the file is explicitly "the map, never the substitute". A per-item lexical tag would have mis-promoted it. Narrow on purpose (0054 measured what a lexical predicate over prose is worth) and stated as an instrument classification, not a gate verdict. THE MEASURED CENSUS, at this commit: 35 surfaces / 290 files / 95,945 lines / 8,862,652 B, worst content line 39,591 B (docs/TASK_TREE.md). Read path: 5 REFUSED whole-file (DEVELOPMENT_NOTES.md 1,162,808 · KNOWLEDGE_MAP.md 833,887 · docs/tasks/ worst member 571,398 · docs/TASK_TREE.md 318,169 · CODEBASE_ANALYSIS.md 292,580), 5 TRUNCATED but not refused (ROADMAP.md · USER_GUIDE.md · book/src/ · docs/AGENT_INTROSPECTION_SCHEMA.md · docs/decisions/), 11 UNREACHABLE from README.md, and 2 READ-PATH BREACHES: docs/TASK_TREE.md [tier1] and docs/tasks/ [tier2_full, 16 of 86 members over the truncation ceiling, 2 refused outright]. THE THREE TIER-3 REFUSALS ARE NOT BREACHES AND THE CENSUS SAYS SO — DEVELOPMENT_NOTES.md and KNOWLEDGE_MAP.md are grep-by-topic surfaces by contract, so their whole-file size is the wrong question and their max-line figure is the right one. CODEBASE_ANALYSIS.md is refused at 292,580 B yet is NOT declared a breach, and the reason is recorded rather than assumed: the contract calls it "the map, never the substitute", so no clause obliges reading it in full. That is a judgement the data exposes rather than hides, and .4 owns whether a 292 KB map is a usable map. WHAT IS DELIBERATELY NOT DELIVERED: no committed census JSON. .12 must diff against .3's baseline, and the baseline is the NUMBERS IN THIS RECORD plus the re-runnable script — a committed dump of a derived measurement is derivable ∧ growth-coupled ∧ silent, i.e. 0033's shadow, and .1's header already binds every consumer to read the script rather than a copy of it. docs/live-doc-registry.json stays limit-free: .4 sets targets, .5 pins debt, and a measurement is not a limit. NOT A GATE, deliberately and like book_prose_census.py: --census exits on INSTRUMENT health (broken floor, broken extractor), never on the repository's compliance, because a census that failed whenever it found something would be unrunnable on the day it is most needed. DETERMINISM PROVED: two --census --json runs byte-identical, SHA-256 65de515b5637147c…. FLOORED FOUR WAYS, each proved to fire: no "## Tier 1" section, 0 tier1 surfaces, 0 tier2_full surfaces, and README.md reaching 0 surfaces. Unmatched tier tokens are PRINTED, not dropped (5 today: git log, src/, tests/, examples/, .rs — the contract legitimately routes non-document surfaces), because a token that SHOULD have matched and did not is exactly how a tier silently empties. CONTROLLED SEVEN WAYS. Rung R1 first (0047 — no mutation, so no match step can fail): a PARAMETER SWEEP of the ceilings gives 0 breaches at 999,999,999 B, 2 at the observed ceilings, 8 at 1 B — and the 8 are exactly the mandatory-in-full set (7 tier1 + docs/tasks/), so the predicate tracks the parameter and is neither stuck on, stuck off, nor pinned to a hard-coded filename. Then four mutations via scripts/negative_control.sh, every one proved to have landed: Tier-1 heading broken ⇒ FIRES; the Tier-2 "in full" phrase removed ⇒ FIRES; README.md's outgoing links neutered ⇒ FIRES on the reach floor; and DOCTRINE_ENFORCEMENT.md §9's acceptance test — DELETE THE SUBJECT AND RE-RUN — by removing docs/TASK_TREE.md from the Tier-1 table: breaches 2 → 1, the file demoted to `subject`, and the orphaned token REPORTED rather than swallowed; restored ⇒ 2. Two SILENT controls, and getting them right is itself recorded: the first attempt changed "signal" to "sign" in SESSION_BOOTSTRAP.md and the census MOVED — not because the tier extractor is prose-sensitive but because the census measures BYTES and the file got two bytes shorter, so a byte-reporting instrument fires on any byte change by construction. Re-run LENGTH-PRESERVING (stop→halt outside the tables; stopped→stalled inside a Tier-1 row's SECOND cell) ⇒ both SILENT, which is the stronger result: only the first cell is read. That is §7's saturated-instrument trap in a second guise and is now in TOOLBOX.md §6, together with the other control-design defect hit here — scripts/negative_control.sh slurps with perl -0777, so ^ does NOT anchor per line and a correct-looking s/^## Tier 1 /…/ returned exit 9, THE EXPERIMENT DID NOT RUN. The instrument told the truth and it is recorded rather than quietly re-typed. bash scripts/check_doctrines.sh green on all 10; knowledge-map regenerated and in sync. Docs + one instrument mode; no src/, tests/ or examples/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.`
  Commit: `this commit`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4`
  Status: `active`
  Goal: `Derive ANVIL's own health targets and separate inclusive enforcement ceilings, with two ordered milestones.`
  Acceptance: `Targets derived from ANVIL's reviewed survivors, exactly as 0036 §(c) and 0040 §(c) derived README.md's and MEMORY.md's rather than fitting them to current size. Health target and inclusive ceiling are DIFFERENT declared values; the ceiling rejects only actual > ceiling and is a quarantine boundary, never evidence of health. Warning must leave capacity for the largest normal update plus the rollover transaction. A ceiling increase needs a separate reviewed authority record — a surface declaration cannot authorize itself. Lowering is free. Product-sized maintained reference gets per-part limits and exact per-change aggregate authority instead of a dishonest fixed aggregate cap.`
  Children: `.4a` (settle and calibrate the derivation METHOD before 33 numbers are minted), `.4b` (apply it and land the numbers)

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4a`
  Status: `done`
  Goal: `Settle the derivation METHOD and calibrate it against the only two caps ANVIL has already derived by hand — before it is applied 33 times.`
  Acceptance: `SPLIT ON A REAL TRIGGER, not on size. .4 mints limits for 35 surfaces on up to 5 dimensions, and every one of them arrives with a RATCHET: the doctrine makes raising a ceiling require a new reviewed authority record while lowering is free. A wrong number is therefore expensive by construction and cheap to prevent, which is the Splitting Rules' "hides an unresolved policy choice behind implementation wording" exactly. This leaf answers the policy questions; .4b applies the answers.`
  Verification: `DONE — three questions settled, one of them by a measurement that enlarges an already-registered leaf. (1) THE METHOD, generalized from the only two instances ANVIL has: 0036 §(c) and 0040 §(c) agree on a five-step shape — state the surface's CONTRACT in the contract's own words; estimate the content that contract legitimately holds; convert to the other axis with a DEMONSTRATED-ACHIEVABLE density measured on a correctly-layered instance, budgeted at the top of the legitimate range; round to a modest boundary set deliberately BELOW any illustrative figure so there is no room to regrow into; and state the derivation beside the number. Neither derived from what the file then weighed — README.md was 1,771 lines when its cap was set at 250, MEMORY.md 20,311 B when its cap was set at 6,144 — and that is the whole discipline. (2) THE AXIS-LIVENESS RULE, AND IT IS THE FINDING. A two-axis cap pair implies a density, bytes_cap / lines_cap, and only the axis whose implied density crosses the surface's achievable band can ever bind. MEASURED ON BOTH OF ANVIL'S PAIRS AND BOTH HAVE A DEAD LINE AXIS: README.md runs 67.3 B/line against an implied 49.2, so its 12,288 B cap binds at 182.5 lines and the 250-line cap is unreachable; MEMORY.md runs 194.5 B/line against an implied 122.9, so its byte cap binds at 31.6 lines against a 50-line cap. .13 recorded this for MEMORY.md AS A FACT ABOUT MEMORY.md; it is a property of every pair this project sets, and DOCTRINE_ENFORCEMENT.md §10 tells the reader both axes are load-bearing in BOTH cells. THIS IS EMPHATICALLY NOT AN ARGUMENT FOR LOWERING A LINE CAP — fitting a cap to current size is what 0036 §(c) and 0040 §(c) refused and what .13 already warns against. A dead axis costs nothing and revives if density falls; what is wrong is the CLAIM, and the rule .4b inherits is about DECLARATION: state a pair's implied density beside it, so a dead axis is visible when minted rather than discovered two months later. .13 IS ENLARGED RATHER THAN DUPLICATED — its acceptance said correct "the MEMORY-ARCH cell"; it now owns BOTH cells, which is the same enlargement .1 performed on .0 and .2 on .1 in this tree. (3) HOW 0040'S NON-LICENSES SURVIVE, because the collision is real and would have bitten .4b: 0040 §1/§2 say it does not license capping any class-A record (DEVELOPMENT_NOTES.md, docs/tasks/, docs/decisions/, docs/evidence/) or any B2 surface (USER_GUIDE.md, book/src/, ROADMAP.md, TOOLBOX.md, CODEBASE_ANALYSIS.md), while this doctrine requires EVERY governed surface to declare limits. The resolution is the doctrine's own and needs no exception: THE CLASS DETERMINES WHICH KIND OF LIMIT IS LEGITIMATE. maintained_reference (14 of 35 surfaces) never gets a fixed aggregate cap — the neutral body calls that dishonest because legitimate scope changes with the product — and gets per-part limits, a bounded complete mandatory index and exact per-change aggregate authority instead. rolling_ledger gets a bounded CURRENT WINDOW plus a seal boundary, never a bounded total. partitioned_canonical gets per-part, file-count and aggregate. So a fixed cap lands only on bounded_snapshot, and 0040's non-licenses are honoured by construction rather than argued around. MECHANICAL LEG, so none of this is prose-only: live_doc_inventory.py --axis-liveness reads each cap from THE SCRIPT THAT ENFORCES IT (never a copy) and reports measured density, implied density, the line count at which the byte cap binds, and the verdict. The subject mapping is authoritative not shadow — no set in this repository enumerates which check caps which surface, so 0033 test (1) fails and it cannot fall out of date. CONTROLLED TWO WAYS, both landed: raising BYTE_CAP to 40,000 in check_readme_growth.sh flips README.md to `live` (594.2 ln) and the dead count 2 to 1, proving the values are READ and not hardcoded; renaming LINE_CAP fires the floor. AND THE CONTROL LEFT A DEFECT BEHIND, recorded rather than quietly fixed: scripts/negative_control.sh restore reported "verified byte-identical to the backup" while silently dropping the executable bit, turning check_readme_growth.sh 100755 into 100644. The claim was narrowly true (bytes) and materially incomplete (mode), which is this repository's own recurring failure family in the instrument built to prevent it. The driver's meta-check CAUGHT it — META-FAIL: registered check not executable — so defense in depth held and nothing landed; it is routed to its own tree rather than patched mid-slice, per the pivot rule. Also re-confirmed live: negative_control.sh slurps with perl -0777, so a ^-anchored expression returns exit 9, twice in this session, minutes after that gotcha was written into TOOLBOX.md §6. bash scripts/check_doctrines.sh green on all 10. Docs + one instrument mode; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.`
  Commit: `this commit`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b`
  Status: `pending`
  Goal: `Apply .4a's method: land health targets, inclusive ceilings and two ordered milestones for every surface, in the registry.`
  Acceptance: `.4's acceptance, now with the method settled. Every declared cap pair states its IMPLIED DENSITY beside it and is checked by --axis-liveness, so a dead axis is visible at mint time. The KIND of limit follows the lifecycle class per .4a: a fixed aggregate cap lands only on bounded_snapshot; maintained_reference gets per-part limits plus exact per-change aggregate authority; rolling_ledger gets a bounded current window plus a seal boundary; partitioned_canonical gets per-part, file-count and aggregate. 0040's non-licenses bind every number. Targets are derived from ANVIL's reviewed survivors and NEVER from what a surface currently weighs, and the read-path ceilings .3 measured bound the answer without being it — an environment fact is not a health target.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.5`
  Status: `pending`
  Goal: `Record transition debt for every surface already past warning, each with a named owner.`
  Acceptance: `Exact measured baseline, named remediation owner, deadline or ordered frontier, unchanged ceiling. The baseline is monotonic non-increasing across revisions; an atomic content reduction may lower it so the ceiling can ratchet down. Only records needed to complete the containment transition may extend a rollover-debt surface. The debt exception ends when the migration lands and can never excuse ceiling overflow.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6`
  Status: `active`
  Goal: `Build the ANVIL-local data registry and its single deterministic checker.`
  Children: `.6a` (settle the ARCHIVE-RETRIEVAL boundary before building), `.6b` (build the registry + checker)

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6a`
  Status: `done`
  Goal: `Settle whether .6's checker ABSORBS ARCHIVE-RETRIEVAL or COMPOSES with it — before the checker is designed, not after.`
  Acceptance: `.8b registered ARCHIVE-RETRIEVAL calling it "absorbable later", which left .6's own minimum fail list ("failed archive digest/retrieval proof") pointing at an undecided boundary. A design question answered after the code is written is answered by the code. Decide it on the doctrines' own tests, and record the reasoning where the next author of .6 will hit it.`
  Verification: `DECIDED: NOT absorbed. .6b's registry must NAME ARCHIVE-RETRIEVAL as docs/archive/'s retrieval control — the doctrine's own "generation or retrieval checks" field is exactly this — and must NOT re-implement it. FOUR REASONS, decisive one first. (1) THE COUNT FLOOR CANNOT SURVIVE ABSORPTION. Standalone, the floor is a fact about the filesystem: docs/archive/ is non-empty or the check fails. Absorbed into a registry-driven checker it necessarily becomes "the registry declares an archive record" — a declaration under the author's own hand — so deleting the record would delete the assertion with it. That converts a tree fact into a SELF-AUTHORIZING one, which this very doctrine forbids elsewhere ("a surface declaration cannot authorize itself"), and it is the §9 vacuity failure the floor exists to prevent. A merge would trade a floor that cannot be edited away for one that can. (2) feedback_full_factorization forbids two mechanisms for one JOB, and .8b MISAPPLIED it. The governing §10 test is "does an existing doctrine own the subject?" — MEMORY.md's byte cap sits INSIDE MEMORY-ARCH because that doctrine already owned the file's size, whereas TABLE-RENDER-FIDELITY registered standalone because nothing owned markdown well-formedness. .6b will own declared surface limits, lifecycles and routes; nothing in that set owns whether bytes absent from every worktree are still fetchable from object storage. Two subjects, not one. (3) DIFFERENT ARCHETYPE (§3): .6b is structural declaration-conformance (registry vs tree); ARCHIVE-RETRIEVAL is an ORACLE re-executing git show against storage OUTSIDE the tree. Folding an oracle into a conformance checker gives one exit code for two kinds of truth and costs the driver its per-doctrine PASS/FAIL. (4) COMPOSITION IS WHAT THE STANDARD PRESCRIBES — one control plane naming one specialist check is the doctrine followed, not worked around. HONEST LIMIT, stated so it stays checkable: if .6b ever re-implements digest verification internally, THAT is the duplicate to delete, not this doctrine. Recorded in decision 0053's 2026-08-08 amendment, in DOCTRINE_ENFORCEMENT.md §10's row, and in the check script's own header — three places the next author of .6b cannot miss. bash scripts/check_doctrines.sh green on all 10.`
  Commit: `this commit`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6b`
  Status: `pending`
  Goal: `Build the ANVIL-local data registry and its single deterministic checker.`
  Acceptance: `Data-only registry consumed by one checker. Per .6a, the registry NAMES ARCHIVE-RETRIEVAL as docs/archive/'s retrieval control and the checker does not re-implement digest verification. The registry is itself finite: schema-versioned metadata declaring positive maximum data-record count, total file bytes and raw bytes per record; finite array cardinalities; scalar byte limits; closed identifier domains; unknown fields fail closed. The checker obeys DOCTRINE_ENFORCEMENT.md §4 (exit code is the verdict, explains on breach, deterministic, mutates nothing, path-agnostic), is COUNT-FLOORED so it cannot pass vacuously, and fails on the doctrine's minimum list — undeclared surface or destination, forbidden persisted path, missing owner/lifecycle/limit, route cycle or route to an uncontrolled neighbour, stale projection, mutated sealed unit, warning without owned remediation, actual above ceiling, unauthorized ceiling increase or rewritten baseline.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.7`
  Status: `pending`
  Goal: `Register the check in every enforcement layer, and prove it can fire.`
  Acceptance: `One line in scripts/check_doctrines.sh's DOCTRINES array, a §10 row, the README doctrine-id enumeration (itself gated by ENUMERATION-PARITY), .githooks/pre-commit and CI reached via the driver, and the bootstrap documentation. Runs UNCONDITIONALLY like README-GROWTH and BOOK-LINK-TARGETS — a breach can arrive by revert or merge. Negative-controlled via scripts/negative_control.sh, and subjected to §9's acceptance test for coverage-shaped checks: DELETE THE SUBJECT AND RE-RUN IT; a check that still passes with the thing it checks removed is checking nothing.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8`
  Status: `active`
  Goal: `CHANGES.md — RETIRE it. Owner directive 2026-08-08: "CHANGES.md should go, I mean retired. CHANGES.md is replaceable by git log+task-trees."`
  Children: `.8a` (prove the duplication claim before anything is deleted), `.8b` (execute the atomic transition)

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8a`
  Status: `done`
  Goal: `Prove or refute the claim that CHANGES.md is recoverable from git log + the task trees, BEFORE any byte is removed.`
  Acceptance: `The doctrine requires a duplicate PROVED before deletion, never assumed. The owner's directive settles the DESTINATION (CHANGES.md is retired); this leaf settles the MANNER, and the two answers are materially different operations: a proved duplicate is removed with a link, while unique content must leave the working set as an archive_terminal because deleting it destroys information.`
  Verification: `REFUTED, decisively, and the retirement changes shape rather than stopping. scripts/changes_recoverability_probe.py at b7bac03 over all 715 entries: only 1 entry (0.1%) is fully recoverable, and 55,528 of 149,512 content words (37.1%) exist ONLY in CHANGES.md. Addressability was ALSO over-reported: 638 entries carry a "Landed as:" LINE but only 325 (45.5%) name a hex hash, and 1 of those 325 does not resolve in this repository at all (cf3dc3c1...) — so SESSION_BOOTSTRAP.md's documented "632 of 709 carry a Landed as: hash" was counting lines, not hashes, and the true figure is roughly half. 477 of 715 (66.7%) name a task-tree leaf. METHOD: word-multiset residue per entry against its canonical sources (the commit message at its recorded hash + the full text of the task file its leaf id names), word-level rather than line-level because the sources legitimately rephrase, so a line diff would report a spurious total loss on well-covered entries. CONCLUSION: CHANGES.md is NOT a duplicate of git log + task trees. Retirement proceeds — the file stops being a mandatory live surface, which is the whole of what the directive asks — but as an archive_terminal SEAL, never a deletion. A hash proves an entry is ADDRESSABLE; it says nothing about whether the prose beside it survives anywhere else, and this measurement is what separates the two.`
  Commit: `this commit`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8a2`
  Status: `done`
  Goal: `Correct .8a's headline figure and the instrument that produced it, on an owner challenge asking WHAT the residue actually is.`
  Acceptance: `.8a reported 37.1% of CHANGES.md content words as existing ONLY there, and concluded seal-not-delete. The owner asked what that content IS — a question .8a answered with a percentage rather than an anatomy. Restate the figure correctly, fix the instrument, and re-scope .8b to whatever the corrected measurement supports.`
  Verification: `.8a's 37.1% MEASURED THE MATCHER, NOT THE CONTENT, and the confound is stark once bucketed: entries whose commit AND task file both resolved show 11.5% residue; entries where NEITHER resolved show 100% BY CONSTRUCTION, and there were 162 of those (26,051 words, nearly half the total) because their headings are date-slugs my regex ignored and their hashes live in separate "Record <slug> commit hash <h>" commits the probe never traversed. Transferable rule: a coverage metric whose denominator is "sources I managed to locate" reports the locator's competence and calls it a property of the subject. CORRECTED ERA SPLIT (the boundary is the recorded 2026-05-17 task-tree doctrine date, not a fitted percentile): task-tree era 453 entries / 13,836 residue words = 12.9%; pre-task-tree 263 entries / 41,694 = 91.2%, i.e. 75% of ALL residue predates the task trees. AND THE DURABLE LAYERS POSTDATE THAT ERA TOO — earliest ADR 2026-06-04, earliest KM card 2026-06-05, first commit 2026-04-15 — so the owner's "we have task-trees, KM cards, ADRs" does not cover it a priori and had to be measured. MEASURED, cumulatively, against EVERY durable layer (all commit messages + DEVELOPMENT_NOTES.md + book + ADRs + KM cards + task files): of 5,958 distinct pre-era content words, 918 (15.4%) appear in NO layer — 356 numeric/identifier tokens and 295 prose words. THE 295 ARE OVERWHELMINGLY ORDINARY ENGLISH carrying no engineering fact (okay, mainly, nearby, slower, sooner, certain, arise, spin, drag, piles, lottery, syllabus). The only technically meaningful residue is ~15 code identifiers — childinputwidthmismatch, childoutputwidthmismatch, flopidmismatch, undefineddriveroot, undefinedflopnode, constantprob, terminalreuseprob, muxarmsrange, hierarchyfacts, fraig, peepopt, thiserror, sessionstart, hookeventname, hookspecificoutput — and src/ was NOT in the coverage set, so even those are over-counted. CONCLUSION REVERSED: there is no irreplaceable engineering content in CHANGES.md. .8b is DELETE, not seal. Instrument repaired rather than only the record: --layers mode added, with the era boundary derived from a recorded doctrine date.`
  Commit: `this commit`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b`
  Status: `done`
  Goal: `Execute the atomic transition: DELETE CHANGES.md outright and stop writes to it. Owner directive 2026-08-08, upheld by .8a2's measurement — not sealed, not archived to a new file: removed.`
  Acceptance: `The eight-step protocol, in one commit. FIRST, the bounded salvage .8a2 sized at ~15 code identifiers: check each against src/ and promote to a KM card ONLY any that names a removed feature with no other home — minutes, not a migration. THEN git rm CHANGES.md. Retention is the git version object, which the doctrine calls conditional and NOT self-proving, so the descriptor must name a retention owner, a reachability guarantee and a recovery procedure (git show <hash>:CHANGES.md; 0031 forbids history rewriting, which makes the objects stable). THE REACHABILITY LEG IS NOW CLOSED: measured 195 unpushed at .8a2 (the 196 reported earlier was an arithmetic slip, corrected here), and the owner granted an EXCEPTIONAL push on 2026-08-08 specifically so the descriptor's reachability guarantee can be written truthfully — recorded as 0041 §(d.1), which leaves the 200-commit cadence unchanged and licenses nothing beyond this leaf. Superseded approach, recorded so it is not re-litigated: seal the existing content preserving record order and identity BYTE FOR BYTE (0031 forbids rewriting history, 0038 makes landed entries immutable); write an archive descriptor carrying schema version, former path, covered range, locator, line/byte counts, content digest, a repository-root-relative retrieval procedure, and an executable proof that retrieval reproduces the declared content; update every surface that mandates the file. BLAST RADIUS, measured at .8a and non-trivial: COMMIT.md's unconditional mandate, TOOLBOX.md Part 2, README.md's navigation table, MEMORY_ARCHITECTURE.md, docs/TASK_TREE.md's live-doc relationship section, SESSION_BOOTSTRAP.md Tier 3 — and TWO REGISTERED DOCTRINES DIE WITH IT: CHANGES-ENTRY-PLACEMENT loses its subject entirely, and CODE-CHANGE-EVIDENCE loses its only remaining assertion (RESUME-POINTER-COMMIT-PATH-COUPLING.2 removed the MEMORY.md leg). That is not a loss of enforcement: DOCTRINE_ENFORCEMENT.md §6 already says the measured result belongs in "CHANGES.md + the owning task leaf", and TASK-TREE-OWNERSHIP already asserts the task file is co-staged — so the evidence requirement COLLAPSES onto the task leaf, which is feedback_full_factorization removing a second mechanism rather than weakening a gate. A version object is NOT a self-proving archive (the doctrine is explicit), so "git history has it" is insufficient on its own and needs a named retention contract with owner, reachability guarantee and recovery procedure — or, preferred, a content-addressed file on the repository volume.`
  Verification: `DONE — all eight protocol steps in one commit. (1) STOP WRITES: COMMIT.md's unconditional mandate deleted; the record moves to the commit message body + the owning leaf's Verification Log. (2) CLASSIFY / (3+4) IDENTITY: measured at 614ad7e — 718 entries, 49,640 lines, 2,691,675 B, SHA-256 8568c8c65c1071d7…, blob 912ff9a9…, covered range 2026-04-15…2026-08-08 across 838 commits. (7) DUPLICATE PROVED BEFORE REMOVAL, and the proof is STRICTLY STRONGER than .8a2's: .8a2 closed with "src/ was NOT in the coverage set, so even those are over-counted", which left the delete decision resting on a bound the measurement never took. Fixed not by curating a longer list — the next omission would be as invisible as this one — but by asking the tree: scripts/changes_recoverability_probe.py now scores against EVERY tracked file (git ls-files as authority, excluding CHANGES.md, docs/archive/ and the instrument itself, all three the same circularity at different distances). Residue 918 → 582 of 5,958 pre-era words (15.4 % → 9.8 %), and it DECOMPOSES WITH NOTHING LEFT OVER: 130 hex tokens of which 128 (98.5 %) RESOLVE to commits in this repository — i.e. pointers INTO git, uncovered only because a commit message does not quote its own hash — plus 79 of the file's own entry-slug numbers, ~100 bare counts and dead scratch-bank names (boot1…boot16, already classified gone in docs/evidence/INVENTORY.md §1), and 219 ordinary English words (cash, clue, fiction, idle, knot, meeting, talking). BOUNDED SALVAGE: all 15 of .8a2's identifiers checked against src/; ALL have live homes and ZERO KM cards were needed — the three that looked homeless were UndefinedDriveRoot (src/ir/validate.rs, live error variant), MuxArmsRange (src/config.rs), hookEventName (.claude/settings.json, tracked). THEN git rm CHANGES.md. (5) SURFACES UPDATED: COMMIT.md (mandate replaced by a routing table), TOOLBOX.md Part 2 (LIVE-DOC EVIDENCE box merged into TASK-TREE OWNERSHIP), README.md (nav row → docs/archive/, history row → git log, doctrine-id fence), SESSION_BOOTSTRAP.md Tier 3 (CHANGES.md row → git log, archive explicitly EXCLUDED from bootstrap reads per archive_terminal contract), docs/TASK_TREE.md ×3, README_POLICY.md (dead link removed; the exemption kept as a caution), DOCTRINE_ENFORCEMENT.md §3/§6/§8/§9/§10, book/src/architecture.md, CODEBASE_ANALYSIS.md, docs/knowledge/doctrine-enforcement.md, and the stale file lists inside check_memory_architecture.sh, check_no_boot_volume_refs.sh, check_evidence_citations.sh. DELIBERATELY NOT EDITED: MEMORY_ARCHITECTURE.md §3's neutral CHANGELOG parenthetical and docs/TASK_TREE_README.md's adopter file list — both are project-NEUTRAL templates (the latter already lists ROADMAP_STATUS.md and LIVE_ACHIEVEMENT_STATUS.md, files ANVIL has never had), and writing one project's local decision into a neutral body is the fork the containment doctrine's own adoption section forbids. TWO DOCTRINES RETIRED: CHANGES-ENTRY-PLACEMENT (subject gone; its own anti-vacuity floor already failed on an untracked CHANGES.md, so deletion honours that design) and CODE-CHANGE-EVIDENCE (last assertion gone, 0051 having removed the MEMORY.md leg) — the evidence requirement COLLAPSES onto the task leaf, not away, since §6 already located the measured result there and TASK-TREE-OWNERSHIP already gates it co-staged. ONE REGISTERED: ARCHIVE-RETRIEVAL (scripts/verify_changes_archive.sh) — registry 11 → 10. (6) THE DECLARED EXECUTABLE ACTUALLY RAN: it re-derives 49,640 / 2,691,675 / 8568c8c6… from git show, and is NEGATIVE-CONTROLLED FOUR WAYS via scripts/negative_control.sh — corrupt digest ⇒ FIRES, broken locator ⇒ FIRES, unrelated prose edit ⇒ SILENT, and §9's acceptance test DELETE THE SUBJECT AND RE-RUN ⇒ FIRES on the count floor (exit 1 with no descriptor, exit 0 restored). The probe SURVIVES ITS SUBJECT: --rev reads the content from the descriptor's locator, taking that locator from the descriptor rather than carrying a copy. (8) ATOMIC: one commit. OBSERVED, and only what was observed: bash scripts/check_doctrines.sh green on all 10; cargo check --all-targets clean; cargo fmt --all --check clean; mdbook build clean; both repaired KM reverify commands re-run successfully. A full cargo test was STARTED but had not returned when this leaf committed, and was deliberately NOT claimed at commit time — decision 0003 does not require it for a workflow/doc leaf, this leaf stages no src/, tests/ or examples/ file, and DOCTRINE_ENFORCEMENT.md §6.1 makes an unobserved green the self-tick a box must never be. BACKFILLED AFTER THE FACT, and the backfill is worth reading: the first run was invoked as `... -- cargo test 2>&1 | tail -25`, which reported exit 0 — TAIL's exit status, not cargo's — and truncated the evidence to 1,216 B holding 3 of 17 `test result:` lines, hiding tests/snapshots.rs among the 14 it dropped. That is verbatim the gotcha in the [[gated-workflow-shell-gotchas]] card, hit minutes after reading it, which is a live datum for UNGATED-PRACTICE-AUDIT: the card is E1 discovery with no gate behind it. RE-RUN the way the card prescribes — redirect to a file, capture the status, never pipe: REAL_EXIT=0, 90,956 B of log, 17 binaries, 1,087 passed / 0 failed / 0 FAILED / 0 panicked, tests/snapshots.rs among them. So DUT byte-identical is now EARNED by the insta oracle rather than argued from "no src/ touched".`
  Commit: `this commit`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.13`
  Status: `pending`
  Goal: `MEMORY.md — its LINE cap is now vestigial and its byte headroom is thinning. Both were surfaced 2026-08-08 and are registered here rather than left as observations, per 0041 §(f).`
  Acceptance: `ENLARGED AT .4a, 2026-08-08, AND THE ENLARGEMENT IS THE USUAL SHAPE: this leaf was written as a fact about MEMORY.md, and the vestigial-line-axis arithmetic is a property of EVERY cap pair this project sets. README.md measures 67.3 B/line against its pair's implied 49.2, so its 12,288 B cap binds at 182.5 lines and the 250-line cap is unreachable across README.md's entire observed density band (57-118 B/line). So item (1) below now owns BOTH §10 cells — README-GROWTH's "Why both caps: they catch different bloat" is wrong in the same way MEMORY-ARCH's "Why two axes" is — and the correction must state, for each, which axis binds. The non-licence is unchanged and now applies twice: this is NOT a reason to lower either line cap. .4a supplies the mechanical leg (live_doc_inventory.py --axis-liveness) so the claim can be re-checked rather than re-argued. ORIGINAL TWO FACTS, MEASURED 2026-08-08. (1) THE LINE AXIS CAN NO LONGER FIRE: MEMORY.md sits at 176 B/line against README.md's 67, so 50 lines at that density is 8,818 B — 1.43x the 6,144 B cap. The byte cap always binds first, which makes DOCTRINE_ENFORCEMENT.md §10's MEMORY-ARCH cell WRONG where it presents both axes as load-bearing ("Why two axes"). That cell is the mirror image of the defect 0040 diagnosed — there, lines bound perfectly while bytes went x16.6 unmeasured; here the inversion is unrecorded. Correct the claim, and state which axis binds. This is NOT a licence to lower the line cap to make it bite again: fitting a cap to current size is what 0036 §(c) and 0040 §(c) both refused. (2) HEADROOM IS THINNING, NOT STABLE: 909 B at 0050, 853 B before this session's edits, 657 B (10.7%) after them. A fail-closed cap on a shrinking margin is how the remedy-versus-remedy-prescribed substitution happened once already, and MEMORY-ARCH's own hint says MOVE CONTENT DOWN, DO NOT TRIM PROSE. Route something down deliberately, now, rather than under cap pressure later — the candidates are line 26's pointer list and line 27's kept lane invariant, and choosing between them needs this tree's classification (.2) rather than a freelance trim.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8-superseded-goal`
  Status: `superseded`
  Goal: `CHANGES.md — audit for rolling_ledger, archival replacement, or retirement in favour of git and task history.`
  Acceptance: `Decide by measurement, not preference. Retirement is genuinely open: 632 of 709 entries carry a Landed as: hash and 459 name a leaf id, so "git log already holds this" is TESTABLE — test it rather than assert it, and measure what is lost for the entries that carry neither. If it survives as a rolling ledger, declare the seal boundary, immutable segments, bounded index and the archive transition BEFORE aggregate growth becomes unbounded. Landed entries are immutable (0038) and history is never rewritten (0031), so any partition preserves record order and identity byte for byte.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.9`
  Status: `pending`
  Goal: `DEVELOPMENT_NOTES.md — audit for partitioning, decision-record routing, or frozen_legacy.`
  Acceptance: `Measure the overlap with docs/decisions/ first: this file and layer C hold the same KIND of content, and the doctrine requires a duplicate PROVED before removal, never assumed. Then choose partitioning, routing new rationale to layer C, or freezing the existing record with a write prohibition. A frozen surface cannot accept new content or act as an overflow destination.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10`
  Status: `pending`
  Goal: `docs/TASK_TREE.md and docs/tasks/*.md — a bounded current index plus sealed or partitioned history.`
  Acceptance: `The index is a MIXED surface by 0042, which measured 416 of 508 leaves (81.9%) re-stated from the tree files it indexes — so duplicate-proof-before-deletion applies directly and the row contract (one frontier, not a per-leaf journal) is the bound to restore. Its 39,591 B maximum line and its 296 KB total both breach the read path today. Task files are layer-B history and are not retro-edited (docs/TASK_TREE.md's own note), so closed trees seal rather than shrink.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.11`
  Status: `pending`
  Goal: `The mdBook and USER_GUIDE.md — classify, most likely maintained_reference.`
  Acceptance: `Product-sized prose where a fixed aggregate cap is dishonest because legitimate scope changes with the product. Requires auditable audience/role/rationale, stable semantic parts, a bounded COMPLETE mandatory index with its own limits, bounded navigation depth, per-part limits, and exact fresh authority for every aggregate change. The book already has SUMMARY.md gated against the chapter set by ENUMERATION-PARITY and its links gated by BOOK-LINK-TARGETS — reuse those rather than adding a second mechanism. Classification never waives existing debt: semantic partition and complete navigation land first.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.12`
  Status: `pending`
  Goal: `Re-audit: close the routing defect and prove no bounded surface routes into an uncontained neighbour.`
  Acceptance: `MEMORY-ARCH's routing hint (and every other enforcer hint that names a destination) points only at surfaces this program has contained. Lower limits to the retained steady-state surface rather than preserving legacy headroom. Re-run the full census and diff it against .3's baseline.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b` | `pending` | **Next.** Apply `.4a`'s settled method and land the numbers. Three inherited constraints: the binding read ceiling is **60,609 B**, not 262,144 (`.3`); every cap pair must **state its implied density**, so a dead axis is visible when it is minted (`.4a`); and the **class decides the kind of limit**, so a fixed aggregate cap lands only on `bounded_snapshot` and `0040`'s non-licenses hold by construction rather than by argument. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4a` | `done` | **Method settled and calibrated before 33 numbers were minted** — split on the **ratchet**: raising a ceiling needs a new reviewed record while lowering is free, so a wrong number is expensive by construction and cheap to prevent. **The finding: BOTH of ANVIL's hand-derived cap pairs have a VESTIGIAL line axis** (`README.md` 67.3 B/line against an implied 49.2; `MEMORY.md` 194.5 against 122.9), so `.13`'s single-surface observation is a property of **every** pair and `DOCTRINE_ENFORCEMENT.md` §10 carries the two-live-axes claim in **both** cells. **Not a licence to lower a line cap.** `--axis-liveness` makes it mechanical, reading each cap from the script that enforces it. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.3` | `done` | **Five axes measured — and the acceptance criterion modelled one read ceiling where there are two.** `docs/TASK_TREE.md` refused outright at **318,169 B** (third observation, and it has *grown* 296.3 → 310.7 KiB across them); this tree's own file returned a **partial view at 74,746 B**, 3.5× *under* the byte ceiling, on a **token** cap that reports success. Modelling only the loud ceiling says **2 of 86** task trees are unreadable; the binding one says **16**. **2 read-path breaches**, the predicate a **join** (mandatory-in-full ∧ not-readable) with the obligation derived from `SESSION_BOOTSTRAP.md`'s own tiers — including its **table-less Tier 2**, which a table-only parser would have skipped and with it the binding case. Controlled **seven** ways; the ceiling sweep is rung R1. [[a-capacity-ceiling-is-rarely-one-number]]. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.2` | `done` | **35 surfaces classified in data, and the set handed to this leaf was two short.** `.1`'s `residual 0` was sound over tracked `*.md` — and `.cursorrules` / `.windsurfrules` are live documents with no extension, so the universe was wrong rather than the extractor ([[a-clean-residual-only-covers-its-own-universe]], now a second instance after `0055`). Repaired **by derivation** from `check_memory_architecture.sh`'s own `BOOTSTRAP_FILES`. `docs/live-doc-registry.json` carries lifecycle + canonical source + the information **role**; limits are **absent by declaration**, not by omission. Three classifications reject the obvious answer with the reason recorded in the data (`ROADMAP.md`, `CODEBASE_ANALYSIS.md`, `docs/TASK_TREE.md`), and two classes are **declared unused with reasons**. Joined mechanically by `--classify`, negative-controlled **five ways**. |
| 3 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.5` | `pending` | Pin the debt before any migration moves a byte. `.3` names the two surfaces that enter it on the read-path axis alone. |
| 5 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6b` | `pending` | Registry + checker, once the data they encode is real. The `ARCHIVE-RETRIEVAL` boundary is **settled at `.6a`**: this leaf's registry **names** it and does **not** re-implement it. |
| 6 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.7` | `pending` | Register in every layer; prove it fires. |
| 7+ | `.9` – `.12` | `pending` | Per-surface migrations, each atomic per the transition protocol. |
| 8 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.13` | `pending` | **`MEMORY.md`'s line cap is vestigial and its headroom is thinning** — surfaced `2026-08-08`, registered rather than noted, per `0041` §(f). |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6a` | `done` | **`ARCHIVE-RETRIEVAL` is permanent** — `.6b` composes with it, never absorbs it. The count floor decides: absorbed, it would become a declaration the author controls. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b` | `done` | **`CHANGES.md` DELETED** — 2,691,675 B / 718 entries out of the tree, retained under a written contract at `docs/archive/changes-md.md` and re-proved every commit by `ARCHIVE-RETRIEVAL`. Registry **11 → 10**. Salvage yielded **zero** KM cards. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8a2` | `done` | **Reversed `.8a`.** Against **every** durable layer, **918 of 5,958** pre-era words are uncovered — 356 numeric, 295 ordinary English, ~15 identifiers that live in `src/`. **Nothing irreplaceable.** Figure tightened to **582** at `.8b`. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8a` | `superseded` | **`CHANGES.md` is NOT a duplicate** — 1 of 715 entries fully recoverable, **37.1 %** of content words exist only there. Retirement proceeds as a **seal**, not a deletion. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.1` | `done` | Inventory derived, not listed. **32 surfaces, residual 0, 843 nav + 22 overflow edges** — and the overflow finding grew from `.0`'s 4-of-4 to **10 of 10 uncapped**. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.0` | `done` | Registered `2026-08-08` on an owner directive. |

## Decisions

- `2026-08-08` (`.3`): **The read path is a JOIN, not a size threshold, and stating it that way
  is what keeps `.3` out of `.4`'s job.** `KNOWLEDGE_MAP.md` is 833,887 B and is reached by
  lookup, so its whole-file size is the wrong question; `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md`
  is 74,746 B and must be read in full, so it is a failure. The predicate is therefore
  **mandatory-in-full ∧ not-readable-in-one-read**, and the *obligation* half is derived from
  `SESSION_BOOTSTRAP.md`'s own tiers rather than inferred from size. A pure size threshold here
  would have pre-empted `.4` — deriving a limit is exactly what that leaf owns.
- `2026-08-08` (`.3`): **There are two read ceilings and the acceptance criterion named only
  one.** The loud one refuses and prints its own limit (262,144 B); the quiet one truncates,
  reports success, and binds **4.3× tighter** (25,000 tokens ≈ 60,609 B here). Both were
  *observed while executing this leaf*, not predicted. They are declared **separately and never
  summed**: the byte figure is exact, the token figure is extrapolated from a **single**
  truncation, and collapsing them would launder a measured number together with an estimated
  one. Both are **parameters** (`--read-limit`, `--truncate-limit`) — which also makes the
  calibration a rung-R1 control with no mutation to mis-apply.
- `2026-08-08` (`.3`): **Tier 2 has no table, and a table-only parser would have lost the
  binding case.** Its item 1 states one unconditional in-full read — *"open its owning
  `docs/tasks/<TREE>.md` in full"* — so `docs/tasks/` is mandatory, not optional `subject`. The
  predicate admits **placeholder-bearing** path tokens only (`<TREE>` = "one member chosen per
  leaf"), deliberately narrow: item 2 also says *"in full"* while naming `CODEBASE_ANALYSIS.md`,
  where the phrase attaches to the **source** and the file is explicitly *"the map, never the
  substitute"*. A per-item lexical tag would have mis-promoted it. `0054` measured what a
  lexical predicate over prose is worth, so this is an **instrument's classification, never a
  gate's verdict**.
- `2026-08-08` (`.3`): **No census JSON is committed, and `.12`'s baseline is this record plus
  the script.** A committed dump of a derived measurement is derivable ∧ growth-coupled ∧
  silent — [`0033`](../decisions/0033-shadow-enumeration-classification.md)'s shadow — and
  `.1`'s header already binds every consumer to read the derivation rather than a copy of it.
  `docs/live-doc-registry.json` stays limit-free for the same reason it did at `.2`: a
  measurement is not a limit, and `.4`/`.5` own those fields.
- `2026-08-08` (`.2`): **The universe was corrected before anything was classified, and the
  correction is derived rather than hand-widened.** `.1`'s residual was proved over tracked
  `*.md`; the doctrine says *every live document*, and two bootstrap pointers carry no
  extension. The inventory now reads the bootstrap set out of the check that enforces it, so
  the set widens itself and no hand-list appears ([`0033`](../decisions/0033-shadow-enumeration-classification.md)).
  Scripts, hooks and `.gitignore` are stated **out** of scope rather than silently omitted.
- `2026-08-08` (`.2`): **The classification is DATA, and it is the seed of `.6b`'s registry
  rather than a second registry.** A table in this file would be re-typed into the registry
  later, which is the shadow `0033` repairs by deletion. `docs/live-doc-registry.json`
  therefore ships schema-versioned from the start, and declares in its own header that the
  absence of limits means **unmeasured**, never **compliant**.
- `2026-08-08` (`.2`): **Three surfaces are classified against the obvious answer, each with
  the rejected alternative recorded in the data.** `ROADMAP.md` is `partitioned_canonical`
  because `bounded_snapshot` forbids embedded chronology while the neutral body says closure
  facts belong in current roadmaps. `CODEBASE_ANALYSIS.md` is `maintained_reference` because
  calling a hand-authored file a `generated_projection` promises a freshness proof nothing
  can supply — [`0039`](../decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md)
  measured 9 of 13 of its claims stale. `docs/TASK_TREE.md` is `bounded_snapshot` **at
  316 KB**, because the class follows the role and the size is the row contract being
  violated — which is what `.5`'s debt and `.10`'s migration are for.
- `2026-08-08` (`.2`): **Two classes are declared UNUSED with reasons, in the data.** A class
  set applied by silence is decorative. `frozen_legacy` is the sharp one: it requires an exact
  write prohibition, and `DEVELOPMENT_NOTES.md` — the surface a reader would expect there —
  was appended to in this very commit, so declaring it frozen would be false today. `.9` may
  yet freeze it; `.2` records the role it **has**.
- `2026-08-08` (`.6a`): **`ARCHIVE-RETRIEVAL` is a permanent doctrine; `.6b` names it rather than
  absorbing it.** `.8b` had registered it as *"absorbable later"* and left the boundary to whoever
  built the checker — which is a design question answered by the code that answers it. Settled
  ahead of the build, on the doctrines' own tests. **The count floor is decisive**: standalone it
  is a fact about the filesystem, absorbed it becomes a declaration the author controls, and a
  check whose subject can be deleted by editing the check's own input is the self-authorizing
  shape this doctrine forbids everywhere else. The `feedback_full_factorization` appeal in `.8b`
  was a **misapplication** — §10's test is *does an existing doctrine own the subject*, and no
  containment-registry check owns git-object reachability. Full reasoning in
  [`0053`](../decisions/0053-changes-md-retirement.md)'s amendment.

- `2026-08-08` (registration): **The neutral body is copied verbatim and proved so, rather than
  paraphrased.** A doctrine restated in local words is a fork that will drift from its own template
  silently — the failure `0033` classifies. The SHA-256 equality is recorded as evidence so a later
  session can re-check the copy in one command.
- `2026-08-08` (registration): **Nothing is classified at registration.** The owner named five
  surfaces and their likely classes; those are recorded as **questions for `.2`**, with the likely
  answer attached, and not as decisions. `MEMORY.md` is the sole exception because
  [`0051`](../decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) already
  classified it *after* measuring it.
- `2026-08-08` (registration): **`0040` is subsumed, not revoked**, and its non-licenses bind every
  cap this tree sets. Registering a superior standard is not a licence to re-open the settled numbers
  underneath it.

## Open Questions

- ~~Does `CHANGES.md` survive at all?~~ **Answered at `.8b`: it does not.** Deleted, retained under
  the contract at [`docs/archive/changes-md.md`](../archive/changes-md.md), decision
  [`0053`](../decisions/0053-changes-md-retirement.md).
- Is `DEVELOPMENT_NOTES.md` distinguishable from `docs/decisions/` by content, or only by age? `.9`
  measures the overlap before choosing.
- Serialization format for the registry — the doctrine requires data-only and self-bounded, not a
  specific encoding. ANVIL already ships JSON-shaped artifacts and shell checks; `.6` picks the form
  that its checker can validate fail-closed without adding a dependency.
- ~~Do `docs/knowledge/*.md` form a `partitioned_canonical` collection with `KNOWLEDGE_MAP.md` as
  its `generated_projection`?~~ **Answered at `.2`: yes, and on the class's own defining test
  rather than on shape.** The map holds **no unique fact** — it can be deleted and rebuilt from
  the cards, a card cannot be rebuilt from the map — so the cards are canonical and the map is
  the projection, never the reverse. Recorded in `docs/live-doc-registry.json`.
- **New (`.2`) — is `DEVELOPMENT_NOTES.md`'s `rolling_ledger` class a prediction of `.9`'s
  answer?** No, and the distinction is deliberate: `.2` records the role the surface **has**
  (ordered appends with historical value), which is what carries the containment obligations
  `.9` must then discharge **or replace**. `frozen_legacy` would have been false on the day it
  was written. If `.9` freezes it, the class changes and the registry records the change.

## Blockers

- None. **`.8b`'s reachability precondition was resolved `2026-08-08`**: deleting `CHANGES.md` leaves
  the git version object as the only retention, and the doctrine requires that object to carry *"an
  explicit reachability/backup guarantee"* — unwritable while every object sat on one machine. The
  owner granted an **exceptional** push at 195 unpushed against a 200-commit cadence
  ([`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(d.1)); the cadence
  itself is unchanged.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-08` | `.4a` | `Method settled BEFORE application, split on the ratchet: raising a ceiling needs a new reviewed record while lowering is free, so a wrong number among 33 is expensive by construction. THE METHOD, generalized from the only two instances ANVIL has (0036 §(c), 0040 §(c)): contract -> legitimate content -> demonstrated-achievable density -> a boundary set BELOW any illustrative figure -> derivation stated beside the number. Both instances honoured step 2 against real pressure — README.md was 1,771 lines when capped at 250, MEMORY.md 20,311 B when capped at 6,144. THE FINDING, MEASURED OVER THE COMPLETE SET OF TWO PAIRS: a cap pair implies a density (bytes_cap / lines_cap) and only the axis whose implied density crosses the surface achievable band can bind. README.md 67.3 B/line vs implied 49.2, byte cap binds at 182.5 lines against a 250-line cap; MEMORY.md 194.5 vs implied 122.9, binds at 31.6 against 50. BOTH LINE AXES VESTIGIAL. README.md observed band is 57-118 B/line (0036 §(c)) whose FLOOR is above 49.2, so the axis is unreachable across the whole band, not merely today. .13 recorded this as a fact about MEMORY.md and is ENLARGED to own both DOCTRINE_ENFORCEMENT.md §10 cells rather than duplicated. NOT a licence to lower a line cap — 0036 §(c) and 0040 §(c) both refused fitting a cap to current size, and a dead axis costs nothing and revives if density falls; the rule is about DECLARATION. 0040 NON-LICENSE COLLISION RESOLVED BY CLASS, not by exception: 0052 requires every surface to declare limits while 0040 §1/§2 forbid capping class-A and B2 surfaces — and the doctrine own answer is that the class decides the KIND, so maintained_reference never gets a fixed aggregate cap (per-part + bounded complete index + exact per-change authority), rolling_ledger gets a bounded current window, partitioned_canonical gets per-part/file-count/aggregate, and a fixed cap lands only on bounded_snapshot where both existing caps already sit. MECHANICAL LEG: live_doc_inventory.py --axis-liveness, values READ from the enforcing script never copied; subject mapping authoritative not shadow (no set enumerates which check caps which surface, so 0033 test (1) fails). CONTROLLED 2 WAYS, both landed: BYTE_CAP 12288 -> 40000 in check_readme_growth.sh flips README.md to live (594.2 ln) and the dead count 2 -> 1, proving values are read not hardcoded; LINE_CAP renamed fires the floor. DEFECT FOUND AND ROUTED, NOT PATCHED MID-SLICE: negative_control.sh restore reported "verified byte-identical to the backup" while dropping the executable bit (100755 -> 100644) — narrowly true on bytes, materially incomplete on mode. The driver META-CHECK CAUGHT IT (META-FAIL: registered check not executable), so defense in depth held and nothing landed; it gets its own tree per the pivot rule. Re-confirmed live TWICE: negative_control.sh slurps with perl -0777 so a ^-anchored expression returns exit 9, minutes after that gotcha was written into TOOLBOX.md §6. bash scripts/check_doctrines.sh 10/10 PASS.` | `.4a done — method settled; both cap pairs have a dead line axis` (docs + instrument; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.3` | `scripts/live_doc_inventory.py --census over 35 surfaces: 290 files / 95,945 lines / 8,862,652 B, worst content line 39,591 B. READ PATH, and the acceptance criterion modelled ONE ceiling where TWO were observed executing this leaf: hard refusal at 262,144 B (docs/TASK_TREE.md, 318,169 B — third observation, grown from 296.3 KiB at .0 to 310.7 KiB here) and SILENT TRUNCATION at a 25,000-token cap ≈ 60,609 B (this tree own file, 74,746 B, PARTIAL view at 3.5x UNDER the byte ceiling). Cost of modelling only the loud one: 2 of 86 task trees unreadable vs 16. Verdict: 5 REFUSED, 5 TRUNCATED-not-refused, 11 UNREACHABLE from README.md, 2 READ-PATH BREACHES (docs/TASK_TREE.md tier1; docs/tasks/ tier2_full, 16 of 86 over the truncation ceiling). Predicate is a JOIN (mandatory-in-full AND not-readable), obligation DERIVED from SESSION_BOOTSTRAP.md tiers (tier1=7, tier3=7) plus its TABLE-LESS Tier 2 via placeholder-bearing tokens, which a table-only parser would have skipped along with the binding case. CODEBASE_ANALYSIS.md refused at 292,580 B is deliberately NOT a breach — the contract calls it the map, never the substitute — and the judgement is recorded rather than hidden. Determinism: two --census --json runs byte-identical, SHA-256 65de515b5637147c…. Floored 4 ways (no Tier-1 section, 0 tier1, 0 tier2_full, 0 reach), all proved to fire; 5 unmatched tier tokens PRINTED, not dropped. CONTROLLED 7 WAYS: rung-R1 ceiling sweep 0/2/8 breaches with the 8 exactly the mandatory-in-full set; 4 landed mutations via scripts/negative_control.sh (Tier-1 heading FIRES, Tier-2 in full phrase FIRES, README links neutered FIRES on the reach floor, §9 delete-the-subject 2 to 1 with the orphan REPORTED, restored to 2); 2 SILENT controls that had to be made LENGTH-PRESERVING after the first attempt moved the census by shortening a measured file — a byte-reporting instrument fires on any byte change by construction, §7 saturation in a second guise. Also recorded: negative_control.sh slurps with perl -0777, so ^ does not anchor per line and a correct-looking pattern returned exit 9, THE EXPERIMENT DID NOT RUN. bash scripts/check_doctrines.sh 10/10 PASS; knowledge-map regenerated and in sync.` | `.3 done — five axes measured, and the read ceiling was two ceilings` (docs + instrument; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.2` | `THE UNIVERSE WAS CORRECTED BEFORE ANYTHING WAS CLASSIFIED. .1 proved residual 0 over tracked *.md and the proof was sound over that set; the doctrine's checklist says INVENTORY EVERY LIVE DOCUMENT, and .cursorrules / .windsurfrules are tracked prose with no extension — so the residual read 0 with two live documents missing. Second instrument, second author, same failure as 0055 §(a): a clean residual proves an extractor covered ITS universe, never that the universe was right; neither a count floor nor a residual can catch it, because the universe is chosen before both run. Carded as [[a-clean-residual-only-covers-its-own-universe]]. REPAIRED BY DERIVATION: the bootstrap set is read out of scripts/check_memory_architecture.sh's BOOTSTRAP_FILES array (the list MEMORY-ARCH enforces), so it widens itself; scripts, hooks and .gitignore are stated out of scope rather than silently dropped. BASELINE CONTROL (0047 R1, git show — no match step): pre-repair 287 *.md / 33 surfaces / residual 0 / 0 rows for the two pointers; post-repair 289 live docs / 35 surfaces / residual 0 / both present. THE CONTROL RAN VACUOUSLY FIRST AND IT IS RECORDED: from .cache/scratch/ the copied baseline printed 0 surfaces / 0 bytes because it resolves ROOT from its own __file__ — the same defect UNGATED-PRACTICE-AUDIT.4 found in commit_slice.sh — which would have read as a dramatic repair rather than as an experiment that did not run. CLASSIFICATION: docs/live-doc-registry.json, 35 records — 14 maintained_reference, 13 bounded_snapshot, 5 partitioned_canonical, 1 rolling_ledger, 1 generated_projection, 1 archive_terminal — each carrying the information ROLE that produced it, never a line count. Limits/milestones/debt DELIBERATELY ABSENT and declared so in the file: a record with no limit is UNMEASURED, not COMPLIANT. Seed of .6b's registry, not a second one. Two classes declared unused WITH REASONS (external_terminal, frozen_legacy — the latter false today because DEVELOPMENT_NOTES.md was appended to in this commit). Three classifications reject the obvious answer with the rejected alternative recorded in the data: ROADMAP.md partitioned_canonical (bounded_snapshot forbids the chronology the neutral body says roadmaps legitimately keep), CODEBASE_ANALYSIS.md maintained_reference (generated_projection would promise a freshness proof nothing supplies — 0039 measured 9 of 13 claims stale), docs/TASK_TREE.md bounded_snapshot at 316,151 B (the class follows the ROLE; the size is the 0042 row contract being violated, which .5 and .10 own). Open question answered: docs/knowledge/ is partitioned_canonical with KNOWLEDGE_MAP.md as its generated_projection. .6a's instruction discharged where it belongs — the archive_terminal record NAMES ARCHIVE-RETRIEVAL and does not re-implement it. MECHANICAL JOIN: live_doc_inventory.py --classify, both residuals, duplicates, non-doctrine lifecycles, missing fields, unexplained unused classes. NEGATIVE-CONTROLLED FIVE WAYS with every mutation proved to have landed (scripts/negative_control.sh refuses a zero-count substitution): bad lifecycle FIRES, emptied owner FIRES, record repointed at a nonexistent path FIRES on both legs, reworded role SILENT, registry moved away FIRES (carried by mv). bash scripts/check_doctrines.sh 10/10 PASS. Docs + one instrument mode; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.` | `.2 done — 35 surfaces classified in data, and the set handed to the leaf was two short` (docs + instrument; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.6a` | `Design decision, taken BEFORE .6b is built rather than discovered inside it. ARCHIVE-RETRIEVAL is NOT absorbed by the containment checker: .6b's registry names it as docs/archive/'s retrieval control (the doctrine's own "generation or retrieval checks" field) and must not re-implement digest verification. Decisive reason is the COUNT FLOOR — standalone it asserts a filesystem fact (docs/archive/ non-empty), absorbed it would assert a registry declaration the author controls, so deleting the record would silently delete the assertion: the self-authorizing shape this doctrine forbids elsewhere and the §9 vacuity failure the floor exists to prevent. Three supporting reasons: .8b MISAPPLIED feedback_full_factorization (§10's real test is "does an existing doctrine own the subject", and nothing in .6b's set owns git-object reachability — cf. MEMORY.md's byte cap living INSIDE MEMORY-ARCH vs TABLE-RENDER-FIDELITY registering standalone); different §3 archetype (conformance vs oracle, one exit code for two kinds of truth); and composition is what the standard prescribes. Recorded in THREE places the next author cannot miss: 0053's amendment, DOCTRINE_ENFORCEMENT.md §10's row, and the check script header. Honest limit stated: if .6b re-implements digest verification, that is the duplicate to delete. bash scripts/check_doctrines.sh green on all 10; ENUMERATION-PARITY exact at 10 across all five doctrine-id sites.` | `.6a done — boundary settled` (docs-only; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.8b` | `Eight-step transition in one commit. Identity at 614ad7e: 718 entries / 49,640 lines / 2,691,675 B / SHA-256 8568c8c65c1071d7… / blob 912ff9a9…, range 2026-04-15…2026-08-08 over 838 commits. Duplicate proof STRENGTHENED past .8a2: coverage set widened from six curated layers to EVERY tracked file (git ls-files as authority; CHANGES.md, docs/archive/ and the instrument excluded as the same circularity at three distances), residue 918 → 582 of 5,958 pre-era words. Residue fully decomposed: 130 hex tokens with 128 (98.5 %) RESOLVING to commits here — pointers into git, not content — plus 79 entry-slug numbers, ~100 bare counts and dead scratch banks, 219 ordinary English words. Salvage: all 15 of .8a2's identifiers have live homes (UndefinedDriveRoot → src/ir/validate.rs; MuxArmsRange → src/config.rs; hookEventName → .claude/settings.json) ⇒ ZERO KM cards. git rm CHANGES.md. Doctrines 11 → 10: CHANGES-ENTRY-PLACEMENT and CODE-CHANGE-EVIDENCE retired, ARCHIVE-RETRIEVAL registered. scripts/verify_changes_archive.sh RAN and re-derived the declared identity from git show; negative-controlled 4 ways (corrupt digest ⇒ fires, broken locator ⇒ fires, unrelated prose ⇒ silent, §9 delete-the-subject ⇒ fires on the count floor). Probe survives deletion via --rev off the descriptor's locator. bash scripts/check_doctrines.sh green on all 10; cargo check --all-targets and cargo fmt --all --check clean; mdbook build clean. Full cargo test not claimed at commit time (started, not returned; not required for a workflow/doc leaf by decision 0003 — an unobserved green is a self-tick); BACKFILLED post-commit after re-running it correctly: REAL_EXIT=0, 17 binaries, 1,087 passed / 0 failed, tests/snapshots.rs included. The first invocation piped to tail, so its "exit 0" was tail's and 14 of 17 result lines were truncated away — [[gated-workflow-shell-gotchas]], hit minutes after reading it.` | `.8b done — CHANGES.md deleted` (workflow tooling + docs; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.8a2` | `Bucketed .8a's residue: both-sources-resolved 11.5%, neither-resolved 100% by construction over 162 entries (26,051 words) whose date-slug headings the matcher ignored — so 37.1% measured the matcher. Era split at the recorded 2026-05-17 doctrine date: task-tree era 12.9%, pre-era 91.2%, 75% of all residue pre-era. Durable layers postdate that era (ADR 2026-06-04, KM 2026-06-05 vs first commit 2026-04-15), so coverage was measured not assumed: cumulatively against commits + DEVELOPMENT_NOTES.md + book + ADRs + KM + task files, 918 of 5,958 pre-era words (15.4%) uncovered = 356 numeric + 295 ordinary English + ~15 code identifiers, with src/ NOT in the coverage set so identifiers are over-counted. bash scripts/check_doctrines.sh green on all 11.` | `.8a2 done — .8b re-scoped to DELETE` (workflow tooling + docs; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.8a` | `scripts/changes_recoverability_probe.py over all 715 CHANGES.md entries at b7bac03: 1 fully recoverable (0.1%); 55,528 of 149,512 content words (37.1%) present ONLY in CHANGES.md. 325 of 715 (45.5%) name a git-resolvable hex hash — against 638 entries carrying a Landed as: LINE, so the documented 632-of-709 counted lines not hashes; 1 hash (cf3dc3c1...) resolves nowhere in this repository. 477 (66.7%) name a task-tree leaf. Word-multiset residue against commit message + owning task file, word-level because the sources legitimately rephrase. CLAIM REFUTED: retirement proceeds as archive_terminal seal, not deletion.` | `.8a done` (workflow tooling + docs; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.1` | `scripts/live_doc_inventory.py at d0426bd: 282 tracked *.md = 11,106,985 B, 32 surfaces (27 singleton + 5 collection), RESIDUAL 0 by the every-file-is-exactly-one-surface identity. 843 reader-navigation + 22 author-overflow edges, the two kinds separated per the doctrine. Determinism: two --json runs byte-identical, SHA-256 b69f2e7913effb12... Overflow destinations of the two size gates: 10 distinct live documents, 0 capped, 8,683,015 B; the two capped surfaces total 16,115 B — a 539x ratio. Two cap constants exist in the whole repository (grep over scripts/*.sh), and neither governs any destination either gate names. bash scripts/check_doctrines.sh green on all 11.` | `.1 done` (workflow tooling + docs; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.0` | `Neutral body SHA-256 equality proved over the post-fence region: donor 16,673 B 6c4e8a51dcd735dd == ANVIL 16,673 B 6c4e8a51dcd735dd (VERBATIM). Local-adoption note proved replaced and donor-residue-scanned clean across 12 tokens. Registration census at 47ac5ce: 279 tracked *.md, 11,035,621 B, 2 capped (README.md, MEMORY.md) — the two smallest. Routing-hint defect read directly from scripts/check_memory_architecture.sh: 4 of 4 hint destinations uncapped. Read-path failure OBSERVED this session: docs/TASK_TREE.md at 296.3 KB refused by a 256 KB file-read limit, worst line 39,591 B. README.md after its one navigation row: within both caps. bash scripts/check_doctrines.sh green on all 11.` | `.0 registered` (docs-only; DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.4a` | `this commit` — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4a — both cap pairs have a dead axis` | Splits `.4`. Docs + one instrument mode; no `src/` ⇒ DUT byte-identical. Adds `live_doc_inventory.py --axis-liveness`, amends [`0040`](../decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) with §(h) the five-step method, §(i) the implied-density rule, §(j) the by-class resolution of its own non-licenses; enlarges `.13` from one §10 cell to two. |
| `.3` | `this commit` — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.3 — the read ceiling was two ceilings` | Docs + one instrument mode; no `src/` ⇒ DUT byte-identical. Adds `live_doc_inventory.py --census` (the fifth axis, tier derivation, reachability, two declared ceilings), the fact card [[a-capacity-ceiling-is-rarely-one-number]], `TOOLBOX.md` §6 control-design notes and §10's census row. **No census JSON is committed** — the baseline is this record plus the script. |
| `.2` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.2 — a residual only covers its own universe` | Docs + one instrument mode; no `src/` ⇒ DUT byte-identical. Adds `docs/live-doc-registry.json` (35 records) and `live_doc_inventory.py --classify`; widens the inventory's universe to live documents by derivation; adds `TOOLBOX.md` §10 and the fact card [[a-clean-residual-only-covers-its-own-universe]]. |
| `.6a` | `this commit` — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6a — ARCHIVE-RETRIEVAL is not absorbed` | Splits `.6`. Amends `0053`; reverses `.8b`'s *absorbable later*. |
| `.8b` | `e0a71bd` — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b — retire and delete CHANGES.md` | Adds `docs/archive/`, `scripts/verify_changes_archive.sh`, decision `0053`. Removes `CHANGES.md`, `scripts/check_diagnosis_evidence.sh`, `scripts/check_changes_entry_placement.sh`. |
| `.8b` (verification backfill) | `75eb48d` — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b — backfill the observed cargo test` | Records the observed 1,087-pass run and how the first, piped attempt lied. |
| `.8b` (precondition) | `614ad7e` — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b — record the exceptional push` | Recorded `0041` §(d.1). Also the **archive locator**: the last commit containing `CHANGES.md`. |
| `.8a2` | `9fa9369` — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8a2 — correct .8a's figure` | Repairs the instrument, not only the record. |
| `.8a` | `ff3d512` — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8a — CHANGES.md is not a duplicate` | Adds `scripts/changes_recoverability_probe.py`. **Headline figure superseded by `.8a2`.** |
| `.1` | `b7bac03` — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.1 — derive the live-doc inventory` | Adds `scripts/live_doc_inventory.py`. `scripts/` is not code by the `docs/TASK_TREE.md` boundary. |
| `.0` (registration) | `d0426bd` — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.0 — adopt the containment doctrine` | Docs-only. `.0` is this repo's registration-commit convention, required because `.githooks/commit-msg` rejects a subject naming no leaf. |

## Changelog

- `2026-08-08` (`.4a`): **The method was calibrated before it was applied 33 times, and the calibration found something.** `.4` mints limits for 35 surfaces on up to 5 dimensions, and every one arrives with a **ratchet** — the doctrine makes raising a ceiling need a new reviewed record while lowering is free — so a wrong number is expensive by construction and cheap to prevent. That is the split trigger, not size.
  **The finding: both of ANVIL's hand-derived cap pairs have a dead axis.** A `(lines, bytes)` pair implies a density, and only the axis whose implied density crosses the surface's achievable band can ever fire. `README.md` runs **67.3 B/line** against an implied **49.2**, so its byte cap binds at **182.5 lines** and the 250-line cap is unreachable — and unreachable across its *whole* observed 57–118 B/line band, not merely today. `MEMORY.md` runs **194.5** against an implied **122.9**. `.13` had recorded this as a fact about `MEMORY.md`; it is a property of **every pair this project sets**, and `DOCTRINE_ENFORCEMENT.md` §10 makes the two-live-axes claim in **both** cells. `.13` is **enlarged rather than duplicated** — the same move `.1` made on `.0` and `.2` on `.1`.
  **It is not a licence to lower a line cap**, and saying so is load-bearing: fitting a cap to current size is precisely what `0036` §(c) and `0040` §(c) refused. A dead axis costs nothing and revives if density falls. The rule `.4b` inherits is about **declaration** — state a pair's implied density beside it, so a dead axis is visible when minted rather than found two months later — and `--axis-liveness` makes it re-checkable, reading each cap from the script that *enforces* it.
  **A collision that would have bitten `.4b` is resolved by class, not by exception.** `0052` requires every governed surface to declare limits; `0040` §1/§2 forbid capping class-A records and B2 surfaces. The doctrine's own answer is that the **class decides the kind of limit**: `maintained_reference` never gets a fixed aggregate cap, `rolling_ledger` gets a bounded *current window*, `partitioned_canonical` gets per-part/file-count/aggregate, and a fixed cap lands only on `bounded_snapshot` — where both existing caps already sit. `0040`'s non-licenses hold **by construction**.
  **And the control left a defect behind, which is recorded rather than quietly patched.** `scripts/negative_control.sh restore` reported *"verified byte-identical to the backup"* while silently dropping the executable bit — narrowly true on bytes, materially incomplete on mode, in the instrument built to stop exactly that kind of claim. The driver's meta-check **caught it** (`META-FAIL: registered check not executable`), so defense in depth held and nothing landed. It is routed to its own tree rather than fixed mid-slice, per the pivot rule.
- `2026-08-08` (`.3`): **Five axes measured — and the leaf's own acceptance criterion described
  one read ceiling where there are two.** It says *"a Tier-1 read that exceeds a 256 KB tool
  limit has already failed"*, which is true and is **not the binding constraint**. Both ceilings
  were hit *while executing this leaf*, not predicted:
  **`docs/TASK_TREE.md` was refused outright** at 318,169 B — the third such observation, and it
  has **grown across them** (296.3 KiB at `.0` → 310.7 KiB here), so the surface that opened this
  tree gained ~22 KB while the tree meant to contain it was being built. And
  **this tree's own file returned a partial view at 74,746 B** — 3.5× *under* the byte ceiling —
  because a **token** cap bound first. The loud ceiling refuses and names its own limit; the
  quiet one **reports success and paginates**, so it is invisible unless someone subtracts
  *"showing lines 1-320"* from *"465 total"*. **Modelling only the loud one says 2 of 86 task
  trees cannot be read in full; the one that binds says 16** — and the file this leaf was written
  from is among the 14 it missed.
  **The lesson is the shape, not the number**, and it is the third of a family: `.1` sampled one
  enforcer and reported the mechanism it was already looking at; `.2` globbed `*.md` and got a
  clean residual over the wrong universe; `.3` modelled the failure mode that announces itself.
  Each time the instrument was correct over what it was given, and each time what it was given
  had been fixed before any floor or residual could run.
  [[a-capacity-ceiling-is-rarely-one-number]], beside [[a-clean-residual-only-covers-its-own-universe]].
  **The axis is a join, deliberately** — `mandatory-in-full ∧ not-readable-in-one-read` — so 833 KB
  reached by grep stays silent and 75 KB read in full does not; a bare size threshold here would
  have pre-empted `.4`, whose whole job is deriving limits. The obligation half is **derived from
  `SESSION_BOOTSTRAP.md`'s own tiers**, and that included its **table-less Tier 2**: a
  table-only parser would have skipped the section that contains the binding case.
  **Verdict: 2 read-path breaches**, 5 surfaces refused whole-file, 5 truncated but not refused,
  11 unreachable from `README.md`. Controlled **seven** ways, the ceiling sweep among them as a
  rung-R1 control with no mutation to mis-apply — and the two *silent* controls had to be redone
  **length-preserving**, because a census that reports bytes fires on any byte change by
  construction. That, and `negative_control.sh`'s `perl -0777` slurp defeating a `^` anchor, are
  now in `TOOLBOX.md` §6 rather than left for the next author to rediscover.
- `2026-08-08` (`.2`): **35 surfaces classified — and the first thing the leaf found was that
  the set it was handed was two short.** `.1` proved `residual 0`, and that proof was sound
  *over tracked `*.md`*; the doctrine's checklist says *inventory every live **document***, and
  `.cursorrules` / `.windsurfrules` are tracked prose that simply carry no extension. **A clean
  residual proves an extractor covered ITS universe, never that the universe was the right
  one** — the second instance of `0055` §(a)'s failure, in a second instrument, and neither a
  count floor nor a residual can catch it because the universe is chosen before both run. Now
  a card: [[a-clean-residual-only-covers-its-own-universe]]. **Repaired by derivation**, not by
  widening a glob: the bootstrap set is read out of `check_memory_architecture.sh`'s own
  `BOOTSTRAP_FILES`, so it widens itself.
  **The classification is data** — `docs/live-doc-registry.json`, one record per surface with
  lifecycle, canonical source, owner and the information **role** that produced the class. It
  is the **seed** of `.6b`'s registry, not a second one, and it declares in its own header that
  the absence of limits means **unmeasured**, never **compliant**. Tally: **14**
  `maintained_reference`, **13** `bounded_snapshot`, **5** `partitioned_canonical`, **1** each
  `rolling_ledger` / `generated_projection` / `archive_terminal`, with `external_terminal` and
  `frozen_legacy` **declared unused with reasons** — the latter because `DEVELOPMENT_NOTES.md`,
  the surface a reader would expect there, was **appended to in this very commit**.
  **Three classifications reject the obvious answer, with the rejected alternative recorded in
  the data**: `ROADMAP.md` is `partitioned_canonical` (a `bounded_snapshot` may not hold the
  closure facts the neutral body says roadmaps legitimately keep), `CODEBASE_ANALYSIS.md` is
  `maintained_reference` (calling a hand-authored file a projection promises a freshness proof
  nothing supplies — `0039` measured 9 of 13 claims stale), and `docs/TASK_TREE.md` is
  `bounded_snapshot` **at 316 KB**, because the class follows the **role** and the size is
  `0042`'s row contract being violated. **Classification never waives debt**, which is `.5`'s
  and `.10`'s work.
  **The join is mechanical** (`--classify`, both residuals) and **negative-controlled five
  ways**, every mutation proved to have landed. The baseline control **ran vacuously on its
  first attempt** — from a scratch directory the copied script resolved its repo root from its
  own `__file__` and printed `0 surfaces`, the same defect `UNGATED-PRACTICE-AUDIT.4` found in
  `commit_slice.sh` — and that is recorded rather than smoothed over, because it would have
  read as a dramatic repair instead of an experiment that never ran.
- `2026-08-08` (`.8b`): **`CHANGES.md` is gone** — 2,691,675 B and 718 entries out of the tree,
  retained by the git version object under a written contract rather than an assumption. Three
  things are worth carrying forward.
  **First, the duplicate proof got stronger on the way out.** `.8a2` ended with *"`src/` was NOT
  in the coverage set, so even those are over-counted"* — a stated hole, which meant the delete
  decision rested on a bound nobody had taken. The fix was not a longer curated list of layers
  (the next omission would be as invisible as this one) but **asking the tree**: `git ls-files` as
  the coverage authority, exactly as `.1` replaced a hand-listed inventory with a derivation. That
  moved the residue **918 → 582** and, more usefully, made it **decompose with nothing left over** —
  **128 of 130** hex tokens in the residue *resolve to commits in this repository*, so they were
  pointers into git being counted as content the whole time.
  **Second, the salvage returned nothing.** All 15 identifiers had live homes; three that looked
  homeless (`UndefinedDriveRoot`, `MuxArmsRange`, `hookEventName`) were live error variants and a
  tracked settings key. A bounded salvage that finds nothing is a *result*, not a skipped step.
  **Third, two doctrines retiring is not two gates lost.** `CHANGES-ENTRY-PLACEMENT` died with its
  subject — and its own anti-vacuity floor had *already* been written to fail on an untracked
  `CHANGES.md`, so deleting it honours the design rather than dodging it. `CODE-CHANGE-EVIDENCE`
  lost its last assertion and the requirement **collapsed onto the task leaf**, where §6 had always
  said the measured result lives. What replaced them is `ARCHIVE-RETRIEVAL`, and the reason it
  exists is the doctrine's flattest sentence: *a version object is a conditional retention
  mechanism, not a self-proving archive.* **"It's in git history" is an assumption**; a locator
  plus an owner plus a reachability guarantee plus a re-executed digest is a contract.

- `2026-08-08` (`.8a2`): **`.8a`'s headline was wrong and an owner challenge found it** — *"what is this
  ~37 % about?"* A percentage is not an answer to *what would we lose*, and answering the anatomy
  showed the number measured **my matcher**, not the content: 162 entries scored 100 % unique purely
  because no source was located for them. Against **every** durable layer, only **918 of 5,958**
  pre-task-tree words are uncovered, and they are ordinary English (`okay`, `mainly`, `slower`) plus
  ~15 code identifiers that live in `src/`. **`.8b` reverses from seal to delete.** Two rules worth
  keeping: **a coverage metric whose denominator is "sources I managed to locate" reports the
  locator's competence and calls it a property of the subject**; and **the layers that would make
  old history disposable have to be checked for existence at the time, not assumed** — ANVIL's ADRs
  and KM cards postdate the era they were being credited with covering.

- `2026-08-08` (`.8a`): **Owner directive settled `.8`'s destination** — *"CHANGES.md should go, I mean
  retired. CHANGES.md is replaceable by git log+task-trees."* `.8` split into `.8a` (prove) and `.8b`
  (execute), and moved **ahead of `.2`–`.7`** because the transition protocol's first step is *stop
  writes to the source* and every commit of this program appends to the condemned file.
  **`.8a` refuted the replaceability claim**: only **1 of 715** entries is fully recoverable and
  **37.1 %** of content words exist nowhere else. The retirement still happens — `CHANGES.md` stops
  being a mandatory live surface, which is all the directive asks — but as a **seal**, because
  deleting it would destroy 55,528 words. **The transferable rule: a hash proves an entry is
  ADDRESSABLE, not that the prose beside it survives anywhere else.** Addressability was itself
  over-reported, at roughly double the true figure, by a count of `Landed as:` *lines*.

- `2026-08-08` (`.1`): Inventory **derived** rather than listed, and the derivation immediately
  enlarged the registration finding. `.0` measured `MEMORY-ARCH`'s routing hint at **4 of 4**
  destinations uncapped; following *both* route kinds mechanically shows `README-GROWTH` emits an
  overflow hint too — one nobody had examined — so the real figure is **10 distinct live-document
  overflow destinations, 0 of them capped**. ANVIL bounds **16,115 B** and routes its overflow into
  **8,683,015 B**: a **539×** ratio. **The lesson is about the method, not the number:** `.0` read
  *one* enforcer's hint because that was the enforcer under discussion, and reported the result as
  the finding. Deriving the same fact from the whole enforcement surface found the rest in one run.
  *A hand-read sample of a mechanism reports the mechanism you were already looking at.*
- `2026-08-08`: Created on an explicit owner directive to adopt the doctrine as a project-owned copy,
  treating the originating repository as a **template, not an upstream**. Registration measured
  rather than assumed: **2 of 279** tracked documents are capped and they are the **two smallest**,
  while `MEMORY-ARCH`'s cap-relief routing hint points at **four** uncapped destinations — so the
  mechanism ANVIL uses to relieve size pressure has been moving bytes from a bounded file into
  unbounded ones and recording it as compliance. The doctrine's core invariant names that exactly:
  *a bounded file that sends overflow to an unbounded neighbour has not contained anything.*
