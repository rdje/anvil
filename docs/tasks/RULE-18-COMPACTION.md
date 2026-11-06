# RULE-18-COMPACTION: `orphans=0` is read after a sweep that removes dead gates, and nothing says how many

## Metadata

- Tree ID: `RULE-18-COMPACTION`
- Status: `active`
- Roadmap lane: `Quality / signoff-grade emission — generator correctness`
- Created: `2026-11-06`
- Last updated: `2026-11-06`
- Owner: repo-local workflow (opened on a question from a context-free reader of `book/src/by-construction.md`)

## Goal

Say truthfully how much of "zero orphan gates" is achieved during construction and how much by the
reachability sweep that runs afterward, then bring the claims and the code into line with each
other.

The book presents Rule 18 as its cleanest illustration of the by-construction doctrine: option α,
only create a gate when a consumer is waiting, is adopted, and option β, compute a live set and
emit only that, is rejected because it is generate-then-filter. `README.md`'s second principle says
*"No generate-then-filter. No post-hoc repair."*

But `compact_node_ids` computes a live set by walking from the roots and keeps only that, late in
`finalize_generated_module`, and `orphans=0` is read after it. A reader limited to the chapter asked
whether that makes `orphans=0` option β in disguise, and the chapter could not rule it out.

**This is not a defect in emitted RTL as far as anyone knows.** The output is valid and the sweep is
deterministic. What is in question is whether a load-bearing claim about how that output is made
is true at the size it is stated.

## What is known at registration

From the shipped log line alone, with no new code: `anvil --seed 7 --trace medium` reports
`orphans=0 compacted=662` for a module with 1,674 nodes after the sweep.

A throwaway probe, not tracked and already reverted, counted more over seeds 1 to 40 at default
knobs. **These figures have no producer a reader can run, so they are unpublished until `.1` gives
them one, and `.1` must re-derive them rather than copy them:**

| when | what | probe reading |
| --- | --- | ---: |
| entering `finalize_generated_module` | one-hop orphan gates, of 49,466 gates | 3,800 (7.7 %), in 38 of 40 modules |
| just before `compact_node_ids` | one-hop orphan gates, of 46,491 gates | 4,854 |
| `compact_node_ids` | gates it removes, of 46,491 | 8,694 (18.7 %) |
| `compact_node_ids` | flops it drops, of 1,183 | 73 |

The book's factorization chapter does already say why the pass exists: it lets rewrites such as
`Not(Not(x)) → x` fire and leave an inner gate unread. **Whether rewrites account for all of this is
not known.** Option α's own mechanism, the anti-collapse rollback, is a candidate too, because the
frame machine's fallback keeps one existing operand and says nothing about the others.

## Non-Goals

- **Not removing compaction by assumption.** It may well be the right design. The tree's first job is
  to measure, and a sweep that exists to serve the rewrite layers is a legitimate thing to state.
- **Not a change to default output before a ruling.** Any treatment that moves emitted bytes has to
  earn that under the snapshot protocol.
- **Not a rewrite of `core-idea.md`, `non-goals.md` or `why-not-grammar.md` as a warm-up.** If a
  load-bearing claim there needs narrowing, that is a deliberate step with its reason recorded.

## Acceptance Criteria

- A tracked producer reports the orphan and sweep counts at each stage, over a stated corpus.
- The dead gates are attributed to the construction paths that leave them, with the residue stated.
- A decision record rules what the by-construction claim actually is, and every surface stating the
  stronger version is brought into line.
- If a construction path leaks gates it should not, a leaf owns repairing it.

## Task Tree

- ID: `RULE-18-COMPACTION`
  Status: `active`
  Goal: `State truthfully how much of zero orphan gates is construction and how much is the sweep, and align the claims and the code.`
  Children: `RULE-18-COMPACTION.0`, `RULE-18-COMPACTION.1`, `RULE-18-COMPACTION.2`, `RULE-18-COMPACTION.3`

- ID: `RULE-18-COMPACTION.0`
  Status: `done`
  Goal: `Register the question with what is known and what is not.`
  Acceptance: `The tree exists, the question is stated, and the probe's figures are marked as having no producer.`
  Verification: `DONE 2026-11-06. Registration. The shipped log line was re-run for seed 7 and reads orphans=0 compacted=662. The table above comes from a reverted probe, and this leaf does not stand behind it as a published figure.`
  Commit: `this RULE-18-COMPACTION.0 commit`

- ID: `RULE-18-COMPACTION.1`
  Status: `pending`
  Goal: `Give the counts a tracked producer: report them from finalize_generated_module and census them with a tracked instrument.`
  Acceptance: `The module-finalized trace line carries the stage counts, read rather than recomputed by the instrument. No RNG is drawn and no byte of generated RTL moves, proved by tests/snapshots.rs. scripts/orphan_sweep_census.py runs a stated corpus, prints its denominators, floors on an empty run and has a self-test. The probe's table is re-derived and any difference is reported rather than reconciled by assumption. The book states the measured size in the by-construction chapter.`
  Verification: `pending`
  Commit: `pending`

- ID: `RULE-18-COMPACTION.2`
  Status: `pending`
  Goal: `Attribute the dead gates to what leaves them.`
  Acceptance: `Separate at least the rewrite layers the factorization chapter names, the anti-collapse paths and post-construction cleanup, and report a residue rather than forcing every gate into a bucket. An experiment that cannot separate two causes is reported as such. Raising or disabling a knob draws from the RNG, so compare rates and say so.`
  Verification: `pending`
  Commit: `pending`

- ID: `RULE-18-COMPACTION.3`
  Status: `pending`
  Goal: `Rule on the claim, and align every surface that states it.`
  Acceptance: `A decision record says what Rule 18 and the by-construction doctrine actually guarantee given .1 and .2. It names each surface carrying the stronger claim, including README.md principle 2 and the book's option alpha and beta account, and either narrows them or registers the construction repair that makes them true. State what is refused and why.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `RULE-18-COMPACTION.1` | `pending` | A number with no producer cannot be published, and every later leaf depends on this one. |
| 2 | `RULE-18-COMPACTION.2` | `pending` | Size without cause rules nothing. |
| 3 | `RULE-18-COMPACTION.3` | `pending` | The ruling, on `.1` and `.2`. |

## Decisions

- `2026-11-06` (`.0`): **The probe's figures stay out of the book until they have a producer.** A
  published number whose only source was reverted is the failure `CLAIM_VERIFICATION.md` leg 3 names.
  The chapter says only what the shipped log line shows.

## Open Questions

- **Does a flop dropped by the sweep count against Rule 18?** `count_orphan_gates` treats `flop.d` as
  a reader, so a dead flop's input cone is not an orphan by that predicate and is still removed. The
  one-hop predicate and the sweep may be measuring quite different things, and `.1` should show them
  separately.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-11-06` | `RULE-18-COMPACTION.0` | `anvil --seed 7 --trace medium`; `scripts/check_doctrines.sh` via the hook. | `orphans=0 compacted=662`. Registration only; no `src/` change. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `RULE-18-COMPACTION.0` | `RULE-18-COMPACTION.0 — orphans=0 is read after a sweep, and nothing says how many it removes` | Registered on a reader's question. |

## Changelog

- `2026-11-06`: Created.
