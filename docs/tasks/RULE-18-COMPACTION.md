# RULE-18-COMPACTION: `orphans=0` is read after a sweep that removes dead gates, and nothing says how many

## Metadata

- Tree ID: `RULE-18-COMPACTION`
- Status: `done`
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
  Status: `done`
  Goal: `State truthfully how much of zero orphan gates is construction and how much is the sweep, and align the claims and the code.`
  Children: `RULE-18-COMPACTION.0`, `RULE-18-COMPACTION.1`, `RULE-18-COMPACTION.2`, `RULE-18-COMPACTION.3`

- ID: `RULE-18-COMPACTION.0`
  Status: `done`
  Goal: `Register the question with what is known and what is not.`
  Acceptance: `The tree exists, the question is stated, and the probe's figures are marked as having no producer.`
  Verification: `DONE 2026-11-06. Registration. The shipped log line was re-run for seed 7 and reads orphans=0 compacted=662. The table above comes from a reverted probe, and this leaf does not stand behind it as a published figure.`
  Commit: `this RULE-18-COMPACTION.0 commit`

- ID: `RULE-18-COMPACTION.1`
  Status: `done`
  Goal: `Give the counts a tracked producer: report them from finalize_generated_module and census them with a tracked instrument.`
  Acceptance: `The module-finalized trace line carries the stage counts, read rather than recomputed by the instrument. No RNG is drawn and no byte of generated RTL moves, proved by tests/snapshots.rs. scripts/orphan_sweep_census.py runs a stated corpus, prints its denominators, floors on an empty run and has a self-test. The probe's table is re-derived and any difference is reported rather than reconciled by assumption. The book states the measured size in the by-construction chapter.`
  Verification: `DONE 2026-11-06. MEASURED by scripts/orphan_sweep_census.py, which reads the module-finalized trace line and holds no second definition of an orphan. The three windows, seeds 1..40 / 41..80 / 201..240 at default knobs: one-hop orphans entering finalization 3,800 of 49,466 (7.7 %, 38 of 40 modules) / 3,847 of 50,622 (7.6 %, 39 of 40) / 3,230 of 43,246 (7.5 %, 32 of 40); just before the sweep 4,854 of 46,491 (10.4 %) / 4,769 of 47,790 (10.0 %) / 3,993 of 40,792 (9.8 %); gates the sweep removes 8,694 (18.7 %) / 7,387 (15.5 %) / 6,146 (15.1 %); other nodes removed 7,143 / 7,102 / 6,018; flops removed 73 of 1,183 (6.2 %) / 34 of 1,156 (2.9 %) / 26 of 994 (2.6 %); orphans after the sweep 0 in all 120 modules. THE REVERTED PROBE'S TABLE REPRODUCES TO THE UNIT on seeds 1..40, from a new counting path on a build with the fields permanent. THE FIRST-WINDOW FIGURE WAS THE HIGH END of the gate-removal range, which is why the book publishes an interval. THE ANSWER TO THE TREE'S OPEN QUESTION: the one-hop predicate and the sweep are measuring different things, with roughly twice as many gates removed as there are one-hop orphans, and the instrument reports them side by side and asserts no nesting. NO OUTPUT MOVED: count_orphan_gates and count_gates only read the module, no RNG is drawn, and tests/snapshots.rs passes with no snapshot touched. NOT ESTABLISHED: why the gates are dead, which is .2. One thing for .2 to check: in all three windows the count of modules with entry orphans equals the count the sweep removes gates from (38, 39, 32). That is equal counts, and whether they are the same modules has not been checked. THE BOOK NOW SAYS the sweep is partly the option beta shape it refuses; the ruling on what that means is .3. Checks: --self-test 13 of 13; three census windows; cargo fmt --check; cargo test --test snapshots; cargo test --lib gen::module; scripts/hygiene.sh; mdbook build; book_link_scan.py; check_doctrines.sh via the hook.`
  Commit: `RULE-18-COMPACTION.1 — construction leaves 7.5 % of gates orphaned, and the sweep removes 15 % to 19 %`

- ID: `RULE-18-COMPACTION.2`
  Status: `done`
  Goal: `Attribute the dead gates to what leaves them.`
  Acceptance: `Separate at least the rewrite layers the factorization chapter names, the anti-collapse paths and post-construction cleanup, and report a residue rather than forcing every gate into a bucket. An experiment that cannot separate two causes is reported as such. Raising or disabling a knob draws from the RNG, so compare rates and say so.`
  Verification: `DONE 2026-11-06. A COMPLETE PARTITION OF THE ENTRY ORPHANS, RECONCILED AGAINST THE TRACE LINE, WITH NOTHING UNEXPLAINED. scripts/orphan_sweep_census.py --attribute builds a patched copy in a throwaway worktree where each site that declines a gate records its id, and it stops at exit 2 unless the labels sum to the trace line's own count. Seeds 1..40 / 41..80 / 201..240: associative-flatten 1,605 (42.2 %) / 1,614 (42.0 %) / 1,419 (43.9 %); constant-fold 1,090 (28.7 %) / 1,150 (29.9 %) / 893 (27.6 %); peephole 797 (21.0 %) / 759 (19.7 %) / 639 (19.8 %); equal-mux-arms 182 (4.8 %) / 178 (4.6 %) / 144 (4.5 %); proved-comparison 126 (3.3 %) / 143 (3.7 %) / 134 (4.1 %); frame-fallback 0 / 3 / 1; unexplained 0 / 0 / 0. REWRITES ARE 91.4 TO 91.9 %, which is the design book/src/factorization.md describes. AN INDEPENDENT ARM AGREES, and it does not share the probe's reasoning: over seeds 1..40 the entry rate by --factorization-level reads none 0.8, commutative 0.9, associative 5.4, constant-fold 5.8, peephole 7.7, e-graph 7.7 %. The jump lands on the layer the probe names, and Or, the most-flattened op, is 1,133 of associative-flatten's 1,605. Levels change what gets built, so those are rates over different designs. WITH THE REWRITES OFF THE REMAINDER IS ALL ONE SITE: at level none every one of the 665 entry orphans is proved-comparison, where small-value-set analysis proves a comparison and its operand cone goes unread. THE STRATEGY IS NOT THE VARIABLE: sequential reads 7.4 % against interleaved's 7.7 %, with the same partition shape, which disposes of my starting suspect. I EXPECTED THE FRAME MACHINE'S ANTI-COLLAPSE FALLBACK, whose comment calls a stranded selector a bounded edge case, and it is 0 to 0.1 %. WHAT THIS DOES NOT ESTABLISH. A label is a first cause: a gate declined at one site and read elsewhere until later still carries that site. Cleanup passes raise the one-hop count by 1,054 / 922 / 763 between entry and the sweep, and that rise is not split by pass. Why the sweep removes roughly twice the one-hop count is stated rather than measured: transitive closure plus dead flops, and the census does not separate those two. The equal counts of modules from .1 were not pursued, because nothing turned on them. A THROWAWAY VERSION OF THIS PROBE reported all-zero by-op tallies first, and an empty-looking clean result was the trap: tracing's release_max_level_info compiles debug events out of release builds, which is why the tracked mode prints with eprintln on its own build. Checks: --self-test 16 of 16; --attribute over three windows, at level none and at the sequential strategy; six --factorization-level census arms; the live tree unmodified after each run, by git status; check_doctrines.sh via the hook. No src/ change: the probe's patches exist only in its worktree.`
  Commit: `RULE-18-COMPACTION.2 — 92 % of the dead gates are the rewrite layers, and anti-collapse is almost none`

- ID: `RULE-18-COMPACTION.3`
  Status: `done`
  Goal: `Rule on the claim, and align every surface that states it.`
  Acceptance: `A decision record says what Rule 18 and the by-construction doctrine actually guarantee given .1 and .2. It names each surface carrying the stronger claim, including README.md principle 2 and the book's option alpha and beta account, and either narrows them or registers the construction repair that makes them true. State what is refused and why.`
  Verification: `DONE 2026-11-06. THE RULING IS 0129. By construction is a promise about validity, and the sweep is not part of keeping it: scripts/orphan_sweep_census.py --without-sweep builds a copy with compact_node_ids off, and over seeds 1..40 and 201..240 all 80 modules generate and Verilator and Yosys reject none, with 4,855 and 3,992 orphans left in. It floors if no orphan survives, so the zero rejections cannot come from a sweep that was never removed. src/ir/validate.rs has no orphan rule. THE SWEEP IS DEAD-CODE ELIMINATION AND THE BOOK NOW SAYS SO, including that it shares option beta's shape and differs in following the IR's own reachability, where pruning a folded case's arms would make the text disagree with the IR. TWO TREATMENTS REFUSED WITH NUMBERS, ON A THROWAWAY BUILD EACH: turning the rewrites off gives 0.8 % at 87,823 gates against 7.7 % at 49,466, so 77.5 % more gates; checking mux arms before building the comparison, patched at all three comparator sites, gives 3,710 of 51,331 against 3,800 of 49,466 (7.2 % against 7.7 %), the sweep's removal 8,729 against 8,694, and tests/snapshots.rs moves 4 of 6. That second patch is not retained, so its figures rest on this record and have no tracked producer. SURFACES NARROWED: README.md principle 2, book/src/core-idea.md, book/src/structural-rules.md Rule 18 and its audit paragraph, book/src/by-construction.md, the audit and sweep comments in src/gen/module.rs, src/ir/compact.rs's module docs, and the frame fallback's comment in src/gen/cone.rs. The Rule 18 audit paragraph's claim that the count was consistently zero as evidence about construction was the sharpest of these. NOT NARROWED, READ AND LEFT: core-idea.md's No generate-then-filter line, which concerns validity, and the rules-first notes on emit surfaces, which concern those surfaces. NOT ESTABLISHED: hierarchy, curated profiles and the other lanes, which --without-sweep did not run; two tools accepting a module is evidence about validity and no proof of it. DEFAULT OUTPUT DID NOT MOVE: tests/snapshots.rs passes with no snapshot touched. The src/ changes in this leaf are comments only. Checks: --self-test 17 of 17; --without-sweep over two windows; cargo fmt --check; cargo check --all-targets; cargo test --test snapshots; scripts/hygiene.sh; mdbook build; book_link_scan.py; reverify_run.py --changed; check_doctrines.sh via the hook.`
  Commit: `RULE-18-COMPACTION.3 — by construction is a promise about validity, and the sweep is not part of keeping it`

## Current Frontier

**No frontier: every leaf is `done` and the tree's Acceptance Criteria are met.**

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `RULE-18-COMPACTION.3` | `done` | **Ruled in `0129`.** By construction is a promise about validity: with the sweep off, 80 of 80 modules are still accepted. README principle 2 and Rule 18 are narrowed, and two treatments are refused with numbers. |
| — | `RULE-18-COMPACTION.2` | `done` | **Attributed, with nothing unexplained.** Rewrites are 91.4 to 91.9 % of entry orphans, two builder short-circuits are the rest, and anti-collapse is 0 to 0.1 %. |
| — | `RULE-18-COMPACTION.1` | `done` | **Measured.** 7.5 % to 7.7 % of gates are one-hop orphans when construction hands over, and the sweep removes 15.1 % to 18.7 %. |

## Decisions

- `2026-11-06` (`.0`): **The probe's figures stay out of the book until they have a producer.** A
  published number whose only source was reverted is the failure `CLAIM_VERIFICATION.md` leg 3 names.
  The chapter says only what the shipped log line shows.

## Open Questions

- None open. Rule 18's text already covers a dead flop's cone: a flop's Q must be read by a live gate
  for that flop to count as a consumer, and the one-hop `count_orphan_gates` is the audit's narrower
  view of it. `0129` records why the audit is not the measure of construction.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-11-06` | `RULE-18-COMPACTION.3` | `orphan_sweep_census.py --self-test` and `--without-sweep` over two windows; a throwaway mux-arm patch with `cargo test --test snapshots`; `cargo check --all-targets`; `scripts/hygiene.sh`; `mdbook build`; `scripts/book_link_scan.py`; `scripts/reverify_run.py --changed`. | 80 of 80 modules accepted with the sweep off. Mux-arm patch moves the orphan rate 7.7 % → 7.2 % and **4 of 6** snapshots, refused. Default output unmoved. |
| `2026-11-06` | `RULE-18-COMPACTION.2` | `orphan_sweep_census.py --self-test` and `--attribute` over three windows, at level `none` and at `sequential`; six `--factorization-level` arms; `git status` after each run; `scripts/check_doctrines.sh` via the hook. | 16 of 16 rows. Rewrites **91.4–91.9 %**, equal mux arms **4.5–4.8 %**, proved comparison **3.3–4.1 %**, anti-collapse **0–0.1 %**, unexplained **0**. Labels reconcile with the trace line. |
| `2026-11-06` | `RULE-18-COMPACTION.1` | `scripts/orphan_sweep_census.py` over three windows and `--self-test`; `cargo fmt --check`; `cargo test --test snapshots`; `cargo test --lib gen::module`; `scripts/hygiene.sh`; `mdbook build`; `scripts/book_link_scan.py`. | Entry orphans **7.5 % to 7.7 %** of gates, gates removed **15.1 % to 18.7 %**, flops removed **2.6 % to 6.2 %**, orphans after **0 of 120 modules**. No snapshot moved. |
| `2026-11-06` | `RULE-18-COMPACTION.0` | `anvil --seed 7 --trace medium`; `scripts/check_doctrines.sh` via the hook. | `orphans=0 compacted=662`. Registration only; no `src/` change. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `RULE-18-COMPACTION.3` | `RULE-18-COMPACTION.3 — by construction is a promise about validity, and the sweep is not part of keeping it` | Decision `0129`; README principle 2 and Rule 18 narrowed. |
| `RULE-18-COMPACTION.2` | `RULE-18-COMPACTION.2 — 92 % of the dead gates are the rewrite layers, and anti-collapse is almost none` | The census gains `--attribute`. No `src/` change. |
| `RULE-18-COMPACTION.1` | `RULE-18-COMPACTION.1 — construction leaves 7.5 % of gates orphaned, and the sweep removes 15 % to 19 %` | Adds trace fields and the census. No output moved. |
| `RULE-18-COMPACTION.0` | `RULE-18-COMPACTION.0 — orphans=0 is read after a sweep, and nothing says how many it removes` | Registered on a reader's question. |

## Changelog

- `2026-11-06`: Created, measured, attributed and ruled the same day.
