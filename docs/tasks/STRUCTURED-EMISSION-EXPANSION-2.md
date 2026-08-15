# STRUCTURED-EMISSION-EXPANSION-2: richer structured SystemVerilog surfaces, continued

## Metadata

- Tree ID: `STRUCTURED-EMISSION-EXPANSION-2`
- Status: `active`
- Roadmap lane: `Capability / breadth — richer structured emission (ROADMAP steering gap 1)`
- Created: `2026-08-13`
- Last updated: `2026-08-15`
- Owner: repo-local workflow
- Continues: `STRUCTURED-EMISSION-EXPANSION` — sealed `2026-08-13` at its no-frontier boundary
  by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` under the rollover rule of
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md).
  That file remains a **live** member of `docs/tasks/` and the authority for everything it
  records: nine delivered structured surfaces, 76 published node ids, its own Verification and
  Commit logs. Read it for any `STRUCTURED-EMISSION-EXPANSION.*` id — this tree continues the
  strategy, it does not restate or supersede the record
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)).

## Goal

Continue the structured-emission breadth lane: further synthesizable SystemVerilog structural
surfaces, valid by construction, each opt-in behind its own knob, byte-identical by default.

The predecessor delivered **nine** surfaces end-to-end (`function automatic` single-gate and
multi-gate cones, `generate` loops, `task automatic` single- and multi-output, `case`/`casez`
mux projections, the `case`-`if` chain, the masked `casez`-`if` chain), each with its knob, its
metric, its introspection-schema bump, its repo-owned `tool_matrix` gate and its book section.
That pattern is the contract this tree inherits, not a fresh design question.

## Non-Goals

- Restating, summarizing or re-deriving anything the sealed predecessor recorded. Its ids
  resolve there and in [`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md); a copy here would be
  the shadow [`0033`](../decisions/0033-shadow-enumeration-classification.md) repairs by
  deletion.
- Re-opening the predecessor's six un-closed containers (`.6b.2`, `.10`, `.10b`, `.12`, `.12b`,
  `.12b.2`). Every descendant leaf of each is `done`; they are a boundary fact in a sealed
  record, and a rollover changes no node status (`0062` §(c)).
- Picking a next surface as part of the rollover. The rollover declared a boundary; choosing
  work is a separate slice, per `feedback_pick_and_roll_at_no_frontier`.

## Acceptance Criteria

- Each new surface lands as its own design+implementation pair under this tree's own ids, to
  the nine-surface pattern above: knob, metric, schema bump, repo-owned gate, book section.
- Default output stays byte-identical (`tests/snapshots.rs` untouched by default) and each
  surface is opt-in.
- Live docs and the mdBook are updated in the same slice, per `COMMIT.md`.

## Task Tree

- ID: `STRUCTURED-EMISSION-EXPANSION-2`
  Status: `active`
  Goal: `Continue the structured-emission breadth lane past the sealed predecessor's nine delivered surfaces. Recorded candidates, each to be picked on its own merits with its own decision: nested / multi-level generate, and interface / modport. A candidate becomes a node when it is PICKED, which is what feedback_pick_and_roll_at_no_frontier means, and registering placeholders is what docs/TASK_TREE.md Splitting Rules forbid. .1 is the first pick, decided on a fresh empirical probe at 2026-08-15.`
  Children: `STRUCTURED-EMISSION-EXPANSION-2.1`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1`
  Status: `active`
  Goal: `The TENTH structured surface: the nested / multi-level generate for projection of a REPLICATION OF A REPLICATION -- {N{{M{x}}}} rendered as a two-level generate for, byte-equivalent to the inline concat it re-expresses.`
  Children: `STRUCTURED-EMISSION-EXPANSION-2.1a`, `STRUCTURED-EMISSION-EXPANSION-2.1b`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1a`
  Status: `done`
  Goal: `Pick the tenth surface from the two recorded candidates on a FRESH empirical probe against the installed tool set, and pin its design: candidate shape, knob, metric, schema bump, gate, and the exclusion ordering against the nine existing marks.`
  Acceptance: `THE PICK IS DECIDED BY MEASUREMENT, NOT PREFERENCE, and the losing candidate is deferred-not-retired with its evidence recorded so it is not re-attempted blind (the CAPABILITY-BREADTH-EXPANSION.1 treatment). Both recorded candidates must be probed through every INSTALLED tool -- Verilator 5.046 at all three --language modes, Yosys 0.64 in both repo modes, Icarus -g2012 -- and the winner must additionally be proven BEHAVIOUR-PRESERVING against the construct it re-expresses, because a structured-emission surface is a re-rendering and never a semantic change. A DECLFILENAME warning is a probe artifact and must be removed from the measurement rather than reported as a verdict. The design must be grounded in the REAL code it extends (src/ir/generate_loop.rs gate_qualifies / annotate_generate_loop_gates) rather than in the abstract, and must pin the exclusion ordering: a later pass excludes earlier marks.`
  Verification: `DONE 2026-08-15. THE PICK IS NESTED / MULTI-LEVEL generate for, AND IT WAS DECIDED BY THE PROBE RATHER THAN BY PREFERENCE -- interface/modport was the a-priori more interesting candidate and it LOST on a hard rejection. MEASURED, both candidates, every installed tool: (A) nested generate -- Verilator 5.046 --lint-only -Wall clean with ZERO warning lines at 1800-2012, 1800-2017 AND 1800-2023; Yosys 0.64 synth -noabc and synth both clean, 0 warning lines; Icarus iverilog -g2012 clean. (B) interface/modport -- Verilator clean at all three modes and Yosys clean in both, but ICARUS REJECTS IT OUTRIGHT with `syntax error` / `Errors in port declarations` on the `probe_bus.src bus` modport port, at BOTH -g2012 and -g2005-sv. README's own rule is that a downstream tool rejecting a generated file is a GENERATOR BUG, so emitting interfaces would manufacture guaranteed failures against an installed tool. (B) is DEFERRED-NOT-RETIRED: it is legal SV that one installed tool cannot parse, which makes it a DIVERGENCE-lane subject (anvil hunt --divergence) rather than a DUT-lane surface, and it unblocks if Icarus gains modport port support. THE PROBE WAS RUN TWICE AND THE FIRST RUN WAS DISCARDED: every Verilator leg initially FAILED on DECLFILENAME, which is the probe FILENAME not matching the module name -- an artifact of the experiment, not a property of the construct. Reported as a verdict it would have disqualified both candidates. Renaming the files and re-running produced the clean table above; the artifact is recorded rather than silently dropped. THE WINNING SHAPE WAS THEN RE-PROBED IN ITS EXACT ANVIL FORM, which is the difference between `nested generate works` and `the construct ANVIL will emit works`: a replication OF a replication, {3{{4{x}}}} with lane width 2 (result width 24), rendered as a two-level generate for with the part-select assign looped[gi*(M*LW) + gj*LW +: LW] = x. Clean on all six tool legs with zero warnings. BEHAVIOUR-PRESERVATION IS PROVEN, NOT ASSERTED: an Icarus testbench drives the inline {3{{4{x}}}} and the two-level loop from the same input and compares -- EXHAUSTIVE 4/4 vectors over the 2-bit lane, 0 mismatches, $fatal on any difference. DESIGN PINNED, grounded in src/ir/generate_loop.rs rather than in the abstract: the candidate is a GateOp::Concat whose >= 2 operands are all the same NodeId AND whose replicated lane is ITSELF such a Concat -- so gate_qualifies is reused one level down rather than re-implemented (feedback_full_factorization); result width must be exactly N*(M*LW); the pass runs AFTER annotate_generate_loop_gates and excludes every one of the nine existing marks, the established later-pass-excludes-earlier ordering; param_env modules stay out of scope as every sibling pass does; the knob is its own nested_generate_loop_emit_prob rolled through knob_roll::roll_knob_into with its own KnobId, default 0.0 so the default RNG stream and output are byte-identical. VERIFY WITH: the probe transcripts above re-runnable from the .1b slices, and the nine-surface pattern (knob + metric + schema bump + repo-owned gate + book section) as the acceptance for .1b.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION-2.1a commit`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1b`
  Status: `pending`
  Goal: `Implement the .1a design: the nested generate-loop surface end-to-end, to the predecessor's nine-surface pattern.`
  Acceptance: `Pre-split, mirroring every predecessor surface: .1b.1 the live surface (a new src/ir/nested_generate_loop.rs beside generate_loop.rs + Module::nested_generate_loop_gates + the nested_generate_loop_emit_prob knob/flag + its KnobId + the two gen/mod.rs rolls run AFTER generate_loop + the emit/sv.rs two-level generate body + lib proofs incl. a byte-equivalence proof against the inline replication and an exclusion proof against all nine sibling marks); .1b.2 the num_emitted_nested_generate_loops metric (introspection schema 1.29 -> 1.30) + the repo-owned tool_matrix --nested-generate-loop-gate / saw_nested_generate_loop_emit coverage fact, metric-keyed; .1b.3 book/USER_GUIDE/KM/CODEBASE_ANALYSIS. Default-off / DUT byte-identical throughout; snapshots untouched.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `STRUCTURED-EMISSION-EXPANSION-2.1a` | `done` | **The lane resumed and the tenth surface is picked — on the probe, not on preference.** Nested `generate` is clean on all six tool legs with zero warnings and is exhaustively sim-equivalent (4/4, 0 mismatches). `interface`/`modport` LOST: Icarus rejects a modport port outright at both `-g2012` and `-g2005-sv`. |
| 1 | `STRUCTURED-EMISSION-EXPANSION-2.1b` | `pending` | Implement the picked surface to the nine-surface pattern. Pre-split into `.1b.1` live / `.1b.2` metric+gate / `.1b.3` docs, exactly as every predecessor surface landed. |

## Decisions

- `2026-08-13`: The successor id is the predecessor's with an incremented `-N` rollover suffix,
  so a reader holding only a work-unit id can walk the chain, and the two id domains stay
  disjoint without renumbering anything (`docs/TASK_TREE.md` *ID Rules*; `0062` §(d)).
- `2026-08-13`: No child node is registered at creation. The tree has no frontier by
  construction — a rollover moves a boundary, not a work queue — and a placeholder child would
  be the vague node the *Splitting Rules* forbid.

## Open Questions

- **Answered at `.1a` (`2026-08-15`).** Nested / multi-level `generate`, decided on a fresh
  probe against every installed tool. `interface`/`modport` is **deferred-not-retired**: it is
  legal SV that **Icarus rejects outright**, which makes it a divergence-lane subject rather
  than a DUT-lane surface, and it unblocks if Icarus gains modport-port support.
- Open: whether a *third* level of nesting earns anything the second does not. Not blocking —
  `.1b` delivers two levels, and a third is a later pick on its own evidence.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-15` | `STRUCTURED-EMISSION-EXPANSION-2.1a` | Fresh empirical probe of **both** recorded candidates against every installed tool — Verilator 5.046 `--lint-only -Wall` at `1800-2012`/`2017`/`2023`, Yosys 0.64 `synth -noabc` and `synth`, Icarus `iverilog -g2012` (and `-g2005-sv` for the loser) — then an exhaustive Icarus equivalence simulation of the winner against the construct it re-expresses. | **The pick was decided by the probe, and the a-priori more interesting candidate LOST.** (A) nested `generate`: **zero** warning lines on all six legs. (B) `interface`/`modport`: Verilator and Yosys clean, but **Icarus rejects it outright** — `syntax error` / `Errors in port declarations` on the `probe_bus.src bus` modport port at **both** `-g2012` and `-g2005-sv`. README's rule is that a downstream rejection is a **generator bug**, so emitting interfaces would manufacture guaranteed failures against an installed tool; deferred-not-retired as a **divergence-lane** subject. **The first probe run was discarded and that is recorded rather than hidden:** every Verilator leg initially failed on `DECLFILENAME` — the probe *filename* not matching the module name, an artifact of the experiment. Reported as a verdict it would have disqualified both candidates. **The winner was then re-probed in its exact ANVIL shape** — a replication *of* a replication, `{3{{4{x}}}}` at lane width 2, rendered as a two-level `generate for` with the part-select `looped[gi*(M*LW) + gj*LW +: LW]` — clean on all six legs, and **exhaustively sim-equivalent to the inline concat: 4/4 vectors over the 2-bit lane, 0 mismatches**, `$fatal` on any difference. Design pinned against the real `src/ir/generate_loop.rs` code, reusing `gate_qualifies` one level down rather than re-implementing it. No `src/` change in this slice ⇒ **DUT byte-identical**. **Verdict: `done`.** |
| `2026-08-13` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` | Registration only — this tree was created BY that leaf's rollover, so its evidence lives in that leaf's own Verification Log and in `0062`. No node of this tree has been executed. | `registered` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `STRUCTURED-EMISSION-EXPANSION-2.1a` | `STRUCTURED-EMISSION-EXPANSION-2.1a — the tenth surface, picked on the probe` | Opened `.1`, the **tenth** structured surface: the nested / multi-level `generate for` projection of a **replication of a replication**. Picked over `interface`/`modport`, which Icarus rejects outright. Clean on six tool legs, exhaustively sim-equivalent 4/4. Pre-split `.1b` → `.1b.1` live / `.1b.2` metric+gate / `.1b.3` docs. Docs/design only ⇒ DUT byte-identical. |
| `STRUCTURED-EMISSION-EXPANSION-2` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a — one more update does not fit` | Created by the rollover that sealed the predecessor. The subject carries the OWNING leaf's id, not this tree's: a registration commit naming its own new tree would mint an id the domain cannot contain yet — the defect `WORK-UNIT-ID-DOMAIN-GAP` owns and `0060` §(e) measured at 14 commits. |

## Changelog

- `2026-08-15`: **The lane resumed — `.1` opened and `.1a` closed.** The tenth structured
  surface is the nested / multi-level `generate for` projection of a **replication of a
  replication** (`{N{{M{x}}}}`), picked on a fresh probe rather than on preference. The other
  recorded candidate, `interface`/`modport`, **lost on a hard rejection**: Icarus refuses a
  modport port at both `-g2012` and `-g2005-sv`, and README's rule makes a downstream
  rejection a generator bug — deferred-not-retired as a divergence-lane subject. The winner is
  clean on all six tool legs with zero warnings and **exhaustively sim-equivalent, 4/4
  vectors, 0 mismatches**. Frontier → `.1b`.
- `2026-08-13`: Created by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` as the successor of
  the sealed `STRUCTURED-EMISSION-EXPANSION`. Rule: `0062`.
