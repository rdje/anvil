# DEV-NOTES-INDEX-DATE-SEAM: a bucket declared closed and shrinking took 68 entries in one month

## Metadata

- Tree ID: `DEV-NOTES-INDEX-DATE-SEAM`
- Status: `active`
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
  Status: `active`
  Goal: `The front door of a 438-section mandatory index routes every section to a key a reader can actually reach, and no sentence in it asserts otherwise.`
  Children: `DEV-NOTES-INDEX-DATE-SEAM.0`, `DEV-NOTES-INDEX-DATE-SEAM.1`, `DEV-NOTES-INDEX-DATE-SEAM.2`

- ID: `DEV-NOTES-INDEX-DATE-SEAM.0`
  Status: `done`
  Goal: `Register the class: a bucket declared closed and shrinking took 68 entries in one month, and the reason given for the declaration names a rule COMMIT.md does not contain.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, docs/TASK_TREE.md carries its row, and the measurement is recorded with a re-runnable producer per number and with what it does and does not establish.`
  Verification: `DONE 2026-08-31. Found by USING the ledger rather than by auditing it: an entry appended for CLAIM-SHAPE-SHADOW-RUN.2b landed in the undated bucket, under a heading carrying a 2026-08-31 date, because the splitter reads the date only at the START of a heading. MEASURED AT THE MOMENT OF WRITING, one command per number: 438 headings, 349 leading-dated, 78 trailing-dated, 11 with no date; the undated shard holds 89 members of which 78 are dated and 68 are from 2026-08 alone, the newest 2026-08-31. THE SHAPE DID NOT FADE OUT, IT CAME BACK -- 10 of the 78 are from 2026-04 and the rest are this month. WHAT IS ESTABLISHED: the bucket is neither closed nor shrinking, and three published sentences say it is. WHAT IS NOT: where the defect belongs. The splitter reading one position, the ledger writing two, and the front door describing one are three different repairs with different costs, and .1 rules between them rather than this leaf assuming. THE ROOT IS THE THIRD SENTENCE: -3.4b argued the seam was closed BECAUSE COMMIT.md step 4 entries carry dates, and step 4 mandates no date in any position -- re-read verbatim in this leaf. That is UNGATED-PRACTICE-AUDIT.9 exactly: the explanation was a constraint that did not exist. THE INDEX IS NOT INCOMPLETE and this leaf does not claim it is: ENUMERATION-PARITY holds all 438 headings against the shard union in both directions and passes. What fails is the ROUTE the file instructs. NO src/ CHANGE.`
  Commit: `this DEV-NOTES-INDEX-DATE-SEAM.0 commit`

- ID: `DEV-NOTES-INDEX-DATE-SEAM.1`
  Status: `pending`
  Goal: `Measure the read-path cost, then rule the treatment with the refusals recorded.`
  Acceptance: `MEASURE FIRST, AND THE MEASUREMENT IS OF THE ROUTE, NOT OF THE FILE. State how many of the 438 sections a reader descending the front door BY DATE cannot reach, and whether any other STATED route reaches them -- the undated shard's own ordering is a route only if the file says so, and a route a reader has to infer is not one. THEN RULE, AT LEAST FOUR OPTIONS AND THE LEAF OWES THE ENUMERATION: (i) teach the splitter to read a date in EITHER position, which reroutes 78 members and changes no landed byte of the ledger; (ii) declare ONE heading convention and gate new entries on it, which fixes the future and leaves the 78; (iii) correct the three sentences and leave the routing, which is honest and gives up the chronological read for 17.8 percent of the ledger; (iv) retire the date key for a partition the headings actually share. EACH OPTION STATES WHAT IT COSTS AND WHAT IT LEAVES BEHIND. A MASS RETRO-EDIT OF THE 78 LANDED HEADINGS IS PRESUMPTIVELY REFUSED (0031, 0038) and may only be adopted with an explicit argument, because an append-only ledger's history is not the place a routing bug gets fixed. WHETHER ANYTHING WATCHES THE SEAM IS PART OF THE RULING, and if the answer is nothing, the accepted risk is stated beside the decision -- a bucket that grew by 68 in one month while three sentences called it shrinking is the evidence for how long an unwatched seam stays unnoticed.`
  Verification: `pending`
  Commit: `pending`

- ID: `DEV-NOTES-INDEX-DATE-SEAM.2`
  Status: `pending`
  Goal: `Execute .1's ruling and repair the three false sentences under 0056.`
  Acceptance: `THREE REPAIRS, THREE DIFFERENT RULES, AND CONFLATING THEM IS THE FAILURE. (a) DEVELOPMENT_NOTES_INDEX.md is GENERATED, so its text is repaired in scripts/gen_dev_notes_index.py and the artifact regenerated -- editing the artifact is editing a derived surface and will be overwritten. (b) LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md carries the claim as a LANDED layer-B Verification field: it takes an ADDITIVE correction and is not rewritten (0056), because the landed verdict is what that record is for. (c) THE FALSE COMMIT.md CITATION IS REMOVED, NOT MADE TRUE. Editing COMMIT.md to mandate the date the index claims it mandates would be fitting the rule to the sentence that misread it, which is the shape 0036 (c) and 0040 (c) refuse in a different unit; if a date convention SHOULD be mandated, that is a separate owner-facing decision with its own record, not a repair. VERIFY AT THE RESULT: the regenerated index carries no falsified sentence; ENUMERATION-PARITY still holds in both directions; the shard set is re-derived and its member counts reported before and after; and if the splitter changed, a negative control proves the new key routes a trailing-dated heading by date AND still routes a genuinely undated one to undated.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `DEV-NOTES-INDEX-DATE-SEAM.1` | `pending` | Measure the **route**, then rule. The treatment space is four options with different costs, and the cheapest edit — correcting the sentences — is also the one that gives up the chronological read for **17.8 %** of the ledger. |
| 2 | `DEV-NOTES-INDEX-DATE-SEAM.2` | `pending` | Execute the ruling and repair the three sentences, each under its own rule: regenerate, correct additively, delete the false citation. |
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

## Open Questions

- **Is the `undated` key worth keeping at all?** Eleven headings carry no date, and the trie
  needs a total key sequence. Whether those eleven deserve a named bucket or fall through to
  the alphabetical tokens is `.1`'s, and it is the question the current key's *description*
  was silently answering.
- **Does the same seam exist in the sibling index?** `docs/TASK_TREE_INDEX.md` is built by
  the shared path-compressed planner (`-3.4c1`) over a different key. It is not swept here,
  and this tree does not claim it is clean.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-31` | `DEV-NOTES-INDEX-DATE-SEAM.0` | **Re-derive every number at the moment of writing, one command each**, over the landed tree: `grep -c '^## ' DEVELOPMENT_NOTES.md`; `grep -cE '^## [0-9]{4}-'`; `grep -c '^- Section: '` and the two dated greps over `DEVELOPMENT_NOTES_INDEX-shards/undated.md`; `COMMIT.md` step 4 read **verbatim** rather than recalled; `python3 scripts/gen_dev_notes_index.py --check`; `bash scripts/check_enumeration_parity.sh`; `scripts/frontier_integrity.py`; `scripts/check_doctrines.sh`. No `src/` change. | **438 headings — 349 leading-dated, 78 trailing-dated, 11 undated — and the `undated` shard holds 89 of which 78 are dated.** `68` of those are from `2026-08` and the newest is `2026-08-31`, so the bucket three sentences call *closed and shrinking* took **68 entries in one month**. **The root is a citation, not a count**: `-3.4b` argued the seam was closed *because `COMMIT.md` step 4's entries carry dates*, and step 4 mandates **no date in any position**. **The index is not incomplete and this leaf does not say it is** — `ENUMERATION-PARITY` holds all 438 in both directions and passes; what fails is the route. Found by **using** the ledger, not by auditing it: an entry appended this session landed in `undated` under a `2026-08-31` heading. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `DEV-NOTES-INDEX-DATE-SEAM.0` | `DEV-NOTES-INDEX-DATE-SEAM.0 — a bucket declared closed and shrinking took 68 entries in one month` | Registers the class. **No `src/` change.** |

## Changelog

- `2026-08-31` (`.0`): **registered.** The mandatory front door of a 438-section ledger tells
  its reader to descend **by date** and routes **78** dated sections to a key it describes as
  *"the early-era topical sections that predate that convention"* — **68** of them from this
  month. The splitter reads a date only at the **start** of a heading; the ledger writes them
  in two positions. The root is not the count but the **reason**: the seam was declared closed
  *because `COMMIT.md` step 4's entries carry dates*, and step 4 mandates no date at all.
