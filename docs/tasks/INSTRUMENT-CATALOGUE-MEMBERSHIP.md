# INSTRUMENT-CATALOGUE-MEMBERSHIP: `ENUMERATION-PARITY` holds the catalogue against itself, never against the instruments that exist — 15 are named by neither front door

## Metadata

- Tree ID: `INSTRUMENT-CATALOGUE-MEMBERSHIP`
- Status: `done`
- Roadmap lane: Workflow / retrieval — the front-door completeness leg
- Created: `2026-08-28`
- Last updated: `2026-12-07`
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
  Status: `done`
  Goal: `Every tracked instrument is reachable from a front door, or recordedly not a member.`
  Children: `.0` (register and measure), `.1` (classify scripts), `.2` (choose access paths), `.3` (fix census status)

- ID: `INSTRUMENT-CATALOGUE-MEMBERSHIP.0`
  Status: `done`
  Goal: `Register this tree: the catalogue is held at parity with ITSELF and against nothing else, so an instrument can ship without ever entering the front door.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, and docs/TASK_TREE.md carries its row. The class is MEASURED by a tracked producer rather than asserted, the producer is itself catalogued so the tree does not commit the defect it registers, and the ownership search is RUN rather than assumed.`
  Verification: `FOUND WHILE CLOSING REVERIFY-EXECUTABILITY.6a, by asking where its five instruments were catalogued: nowhere. MEASURED BY A TRACKED PRODUCER, scripts/instrument_catalogue_census.py, --self-test 7/7: 117 tracked scripts under scripts/, 102 named by a catalogue, 15 named by NONE. THE PRODUCER CORRECTED THE HAND-COUNT THAT FOUND IT — a first pass over TOOLBOX.md and DOCTRINE_ENFORCEMENT.md alone said 16, because it did not read the docs/toolbox/ records where workflow_env.sh is named. That is the fourth time a hand-tally in this session has been wrong and the reason the census exists before the claim. WHAT ALREADY HOLDS AND WHY IT DOES NOT COVER THIS: ENUMERATION-PARITY pair 11 holds TOOLBOX.md member rows against docs/toolbox/ records at EXACT PARITY IN BOTH DIRECTIONS, and both of those sets ARE THE CATALOGUE — nothing compares the catalogue to the population of instruments that exist, so the failure is structural rather than a lapsed check. THE STAKE IS TIER 1: SESSION_BOOTSTRAP.md mandates TOOLBOX.md every session on the ground that it holds the instruments to reach for BEFORE reading src/, and a session obeying that can only reach what the catalogue names. THE PREDICATE IS DELIBERATELY THE CRUDEST ONE THAT CANNOT BE WRONG IN THE DIRECTION THAT MATTERS: a verbatim path occurrence in TOOLBOX.md, any docs/toolbox/ record, or DOCTRINE_ENFORCEMENT.md section 10 — the last because a registered doctrine check is catalogued there by design. It OVER-COUNTS named, so 15 is a LOWER BOUND. THE SET IS NOT CLASSIFIED AND SAYING SO IS THE POINT: it holds five general instruments from REVERIFY-EXECUTABILITY, three per-record reverify_<id> producers that are arguably correct absences, two controls, and plumbing — and .0 of REVERIFY-EXECUTABILITY is the precedent for refusing to publish a defect count over a population nobody has read. NEGATIVE-CONTROLLED ON THE MECHANISM: row S5 starves the catalogue corpus and requires scripts/hygiene.sh to become an orphan, so the predicate is proved to read the catalogue rather than a hardcoded set; S4 requires a fabricated path to read as an orphan; S7 asserts named + orphan == the universe, because a partition that does not sum is the sub-tally defect this repository has hit twice; three floors exit 2, including a corpus that did not load, under which every script would read as an orphan and the run would look like a catastrophic finding. OWNERSHIP SEARCHED, NOT ASSUMED: no task file's Goal names catalogue membership; CONTROL-SURFACE-HEALTH owns control HEALTH rather than catalogue reachability, and UNGATED-PRACTICE-AUDIT is the nearest neighbour but its frontier .9 is a scratch-path hook and its subject is practices, not front doors. THE TREE DOES NOT COMMIT ITS OWN DEFECT: the producer ships with a TOOLBOX.md section 11 row AND a docs/toolbox/ record, so ENUMERATION-PARITY pair 11 stays at exact parity and the census does not appear in its own orphan list. Checks: instrument-catalogue --self-test 7/7; check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean. Docs plus one instrument; no src/ so the DUT is byte-identical.`
  Commit: `INSTRUMENT-CATALOGUE-MEMBERSHIP.0 — the catalogue is held at parity with itself`

- ID: `INSTRUMENT-CATALOGUE-MEMBERSHIP.1`
  Status: `done`
  Goal: `Classify all 15 orphans by READING them — catalogue member, or correctly absent and why.`
  Acceptance: `READ THE FIRES BEFORE REPAIRING AGAINST THEM — REVERIFY-EXECUTABILITY.5a's lesson, which this tree inherits rather than rediscovers: a list is not a worklist until someone has opened every entry. Each of the 15 gets a verdict and a reason, emitted from a declared table rather than tallied by hand, and the table is FLOORED against its own staleness the way .5b's was — a row naming a path the census no longer reports as an orphan must fail the run. THE THREE KINDS ARE ALREADY VISIBLE AND MUST NOT BE ASSUMED: five general instruments from REVERIFY-EXECUTABILITY that look like plain misses; three per-record reverify_<id> producers that are arguably correct absences, since a record's own producer is cited BY the record and needs no catalogue row; and plumbing (workflow_env.sh's siblings, shard_planner.py, evidence_digest.sh) whose status is genuinely open. STATE THE DENOMINATOR EFFECT: .0's 15 is a LOWER BOUND because the predicate over-counts NAMED, so .1 should say whether a path named only in passing is really reachable — a mention inside another instrument's record is not a front-door row.`
  Verification: `Replaying the census at bb358b6d yielded the original 15 unlisted paths, all still present in the 39 at 23297d2c. Read the current 39 scripts and their callers or owning records. The table and command below verify 11 shared diagnostics, 20 contextual commands and 8 internal files. A mention can mask a missing entry: workflow_env.sh counts as named because book-gate.md cites it as an implementation detail. This is appropriate for the sourced utility, and proves that a bare mention is insufficient evidence of discoverability. The seven census self-checks passed. A separate empty-inventory run returned 1 instead of the documented 2, scheduled under .3.`
  Commit: `INSTRUMENT-CATALOGUE-MEMBERSHIP.1 — classify unlisted scripts`

- ID: `INSTRUMENT-CATALOGUE-MEMBERSHIP.2`
  Status: `done`
  Goal: `Decide the remedy against the live-document containment doctrine, not around it.`
  Acceptance: `THE OBVIOUS REMEDY IS FORBIDDEN AND THAT IS THE WHOLE DIFFICULTY: TOOLBOX.md is a mandatory Tier-1 read, and 0098/0099 split its member rows out to docs/toolbox/ precisely because a read contract cannot carry a member list whose growth law is one row per instrument. So adding N rows is a containment breach, not a fix. The candidates are at least: rows for the members .1 finds (costed against the ceiling), a recorded exclusion class for per-record producers, or a THIRD comparison registered under ENUMERATION-PARITY holding the catalogue against a DECLARED instrument set — which relocates the question to who declares the set. A RECORDED ACCEPTANCE IS A LEGITIMATE OUTCOME (0081): if the measured reachability cost is smaller than the containment cost, say so with the measurement and close. DO NOT PROPOSE A GATE BEFORE .1 RULES: a check over an unclassified population would block commits on a question with no answer, which is the failure .0 of REVERIFY-EXECUTABILITY refused.`
  Verification: `Added one Toolbox section 11 link to a record with the exact 11 reusable diagnostic commands. Shortened the adjacent census row using its existing member record, so TOOLBOX.md shrank 142 B compared with 8b6ceffc. The live_doc_inventory.py --census Tier-1 total fell from 229310 B to 229154 B within the 262144 B limit. The comparison below followed the index link and checked that every path exists, each of the 11 Toolbox-classified commands appears once and the remaining unlisted set is exactly the 20 Context plus 8 Internal rows. Live census: 175 tracked, 147 named, 28 unlisted. Census self-checks 7/7, reverify_run.py --self-test 14/14, evidence digest self-test and both history commands passed. Incidental path mentions still count as named in the broad census.`
  Commit: `INSTRUMENT-CATALOGUE-MEMBERSHIP.2 — link shared diagnostics`

- ID: `INSTRUMENT-CATALOGUE-MEMBERSHIP.3`
  Status: `done`
  Goal: `Return the documented status when a catalogue census prerequisite is unavailable.`
  Acceptance: `A census with a missing Git inventory or an unloaded catalogue returns 2 with a diagnostic. The successful real census and --self-test continue to exit 0. Check the command boundary so a raised exception carrying text cannot silently produce 1.`
  Verification: `Before repair, collect(scripts=[]) raised SystemExit with a message and the process exited 1. The entry point now returns 2 for unavailable input or a failed Git invocation. S6 calls the command boundary for an empty inventory and an unloaded catalogue and verifies both the status and the diagnostic. All seven self-checks pass. The real CLI exits 2 when run with an empty PATH or a missing Git directory. The ordinary JSON census still exits 0 and reports 175 tracked, 136 named and 39 unlisted.`
  Commit: `INSTRUMENT-CATALOGUE-MEMBERSHIP.3 — fix census exit status`

## Current Frontier

None. The reviewed commands have documented entry points or code callers.

## Classification at `23297d2c`

`Toolbox` identifies reusable diagnostics that a maintainer may want to find
from the symptom. `Context` identifies commands reached through a specific
workflow, guide or claim. `Internal` identifies files called by code or by a
workflow entry point. `.2` decides where the shared diagnostics should appear.

| Path | Role | Purpose and entry point |
| --- | --- | --- |
| `scripts/anvil_hunt_action.sh` | Internal | Composite Action shim invoked by `action.yml`. |
| `scripts/check_artifact_index.sh` | Context | Staged-artifact check invoked by the hook and CI, with its documented recipe in `COMMIT.md`. |
| `scripts/check_local_mcp_hosts.py` | Context | Local client qualification command in the agent MCP chapter. |
| `scripts/construct_rulings.py` | Internal | Authored decision data imported by the construct inventory renderer. |
| `scripts/control_memory_sections.sh` | Context | Explicit control for the pointer rules documented in decisions 0070, 0092 and 0094. |
| `scripts/control_pointer_staleness.sh` | Context | Constructed control for the pointer experiment cited by decisions 0054 and 0072. |
| `scripts/evidence_digest.sh` | Toolbox | Derives a local summary from a `tool_matrix` report for any bank. |
| `scripts/fixture_git_inventory.sh` | Internal | Supplies the private tracked-file fixture used by the workflow and Markdown controls. |
| `scripts/hunt_soak.py` | Context | Runs the documented scheduled cohort in the user guide and non-triviality chapter. |
| `scripts/measure_pointer_staleness.sh` | Toolbox | Audits resume-pointer history over a caller-selected commit count. |
| `scripts/ordered_frontier_position_census.py` | Toolbox | Joins containment declaration positions to a named tree and revision. |
| `scripts/parity_control_fixture.py` | Internal | Prepares private fixtures for the index parity controls. |
| `scripts/refresh_indexes.sh` | Context | Normal generated-index refresh, cited in the README and invoked by the hook and CI. |
| `scripts/reverify_0054.sh` | Context | Replays the three measured claims in decision 0054. |
| `scripts/reverify_0069.py` | Context | Replays the size derivations specific to decision 0069. |
| `scripts/reverify_0105.sh` | Context | Combines the experiments backing decision 0105. |
| `scripts/reverify_0105_leg1.py` | Context | Repeats decision 0105's per-module candidate check, reachable from its driver and the book. |
| `scripts/reverify_0105_leg4.py` | Context | Compares the two flat-module synthesis signatures in decision 0105's driver. |
| `scripts/reverify_0106.py` | Context | Replays the bounded Git history measure in decision 0106. |
| `scripts/reverify_0123.py` | Context | Replays the two derivations compared in decision 0123. |
| `scripts/reverify_arrow_census.py` | Toolbox | Checks the current or historical proof commands for arrows parsed as shell redirects. |
| `scripts/reverify_corpus_cost.py` | Toolbox | Inspects the current proof commands for cost classes and execution prerequisites. |
| `scripts/reverify_doubled_backslash_census.py` | Toolbox | Finds command quoting candidates in the current record corpus. |
| `scripts/reverify_downstream_dump.py` | Context | Verifies the two named fixture dumps through the architecture chapter and fact cards. |
| `scripts/reverify_exact_token_residue.py` | Context | Reproduces the exact-token fact card's specific counterexample. |
| `scripts/reverify_expectation_census.py` | Toolbox | Finds proof annotations that make predictions about mutable observations. |
| `scripts/reverify_field.py` | Internal | Shared command and annotation parser imported by other proof tools. |
| `scripts/reverify_gfm_pipe.py` | Context | Renders the examples used by the GFM pipe fact card. |
| `scripts/reverify_inert_leg_census.py` | Toolbox | Finds command legs that appear after a comment boundary and lists overlap with other findings. |
| `scripts/reverify_knob_presets.py` | Context | Checks the published knob and preset claims, reachable from the user guide and fact card. |
| `scripts/reverify_paragraph_split.py` | Context | Replays the concrete paragraph-splitting fact card. |
| `scripts/reverify_paste_fidelity_census.py` | Toolbox | Checks current published recipes for shell parse and wrapper mismatches. |
| `scripts/reverify_path_residue_probe.py` | Context | Preserves the refuted path-residue experiment for its task record. |
| `scripts/reverify_precondition_census.py` | Toolbox | Lists uncreated input path candidates in proof recipes. |
| `scripts/reverify_run.py` | Toolbox | Replays a selected fact card or the staged set through `COMMIT.md`. |
| `scripts/rtl_netlist_modules.py` | Internal | Supplies hierarchical module and interface helpers to the equivalence tools. |
| `scripts/shard_planner.py` | Internal | Supplies planning functions to the task and development index generators. |
| `scripts/stage_claude_marketplace.py` | Context | Stages a private Claude Code marketplace from the agent MCP chapter. |
| `scripts/tool_process.py` | Internal | Supplies the bounded process runner to several downstream tools. |

Run the check from the checkout root. It accepts the original classification
at `.1` and checks the linked commands once `.2` installs them. Recheck the
inventory before using this dated table after later catalogue changes.

```bash
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts python3 - <<'PY'
from collections import Counter
from pathlib import Path
import re

from instrument_catalogue_census import collect

record = Path('docs/tasks/INSTRUMENT-CATALOGUE-MEMBERSHIP.md').read_text()
rows = re.findall(r'^\| `(scripts/[^`]+)` \| (Toolbox|Context|Internal) \|', record, re.M)
paths = Counter(path for path, _ in rows)
toolbox = Path('TOOLBOX.md').read_text()
link = re.search(r'^\| \[Claim and work-record checks\]\(([^)]+)\)', toolbox, re.M)
commands = []
if link:
    member = Path(link.group(1)).read_text()
    commands = re.findall(r'`(?:python3|bash) (scripts/[^\s`]+)', member)
    wanted = Counter(path for path, role in rows if role == 'Toolbox')
    if Counter(commands) != wanted or not all(Path(path).is_file() for path in commands):
        raise SystemExit('linked commands do not match the reviewed Toolbox entries')
expected = paths.keys() - set(commands)
unlisted = set(collect()['orphan_paths'])
missing, stale = unlisted - expected, expected - unlisted
duplicates = [path for path, count in paths.items() if count != 1]
if missing or stale or duplicates:
    raise SystemExit(f'missing={sorted(missing)}, stale={sorted(stale)}, duplicates={duplicates}')
print(dict(sorted(Counter(role for _, role in rows).items())))
print(f'{len(commands)} linked commands, {len(unlisted)} unlisted paths')
PY
```

## Decisions

- `2026-12-07` (`.2`): Use one linked member record for claim and work-record checks.
  This gives the reusable commands a route from their common purpose and keeps their
  invocation details outside the mandatory read. The catalogue remains a navigation aid.
- `2026-12-07` (`.1`): Classify a tool by the scope of its invocation and the reader's
  reason for finding it. A named decision experiment, a workflow recipe or a library import
  already has a natural owner. Share genuinely reusable diagnostic commands through the
  catalogue while preserving its read budget.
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
| `2026-12-07` | `.1` | Live and `bb358b6d` catalogue inventories, direct review of all 39 paths and their callers, and table agreement check with a stale-row control. | All 15 historical paths are still among the 39. The live census measures 175 tracked scripts, 136 named and 39 to classify. Table checks produce 11 Toolbox, 20 Context and 8 Internal. Seven census self-checks passed. |
| `2026-12-07` | `.3` | `--self-test`, `--json`, CLI with empty `PATH`, and CLI with `GIT_DIR` set to a nonexistent scratch path. | Seven self-checks passed, both prerequisite failures exit 2, and the ordinary census returns the same partition and exit 0. |
| `2026-12-07` | `.2` | Exact command and path comparison through the Toolbox link, census and runner self-checks, both history commands, and `live_doc_inventory.py --census` / `--authority`. | All 11 commands are reachable, the remaining set has 28 scripts, and Tier 1 uses 229154 of 262144 B. The first commit check caught the old index count. The current declaration is 130 entries including the existing non-member link. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` (registration) | `INSTRUMENT-CATALOGUE-MEMBERSHIP.0 — the catalogue is held at parity with itself` | Docs + `scripts/instrument_catalogue_census.py` + its `docs/toolbox/` record and `TOOLBOX.md` row. `.0` is this repository's registration-commit convention ([`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md) §(a)). |
| `.1` | `INSTRUMENT-CATALOGUE-MEMBERSHIP.1 — classify unlisted scripts` | Verify each current path's role and schedule the census status repair. |
| `.3` | `INSTRUMENT-CATALOGUE-MEMBERSHIP.3 — fix census exit status` | Check the return code for unavailable inputs at the CLI boundary. |
| `.2` | `INSTRUMENT-CATALOGUE-MEMBERSHIP.2 — link shared diagnostics` | Link one member that holds all 11 commands. |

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
