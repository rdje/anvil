# INSTRUMENT-CATALOGUE-MEMBERSHIP: `ENUMERATION-PARITY` holds the catalogue against itself, never against the instruments that exist — 15 are named by neither front door

## Metadata

- Tree ID: `INSTRUMENT-CATALOGUE-MEMBERSHIP`
- Status: `active`
- Roadmap lane: Workflow / retrieval — the front-door completeness leg
- Created: `2026-08-28`
- Last updated: `2026-08-28`
- Owner: repo-local workflow

## Goal

Every tracked instrument in this repository is reachable from a front door a session actually
reads, or is knowingly and recordedly not a catalogue member.

## Non-Goals

- **Not a claim that all 15 orphans are defects.** The set is heterogeneous by construction: a
  per-record `reverify_<id>.sh` is one decision record's own producer, not a general
  instrument. Classifying them is `.1`, and it is done by **reading**, not by a predicate.
- **Not a proposal for a `TOOLBOX.md` row per script.** `0098` and `0099` bound that file
  precisely because it is a mandatory Tier-1 read whose growth law must not be *one row per
  instrument*; a naive fix would breach the containment doctrine it lives under. Whether the
  remedy is rows, a second surface, or a recorded exclusion is `.2`'s, after `.1` measures how
  many members there would actually be.
- **Not a re-opening of `ENUMERATION-PARITY`.** Pair 11 is correct and does exactly what it
  says. This tree's subject is the comparison **nobody declared**, not a broken one.
- **No `src/` change.** Docs and instruments only ⇒ DUT byte-identical.

## Acceptance Criteria

- `.1` classifies all 15 orphans by reading them, and states which are catalogue members,
  which are correctly absent, and why — additively, never by a predicate fitted to the list.
- `.2` decides the remedy against the live-document containment doctrine rather than around
  it, and a recorded acceptance is admitted as a legitimate outcome ([`0081`](../decisions/0081-a-refused-bound-carries-its-measurement.md)).
- No figure in this tree is published without a producer a reader can run — the criterion
  `REVERIFY-EXECUTABILITY` was created to defend, applied here from the registration commit.

## Task Tree

- ID: `INSTRUMENT-CATALOGUE-MEMBERSHIP`
  Status: `active`
  Goal: `Every tracked instrument is reachable from a front door, or recordedly not a member.`
  Children: `.0` (register the tree and measure the class), `.1` (classify the orphans by reading them), `.2` (decide the remedy against the containment doctrine)

- ID: `INSTRUMENT-CATALOGUE-MEMBERSHIP.0`
  Status: `done`
  Goal: `Register this tree: the catalogue is held at parity with ITSELF and against nothing else, so an instrument can ship without ever entering the front door.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, and docs/TASK_TREE.md carries its row. The class is MEASURED by a tracked producer rather than asserted, the producer is itself catalogued so the tree does not commit the defect it registers, and the ownership search is RUN rather than assumed.`
  Verification: `FOUND WHILE CLOSING REVERIFY-EXECUTABILITY.6a, by asking where its five instruments were catalogued: nowhere. MEASURED BY A TRACKED PRODUCER, scripts/instrument_catalogue_census.py, --self-test 7/7: 117 tracked scripts under scripts/, 102 named by a catalogue, 15 named by NONE. THE PRODUCER CORRECTED THE HAND-COUNT THAT FOUND IT — a first pass over TOOLBOX.md and DOCTRINE_ENFORCEMENT.md alone said 16, because it did not read the docs/toolbox/ records where workflow_env.sh is named. That is the fourth time a hand-tally in this session has been wrong and the reason the census exists before the claim. WHAT ALREADY HOLDS AND WHY IT DOES NOT COVER THIS: ENUMERATION-PARITY pair 11 holds TOOLBOX.md member rows against docs/toolbox/ records at EXACT PARITY IN BOTH DIRECTIONS, and both of those sets ARE THE CATALOGUE — nothing compares the catalogue to the population of instruments that exist, so the failure is structural rather than a lapsed check. THE STAKE IS TIER 1: SESSION_BOOTSTRAP.md mandates TOOLBOX.md every session on the ground that it holds the instruments to reach for BEFORE reading src/, and a session obeying that can only reach what the catalogue names. THE PREDICATE IS DELIBERATELY THE CRUDEST ONE THAT CANNOT BE WRONG IN THE DIRECTION THAT MATTERS: a verbatim path occurrence in TOOLBOX.md, any docs/toolbox/ record, or DOCTRINE_ENFORCEMENT.md section 10 — the last because a registered doctrine check is catalogued there by design. It OVER-COUNTS named, so 15 is a LOWER BOUND. THE SET IS NOT CLASSIFIED AND SAYING SO IS THE POINT: it holds five general instruments from REVERIFY-EXECUTABILITY, three per-record reverify_<id> producers that are arguably correct absences, two controls, and plumbing — and .0 of REVERIFY-EXECUTABILITY is the precedent for refusing to publish a defect count over a population nobody has read. NEGATIVE-CONTROLLED ON THE MECHANISM: row S5 starves the catalogue corpus and requires scripts/hygiene.sh to become an orphan, so the predicate is proved to read the catalogue rather than a hardcoded set; S4 requires a fabricated path to read as an orphan; S7 asserts named + orphan == the universe, because a partition that does not sum is the sub-tally defect this repository has hit twice; three floors exit 2, including a corpus that did not load, under which every script would read as an orphan and the run would look like a catastrophic finding. OWNERSHIP SEARCHED, NOT ASSUMED: no task file's Goal names catalogue membership; CONTROL-SURFACE-HEALTH owns control HEALTH rather than catalogue reachability, and UNGATED-PRACTICE-AUDIT is the nearest neighbour but its frontier .9 is a scratch-path hook and its subject is practices, not front doors. THE TREE DOES NOT COMMIT ITS OWN DEFECT: the producer ships with a TOOLBOX.md section 11 row AND a docs/toolbox/ record, so ENUMERATION-PARITY pair 11 stays at exact parity and the census does not appear in its own orphan list. Checks: instrument-catalogue --self-test 7/7; check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean. Docs plus one instrument; no src/ so the DUT is byte-identical.`
  Commit: `INSTRUMENT-CATALOGUE-MEMBERSHIP.0 — the catalogue is held at parity with itself`

- ID: `INSTRUMENT-CATALOGUE-MEMBERSHIP.1`
  Status: `pending`
  Goal: `Classify all 15 orphans by READING them — catalogue member, or correctly absent and why.`
  Acceptance: `READ THE FIRES BEFORE REPAIRING AGAINST THEM — REVERIFY-EXECUTABILITY.5a's lesson, which this tree inherits rather than rediscovers: a list is not a worklist until someone has opened every entry. Each of the 15 gets a verdict and a reason, emitted from a declared table rather than tallied by hand, and the table is FLOORED against its own staleness the way .5b's was — a row naming a path the census no longer reports as an orphan must fail the run. THE THREE KINDS ARE ALREADY VISIBLE AND MUST NOT BE ASSUMED: five general instruments from REVERIFY-EXECUTABILITY that look like plain misses; three per-record reverify_<id> producers that are arguably correct absences, since a record's own producer is cited BY the record and needs no catalogue row; and plumbing (workflow_env.sh's siblings, shard_planner.py, evidence_digest.sh) whose status is genuinely open. STATE THE DENOMINATOR EFFECT: .0's 15 is a LOWER BOUND because the predicate over-counts NAMED, so .1 should say whether a path named only in passing is really reachable — a mention inside another instrument's record is not a front-door row.`
  Verification: `pending`
  Commit: `pending`

- ID: `INSTRUMENT-CATALOGUE-MEMBERSHIP.2`
  Status: `pending`
  Goal: `Decide the remedy against the live-document containment doctrine, not around it.`
  Acceptance: `THE OBVIOUS REMEDY IS FORBIDDEN AND THAT IS THE WHOLE DIFFICULTY: TOOLBOX.md is a mandatory Tier-1 read, and 0098/0099 split its member rows out to docs/toolbox/ precisely because a read contract cannot carry a member list whose growth law is one row per instrument. So adding N rows is a containment breach, not a fix. The candidates are at least: rows for the members .1 finds (costed against the ceiling), a recorded exclusion class for per-record producers, or a THIRD comparison registered under ENUMERATION-PARITY holding the catalogue against a DECLARED instrument set — which relocates the question to who declares the set. A RECORDED ACCEPTANCE IS A LEGITIMATE OUTCOME (0081): if the measured reachability cost is smaller than the containment cost, say so with the measurement and close. DO NOT PROPOSE A GATE BEFORE .1 RULES: a check over an unclassified population would block commits on a question with no answer, which is the failure .0 of REVERIFY-EXECUTABILITY refused.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `INSTRUMENT-CATALOGUE-MEMBERSHIP.1` | `pending` | **Next** — classify the 15 by reading them. Deliberately before any remedy: a remedy sized against an unclassified population is sized against the wrong number, and three of the fifteen may be correct absences. |
| 2 | `INSTRUMENT-CATALOGUE-MEMBERSHIP.2` | `pending` | The remedy, and it is constrained rather than obvious — the natural fix breaches the containment doctrine `TOOLBOX.md` lives under. Ordered last for the same reason `REVERIFY-EXECUTABILITY.3` is. |

## Decisions

- `2026-08-28` (registration): **The parity that exists is correct and holds the wrong pair.**
  `ENUMERATION-PARITY` pair 11 compares `TOOLBOX.md`'s rows to `docs/toolbox/`'s records in
  both directions and passes. Both sets are *the catalogue*. The comparison nobody declared is
  catalogue **against the population of instruments**, and a comparison nobody declared cannot
  lapse, go red, or be noticed — which is why this survived 97 catalogued members.
- `2026-08-28` (registration): **The producer corrected the hand-count that found the class.**
  A first pass over `TOOLBOX.md` and `DOCTRINE_ENFORCEMENT.md` said **16**; adding the
  `docs/toolbox/` records — where `workflow_env.sh` is named — makes it **15**. The figure was
  never published in either form because the census was written first. That is the fourth
  hand-tally corrected in this session, and the reason the ordering is not negotiable.
- `2026-08-28` (registration): **The population is not classified, and publishing it
  unclassified is the honest act.** `REVERIFY-EXECUTABILITY.0` is the precedent: it refused to
  register a tree around a detector that fired 16 times with 1 real, and kept the refutation
  runnable. Here the refusal is milder and the same in kind — 15 is a *population at risk*,
  three of which are plausibly correct absences, and calling it a defect count before `.1`
  reads them would be a ratio about the predicate rather than about the repository.
- `2026-08-28` (registration): **The tree does not commit the defect it registers.** The
  census ships with a `TOOLBOX.md` §11 row **and** a `docs/toolbox/` record in the same commit,
  so pair 11 stays at exact parity and the instrument does not appear in its own orphan list.

## Open Questions

- **Is a path named only inside another instrument's record actually reachable?** The
  predicate counts it as `named`, which is why `15` is a lower bound. A mention in a sibling's
  prose is not a front-door row, and `.1` should say whether that distinction changes the set.
- **Does the same hole exist for `docs/evidence/` and `docs/decisions/`?** Both are collections
  with a front door held at parity with *themselves*. Not measured here, and not assumed to
  generalize — recorded so the next session does not rediscover the question rather than the
  answer.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-28` | `.0` | `CLASS MEASURED BY A TRACKED PRODUCER, not asserted: scripts/instrument_catalogue_census.py reports 117 tracked scripts, 102 named, 15 named by NONE, --self-test 7/7. THE HAND-COUNT THAT FOUND IT SAID 16 and the producer corrected it before publication — it had not read the docs/toolbox/ records. STRUCTURAL CAUSE IDENTIFIED: ENUMERATION-PARITY pair 11 holds TOOLBOX.md rows against docs/toolbox/ records in BOTH directions, and both sets are the catalogue, so nothing compares it to the instruments that exist. NEGATIVE-CONTROLLED: row S5 starves the catalogue corpus and requires scripts/hygiene.sh to become an orphan; S4 requires a fabricated path to be an orphan; S7 asserts named + orphan == universe; three floors exit 2 including a corpus that did not load. OWNERSHIP SEARCHED: no task file Goal names catalogue membership; CONTROL-SURFACE-HEALTH owns control health, UNGATED-PRACTICE-AUDIT owns practices, neither owns front-door reachability. THE POPULATION IS DELIBERATELY UNCLASSIFIED and .1 owns the read. THE TREE DOES NOT COMMIT ITS OWN DEFECT: the census ships with a TOOLBOX.md section 11 row and a docs/toolbox/ record, so pair 11 holds at 98 entries and the instrument is not in its own orphan list. Checks: check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean; frontier_integrity.py and index_frontier_agreement.py clean.` | `registered` (docs + one instrument; no `src/` ⇒ DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` (registration) | `INSTRUMENT-CATALOGUE-MEMBERSHIP.0 — the catalogue is held at parity with itself` | Docs + `scripts/instrument_catalogue_census.py` + its `docs/toolbox/` record and `TOOLBOX.md` row. `.0` is this repository's registration-commit convention ([`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md) §(a)). |

## Changelog

- `2026-08-28`: **Created from a question asked while closing another tree's leaf.**
  `REVERIFY-EXECUTABILITY.6a` shipped its fifth instrument, and *"where is this catalogued?"*
  had no answer: **zero** of that tree's five instruments appear in `TOOLBOX.md`, which
  `SESSION_BOOTSTRAP.md` mandates every session as *the instruments to reach for before
  reading `src/`*. The cause is structural rather than a lapse — `ENUMERATION-PARITY` pair 11
  holds the catalogue against **itself**, in both directions, and passes. Measured at **15 of
  117** by a producer written before the claim, which corrected the hand-count of **16** that
  found it. The population is published **unclassified**, because three of the fifteen are
  plausibly correct absences and `.0` of `REVERIFY-EXECUTABILITY` is the precedent for
  refusing to call an unread population a defect list.
