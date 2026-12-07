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
  Children: `.1a`, `.1b`, `.1c`, `.1d`, `.1e`, `.1f`, `.1g`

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
  Status: `done`
  Goal: `Review the fourth structured-emission surface decision.`
  Acceptance: `Review the thirteen outstanding candidates in decision 0015 at baseline 57360955, starting at line 26. Trace the wide-lane render rules and gate evidence, verify the live settings and book example, and reconcile both review parts.`
  Verification: `The baseline blob matches. All twelve generate-loop tests pass. Seed 74 matches both book excerpts and reports zero loops with the knob off and one with it on. Explicit zero and default agree. Both variants pass Verilator and the current Yosys modes. Icarus matches both renderings with the expected replication for all sixteen four-state values of the two-bit input. The original matrix and downstream sweep are recorded in .8b, with the original reports classified as unavailable. Both review files reconcile to 995 reviewed and 902 remaining, with SV-VERSION-TARGETING.md baseline line 32 next.`
  Commit: `NOTHING-LEFT-HANGING-2.1d — review wider generate loops`

- ID: `NOTHING-LEFT-HANGING-2.1e`
  Status: `done`
  Goal: `Review the SystemVerilog version-targeting closure records.`
  Acceptance: `Review the thirteen outstanding candidates in SV-VERSION-TARGETING.md at baseline 57360955, starting at line 32. Trace the initial feature gates and later version-specific surface owners. Verify the current CLI and book contract with focused checks and reconcile both review parts.`
  Verification: `The baseline blob matches. Seventeen version, soft-union and matrix tests pass. The book's seed-1 profile emits eleven overlays at 2023 and none at 2012 or 2017. Configuration export and introspection report the effective year. All three profiles pass Verilator in their matching language mode, and both older targets produce identical output. With up-opts off, all targets match the default. The installed Yosys and Icarus reject the overlay declaration as documented. The historical matrix reports are unavailable. Census: 1,008 reviewed and 889 remaining, decision 0025 baseline line 27 next.`
  Commit: `NOTHING-LEFT-HANGING-2.1e — review SV version targeting`

- ID: `NOTHING-LEFT-HANGING-2.1f`
  Status: `done`
  Goal: `Review the sixth structured-emission surface decision.`
  Acceptance: `Review the twelve outstanding candidates in decision 0025 at baseline 57360955, starting at line 27. Trace the multi-output task implementation and gate evidence. Verify current behavior through the normal entry point and reconcile both review parts.`
  Verification: `The baseline blob matches. All fifteen task-group tests pass, including the triple and the cap of eight. Seed 3 matches both book excerpts and reports one group enabled and zero disabled. Explicit zero and default agree. Both renderings pass Verilator and the current Yosys modes. Icarus checks both outputs against XOR and inversion over all 256 binary input combinations. The original matrix report is classified as unavailable. Census: 1,020 reviewed and 877 remaining, PHASE-7-ORACLE-MICRODESIGN.md baseline line 78 next.`
  Commit: `NOTHING-LEFT-HANGING-2.1f — review multi-output task delivery`

- ID: `NOTHING-LEFT-HANGING-2.1g`
  Status: `pending`
  Goal: `Review the Phase 7 microdesign delivery records.`
  Acceptance: `Review the twelve outstanding candidates in PHASE-7-ORACLE-MICRODESIGN.md at baseline 57360955, starting at line 78. Trace the delivered generator, oracle manifest and parity path. Check a current lane example and reconcile the review across both parts.`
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
| 1.5 | `NOTHING-LEFT-HANGING-2.1g` | `pending` | Review Phase 7 microdesign delivery. |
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
| `2026-12-07` | `.1d` | Trace the historical signoff, replay seed 74 and the focused loop tests, and compare both outputs in downstream tools. | Both renderings pass. Icarus reports the expected value for all sixteen inputs. |
| `2026-12-07` | `.1e` | Review the target decision and gate history, run seventeen focused tests, and replay the seed-1 profile for all three years. | The overlay and the documented tool boundaries agree with the live CLI and the book. |
| `2026-12-07` | `.1f` | Trace the historical task design, run fifteen grouping tests, and compare the two seed-3 renderings. | Both match the book and pass the scoped downstream checks, including all 256 input combinations. |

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

### Wider generate-loop decision review

Source `docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 26 | The fourth-surface choice reached delivery. | `ab730832` records the design details and `afb57186` delivers the part-select emitter. |
| 47 | The one-bit baseline and wider-lane extension are both covered. | The current focused tests verify the one-bit index body and the wider indexed part-select body. |
| 106 | The downstream claim is verified on the documented example. | Both seed-74 renderings pass Verilator and both Yosys modes. Icarus compares all sixteen four-state input values. |
| 123 | The original inline replication has a live path and a shipped alternative. | Both book excerpts match the current normal CLI. One has the inline replication and one has the wider `generate for` body. |
| 136 | The knob still defaults off. | The current CLI's explicit zero and default outputs match. The enabled run records one generated loop. |
| 178 | The separate interface proposal has a deferred owner. | `STRUCTURED-EMISSION-EXPANSION-2.2` records the tool boundary and the condition for reconsidering ports. |
| 183 | Nested generate has a separate shipped path. | `9bc3ed15` implements the nested surface and `f9e9b59b` adds its gate. |
| 188 | The original fourth-surface choice remains historical. | The frontend lane exercises structural generate forms. `CAPABILITY-BREADTH-EXPANSION.7e.1` separately delivers generate conditionals around DUT output assignments. |
| 212 | The original follow-up was closed. | The shipped part-select drive and the preserved one-bit drive have passing focused tests. |
| 222 | The return-shape choice is settled. | `render_generate_loop_block` reads the width from the returned lane. The helper still returns its lane and repetition count. |
| 225 | The renderer preserves the original one-bit spelling. | `marked_one_bit_lane_keeps_index_body_byte_identical` passes alongside the wider-lane proof. |
| 229 | The shipped gate retained its shared coverage metric. | `.8b` records the focused sweep and the original gate result. The inventory marks their reports unavailable. The current CLI still exposes the gate. |
| 260 | Follow-on rendering surfaces have their own records. | The nested loop is `STRUCTURED-EMISSION-EXPANSION-2.1b`, and the rejected interface proposal retains its `.2` owner. |

### SystemVerilog version-targeting review

Source `docs/tasks/SV-VERSION-TARGETING.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 32 | The default target and unmarked cross-version output agree. | Both focused leaf and design tests pass. The current seed-1 default also matches all three explicitly selected targets with the up-opt disabled. |
| 66 | The design contract and scope are recorded. | `eab3f4f0` opens the lane with decision `0009`; `c9895ad8` delivers the selector and emitter gate. |
| 80 | The implementation choices were settled. | `a18d51de` records the enum order, CLI values, downstream invocation, and task split. |
| 94 | The knob, exports and compatibility proof landed. | `c9895ad8` adds the original schema field. The current ASCII year strings agree in config and introspection at all three targets. |
| 144 | The internal overlay model has an implementation. | `eca5d8b7` selects the low-bits slice and `59e09c4a` implements the marker and versioned render. |
| 158 | The original up-opt's acceptance is retained. | `59e09c4a` records the focused proof and `b873b403` adds the matrix case. The live overlay and down-gate test passes. |
| 234 | Emission still checks the 2023 target. | The book profile yields eleven declarations at 2023 and none at either lower target. Lower-target output is byte-identical across those two versions. |
| 272 | The floor and serialization stay defined. | The two focused config tests pass and the ordinary CLI reproduces the selected bare-year value. |
| 299 | The matching Verilator invocation has a live path. | `e3c2f4be` records the tool check. Current Verilator accepts each generated sample in its requested `1800-20xx` mode. |
| 304 | The recorded tool boundary is reproducible. | Verilator accepts seed 1 in 2023 mode. The installed Yosys and Icarus reject the declaration at the first overlay. |
| 308 | The implementation and follow-on gate answer the original open question. | `59e09c4a` adds the internal overlay and `b873b403` adds the tool plan and coverage gate. |
| 323 | The recorded closure and current focused results remain distinct. | The historical verification is in `.3b.2a`. Both original matrix reports are classified as unavailable. |
| 375 | The design split and delivery are both traceable. | `eca5d8b7` grounds the internal overlay design and `59e09c4a` delivers it. The current marked-slice tests pass. |

### Multi-output task decision review

Source `docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 27 | The sixth-surface decision reached delivery. | `c31fbb01` records the choice, `cae38ceb` lands the emitter, and `ca2ffb79` records the user path. |
| 48 | The single-output predecessor and later generalization both ship. | Decision `0014` records the single-output task. `0025` and the implementation add an independent knob. |
| 92 | Shared input formals are deduplicated. | Both seed-3 examples match the CLI. The task uses one input formal for the operand shared by XOR and inversion. |
| 144 | The default-off and normal flag contract still holds. | Explicit zero and default produce the same 336-byte result. The enabled run produces one task group. |
| 162 | Grouping leaves IR identity and structure intact. | The current identity and node-count tests pass alongside the exact rendered-pair proof. |
| 170 | The downstream claim is verified on the documented example. | Both variants pass Verilator and both Yosys modes. Icarus agrees with the expected two outputs on all 256 inputs. |
| 187 | The runner-up became the shipped surface. | `46669ec3` resolves the implementation questions and `cae38ceb` supplies the grouped task. |
| 230 | Wider groups were delivered and bounded. | `68aeea24` extends grouping and `f6c9c1a0` records the user contract. Current tests verify a triple and the maximum of eight. |
| 259 | The independence check is implemented. | `in_fanin` examines transitive operands. The current pair and wider-group controls exclude a dependent candidate. |
| 263 | The chosen carrier remains in place. | `Module.multi_output_task_groups` maps each leader to its other members. The current grouping and emitter tests exercise it. |
| 267 | The call is emitted in a combinational block for the group. | The current seed-3 example shows a task call driving its two output variables through one `always_comb`. |
| 269 | The exposed knob, metric and dedicated gate landed. | `21bc84c5` adds the metric and `92ed8d81` adds the gate. The live CLI exposes the knob and the tool runner exposes the gate. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` | `NOTHING-LEFT-HANGING-2.0 — continue the review in a new part` | Register the successor and carry open and deferred work across. |
| `.1a` | `NOTHING-LEFT-HANGING-2.1a — review direct case qualifiers` | Account for the fourteen decisions and assign the reproduced guidance and evidence corrections. |
| `.1b` | `NOTHING-LEFT-HANGING-2.1b — explain direct qualifier precedence` | Document the fallback and use maintained checks for current evidence. |
| `.1d` | `NOTHING-LEFT-HANGING-2.1d — review wider generate loops` | Account for the original design and verify both renderings in the current book. |
| `.1e` | `NOTHING-LEFT-HANGING-2.1e — review SV version targeting` | Account for the target selection and verify the current version-specific overlay. |
| `.1f` | `NOTHING-LEFT-HANGING-2.1f — review multi-output task delivery` | Trace the decision and verify the current shared-input task example. |

## Changelog

- `2026-12-07`: Created the successor and adopted the predecessor's live work.
