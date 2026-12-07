# NOTHING-LEFT-HANGING-2 — continue the unfinished-record review

## Metadata

- Tree ID: `NOTHING-LEFT-HANGING-2`
- Status: `active`
- Continues: `NOTHING-LEFT-HANGING`
- Roadmap lane: Quality / record integrity
- Created: `2026-12-07`
- Last updated: `2026-12-07`
- Owner: repo-local workflow

## Goal

Continue the review of baseline `57360955` until each remaining candidate has
a resolution, an owner, or a recorded reason. Keep the 968 dispositions and
the work-unit IDs in [the predecessor](NOTHING-LEFT-HANGING.md) available by
lookup. Its frontier records the state at the seal.

## Non-Goals

- Renumbering prior task IDs or rewriting their dispositions.
- Expanding deferred governance work ahead of the census and product fixes.

## Acceptance Criteria

- Reconcile against the fixed baseline using every part that contains review
  tables. Preserve previously reviewed locators and their evidence.
- Track reproduced defects in their owning task and verify corrections.
- Keep the book, task index, and resume pointer aligned with the live frontier.

## Task Tree

- ID: `NOTHING-LEFT-HANGING-2`
  Status: `active`
  Goal: `Continue the unfinished-record strategy.`
  Children: `.0`, `.1`, `.3`, `.4`, `.5`

- ID: `NOTHING-LEFT-HANGING-2.0`
  Status: `done`
  Goal: `Register the continuation and carry the live frontier across.`
  Acceptance: `Continue NOTHING-LEFT-HANGING.2bk. Prove the next review cannot fit, preserve the predecessor records, and retain every live or deferred obligation.`
  Verification: `The predecessor has 237 bytes available under the 262,144-byte read reference. Decision 0044 has fourteen outstanding rows. Its source marker and minimum valid table alone need 375 bytes. The two parts carry reciprocal metadata and the live task index points here. The census over the predecessor retains 968 reviewed and 929 remaining at baseline 57360955, with decision 0044 line 54 next.`
  Commit: `NOTHING-LEFT-HANGING-2.0 — continue the review in a new part`

- ID: `NOTHING-LEFT-HANGING-2.1`
  Status: `active`
  Goal: `Continue the dispositions under NOTHING-LEFT-HANGING.2.`
  Children: `.1a`, `.1b`, `.1c`, `.1d`

- ID: `NOTHING-LEFT-HANGING-2.1a`
  Status: `done`
  Goal: `Review the recorded direct case-qualifier decisions.`
  Acceptance: `Review the fourteen remaining candidates in decision 0044 at baseline 57360955, starting at line 54. Trace the delivered behavior and subsequent rulings, verify the live entry point with focused checks, and reconcile dispositions across both parts.`
  Verification: `The baseline decision blob matches. All 16 qualifier tests pass. With both knobs forced on, the book's seed-7 single run emits four unique and three priority statements, matching the corresponding attempt and fire counts. The eight-design corpus emits 88 unique and 47 priority statements. Across the unique-only, priority-only and both-enabled runs, the 24 RTL files match the disabled baselines after prefix removal. The first both-enabled artifact passes Verilator. The book and fact card wrongly claim zero priority attempts. The original decision's command exits zero while its first fixed source span prints unrelated emitter code. .1b owns the corrections. Both review files reconcile to 982 reviewed and 915 remaining. Decision 0015 baseline line 26 is next after .1b.`
  Commit: `NOTHING-LEFT-HANGING-2.1a — review direct case qualifiers`

- ID: `NOTHING-LEFT-HANGING-2.1b`
  Status: `done`
  Goal: `Describe direct case-qualifier eligibility and precedence accurately.`
  Acceptance: `Correct the book and case-qualifier fact card using the live seed-7 example. Explain why priority remains eligible after an ineligible or unsuccessful unique attempt. Preserve the historical observations in decision 0044, link the four-state refinement, and replace the stale evidence command with focused current tests. Verify the changed cards and pinned book.`
  Verification: `Both card commands pass. The decision runs 16 qualifier tests. The fact card asserts that counts, attempts and fires are (4,4,4) and (3,3,3). The book command returns 4 and 3, and a priority-off control returns 4 and 0. Pinned mdBook, the rendered example, 407 links and the citation check pass.`
  Commit: `NOTHING-LEFT-HANGING-2.1b — explain direct qualifier precedence`

- ID: `NOTHING-LEFT-HANGING-2.1d`
  Status: `pending`
  Goal: `Review the fourth structured-emission surface decision.`
  Acceptance: `Review the thirteen outstanding candidates in decision 0015 at baseline 57360955, starting at line 26. Trace the wide-lane render rules and gate evidence, verify the live settings and book example, and reconcile both review parts.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.1c`
  Status: `deferred`
  Goal: `Preserve the historical direct qualifier proposals for unique0 and FSM decodes.`
  Acceptance: `Decision 0044 records no current value for unique0 on statements that already have a default arm. Revisit only when scoped work adds a distinct product use. Before extending the FSM emitter, recheck its state and input decode contracts under the current four-state rules and record the value of the proposed surface. Leave both behind the agreed product lanes.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.3`
  Status: `pending`
  Goal: `Continue NOTHING-LEFT-HANGING.3 after the product queue.`
  Acceptance: `Carry the original scope and controls cited in the predecessor.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.4`
  Status: `pending`
  Goal: `Continue the status agreement review in NOTHING-LEFT-HANGING.4.`
  Acceptance: `Carry the original status checks and recorded instances cited in the predecessor.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.5`
  Status: `deferred`
  Goal: `Continue the Rustdoc correction in NOTHING-LEFT-HANGING.2bl.`
  Acceptance: `Carry the correction at the next IR source slice or after publication.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1.2 | `NOTHING-LEFT-HANGING-2.1d` | `pending` | Review the wide-lane surface decision. |
| 3 | `NOTHING-LEFT-HANGING-2.3` | `pending` | Carry the preventive check after the current product queue. |
| 4 | `NOTHING-LEFT-HANGING-2.4` | `pending` | Reconcile recorded leaf statuses and actual completion. |
| — | `NOTHING-LEFT-HANGING-2.5` | `deferred` | Update the stale Rustdoc at the next IR source slice or after publication. |
| — | `NOTHING-LEFT-HANGING-2.1c` | `deferred` | Preserve the remaining direct qualifier proposals behind the product lanes. |

## Decisions

- `2026-12-07`: Apply the read-path limit in decision `0102` to the projected
  next review. Preserve the predecessor's recorded frontier and adopt by ID
  under decision `0064`.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-07` | `.0` | Measure the next table, compare the predecessor, and reconcile the census and frontier. | The recorded locators and dispositions are intact. The successor owns the next review. |
| `2026-12-07` | `.1a` | Trace the historical decisions, run sixteen qualifier tests, verify normal CLI counts and corpus equivalence, and replay the old decision command. | Both probabilities at 1 emit both qualifiers. The book and fact-card claims and the stale source command have a repair owner. |
| `2026-12-07` | `.1b` | Execute both card commands, replay the book example and priority-off control, and run the pinned book checks. | Both cards pass. The book renders the verified counts and precedence. |

### Direct case-qualifier decision review

Source `docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 54 | The original breadth strand was additive. | `832a482f` records the scope. `CAPABILITY-BREADTH-EXPANSION.6d` later resolves the separate version-specific proposal. |
| 89 | The two proposal histories retain their own decisions. | `0044` and `.6d` record the distinct direct-qualifier and version-targeting outcomes. |
| 269 | Projected forms use a separate qualifier path. | The current chain exclusion test passes. `0140` and `533acfbc` describe the plain selection decoder and the independently qualified data chain. |
| 285 | The default-off and separate knob contracts are delivered. | `18e75ad9` adds the two controls. The current zero-probability test passes and the disabled eight-design corpus emits neither prefix. |
| 293 | The qualifier annotates emitted statements. | `18e75ad9` uses a per-gate map. The current identity test and prefix-removal comparisons confirm this scope. |
| 312 | The historical evidence and later limit have named records. | The original gate is summarized in `docs/evidence/anvil-case-qualifier-gate-r1.md`. `0141` narrows the uniqueness proof for four-state selectors. `.1c` retains the separate distinct-use question for `unique0`. |
| 322 | The original scope choice was settled. | `0044` records the owner's August 1 confirmation of the additive strand. |
| 369 | Each successor branch has a disposition. | `.6d` supersedes the version-specific leaf, `.7k` delivers procedural if qualifiers, and `.1c` owns the remaining direct proposals. |
| 375 | The carrier question is resolved. | `c38024b1` and `18e75ad9` select `Module.case_qualifiers` and its enum. |
| 377 | The two classification interfaces are distinguishable. | The `qualifiers` steering category lives in `src/ir/knob_id.rs`; the `case_qualifier` catalogue group lives in `src/config.rs`. |
| 381 | Counts were implemented and still agree with emitted statements. | `c1cc6a1f` adds both fields. The current normal CLI reports four unique and three priority statements for the checked seed. |
| 383 | Precedence is implemented and the old unconditional wording needs repair. | `b88911a3` checks the uniqueness proof before the roll. Seed 7 produces three priority attempts even when both base probabilities are 1. `.1b` owns the book, fact card, and replay correction. |
| 386 | The co-occurrence proof has its own gate. | `955e387f` adds the dedicated 13-scenario gate with an explicit co-occurrence case. |
| 393 | The planned design, implementation and trajectory are traceable. | `.6d` supersedes `.1`, `18e75ad9` through `f0eb8fbb` deliver the direct qualifiers, and `.7k` delivers procedural if qualifiers. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` | `NOTHING-LEFT-HANGING-2.0 — continue the review in a new part` | Register the successor and carry open and deferred work across. |
| `.1a` | `NOTHING-LEFT-HANGING-2.1a — review direct case qualifiers` | Account for the fourteen decisions and assign the reproduced guidance and evidence corrections. |
| `.1b` | `NOTHING-LEFT-HANGING-2.1b — explain direct qualifier precedence` | Document the fallback and use maintained checks for current evidence. |

## Changelog

- `2026-12-07`: Created the successor and adopted the predecessor's live work.
