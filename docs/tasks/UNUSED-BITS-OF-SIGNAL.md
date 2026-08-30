# UNUSED-BITS-OF-SIGNAL: emitted gates compute bits nobody reads

## Metadata

- Tree ID: `UNUSED-BITS-OF-SIGNAL`
- Status: `active`
- Roadmap lane: `Quality / signoff-grade emission — downstream lint cleanliness`
- Created: `2026-08-30`
- Last updated: `2026-08-30`
- Owner: repo-local workflow (opened on an owner directive to rule on an orphaned branch)

## Goal

ANVIL's emitted RTL should be **boringly clean for mainstream downstream HDL consumers**
(`README.md`). Today a large majority of emitted modules contain gates whose upper output
bits are computed and never read, which Verilator reports as `UNUSEDSIGNAL` — *"Bits of
signal are not used"*. This tree owns that gap: measure it, decide the root-cause treatment,
and close it to whatever level is ruled correct.

## The measurement that opened this tree

`2026-08-30`, `verilator --lint-only -Wall` (Verilator 5.046), 20 modules per strategy at
seed 7, default knobs:

| strategy | files with `UNUSEDSIGNAL` | warnings |
| --- | --- | --- |
| `sequential` | 18 / 20 | 513 |
| `shuffled` | 18 / 20 | 421 |
| `interleaved` (default) | 18 / 20 | 440 |
| `graph-first` | 18 / 20 | 440 |

At 40 modules on the default strategy: **36 of 40 files, 909 warnings.**

> **[CORRECTED `2026-08-30` AT `.1`, ADDITIVELY PER [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) — decision [`0119`](../decisions/0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md).**
> The real figures are **`477 / 385 / 404 / 404`** and **837**. Every cell above is over by
> exactly `2 × files-with-warnings`, because `grep -c UNUSEDSIGNAL` counts the two trailer
> lines verilator prints per warned file. **And the table has three independent columns:**
> `graph-first` is a deprecated alias for `interleaved` and the two corpora are
> byte-identical. Re-run with `python3 scripts/unused_bits_census.py --strategies all --count 20`.
> **The tree's premise is unaffected** — the problem is uniform and live on every strategy;
> what `.1` found is that it is mostly **not a narrowing problem**.]

**THIS IS A QUALITY GAP, NOT A REJECTION, AND THE DISTINCTION DECIDES THE PRIORITY.** The
shipped adapter is `verilator --lint-only` **without** `-Wall` and it accepts every one of
these files, so `README.md`'s *"a downstream tool rejecting a generated file is a generator
bug"* does not fire. `STRUCTURED-EMISSION-EXPANSION-2.1b.1a` established the lane's real
criterion — a nonzero `-Wall` **ON-vs-OFF delta** for a new surface, never absolute `-Wall`
cleanliness — and every emit surface has been held to that. So this tree is about the
**objective**, not about a broken gate.

## Non-Goals

- **Not a resurrection of `claude/silly-tu-db6046`.** Decision
  [`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md) rules
  that branch retired on four grounds and carries forward everything of its analysis that is
  still true. Its `src/ir/narrow.rs` is not in the repository and is not coming back as
  source; what it knew is in `0118`.
- **Not a default-on change.** Every comparable capability here ships opt-in behind its own
  knob at default `0.0`, DUT byte-identical. Whatever lands does the same, or it is not this
  project's shape.
- **Not a promise that zero is the target.** Decision `0118` records five pattern categories
  that no finite set of rewrites can close. What *is* achievable is `.1`'s question.

## Acceptance Criteria

- The population is characterised, not just counted: which emitted shapes produce the
  warnings, in what proportion, and which of `0118`'s five categories each falls under.
- A root-cause treatment is **ruled** from `0118`'s three options (A change the default,
  B demand-aware width selection, C per-bit liveness) on fresh evidence, with the refused
  options recorded and their reasons.
- Whatever lands is opt-in, byte-identical by default, and carries its knob, metric,
  repo-owned gate and book section to the ten-surface pattern.
- The closing measurement re-runs the table above and states what moved.

## Task Tree

- ID: `UNUSED-BITS-OF-SIGNAL`
  Status: `active`
  Goal: `Emitted RTL stops computing bits nobody reads, to whatever level is ruled achievable.`
  Children: `UNUSED-BITS-OF-SIGNAL.0`, `UNUSED-BITS-OF-SIGNAL.1`, `UNUSED-BITS-OF-SIGNAL.1a`, `UNUSED-BITS-OF-SIGNAL.2`, `UNUSED-BITS-OF-SIGNAL.3`, `UNUSED-BITS-OF-SIGNAL.4`, `UNUSED-BITS-OF-SIGNAL.4a`, `UNUSED-BITS-OF-SIGNAL.4a1`, `UNUSED-BITS-OF-SIGNAL.4a2`, `UNUSED-BITS-OF-SIGNAL.4a3`, `UNUSED-BITS-OF-SIGNAL.5`

- ID: `UNUSED-BITS-OF-SIGNAL.0`
  Status: `done`
  Goal: `Register the tree and rule on the orphaned branch that had attacked this problem, before the owner-directed deletion removes it.`
  Acceptance: `The ruling is decided on MEASUREMENT rather than on the branch's age, its own claims are re-derived rather than trusted, and everything still true in its analysis survives the deletion in a record that cites no revision -- because the revisions are about to be pruned.`
  Verification: `DONE 2026-08-30. RULED: RETIRE THE CODE, PRESERVE THE ANALYSIS, REGISTER THE PROBLEM (decision 0118). THE BRANCH'S OWN CENTRAL CLAIM WAS RE-DERIVED AND DOES NOT HOLD: it measured a strategy asymmetry over 1000 seeds -- sequential 0, shuffled 0, interleaved 14, graph-first ~8,400 -- and scoped its pass to graph-first on that basis. Measured on main today the problem is UNIFORM across all four strategies (18/20 files each; 513 / 421 / 440 / 440 warnings), and 0 against 513 is categorical rather than a sampling artifact. THAT ALSO VOIDS THE BRANCH'S OWN CHEAPEST REMEDY: its Option A was a one-line default-strategy change justified by sequential/shuffled measuring zero, and they now measure 513 and 421. TWO FURTHER GROUNDS, EACH RE-DERIVABLE: m.fanout_counts, the field its single-consumer predicate reads, DOES NOT EXIST on main (the capability does -- count_gate_fanout, node_readers -- so the predicate would be rebuilt, not ported); and narrow.rs runs as an unconditional pipeline pass, which would breach the byte-identical default that every comparable capability here honours, so even a perfect port is a NEW SURFACE rather than a merge. AGE IS EXPLICITLY NOT A GROUND and 0118 says so. WHAT SURVIVES: the four algebraic narrowing identities, the FIVE pattern categories no rewrite set can close (multi-hop cascades, Mul cross-product carry, partial-inclusion Concat slicing, variable shift amounts, mixed Slice/non-Slice consumers) and the three root-cause options -- reproduced IN FULL in 0118 rather than cited to a revision, because the revisions are being deleted and a citation that stops resolving is a retention promise this repository cannot keep. No ARCHIVE-RETRIEVAL descriptor was created, deliberately, for the same reason. THE REAL LOSS WAS NEVER THE CODE: the branch ended on "User decision still pending on A/B/C" -- a question put to an owner who was never shown it, on a branch nobody could see. [CORRECTED 2026-08-30, ADDITIVELY PER 0056, BY ATTEMPTING THE DELETION: the worktrees are NOT this repository's. git worktree remove refused both -- does not point back to .git/worktrees/ -- because they belong to a SECOND, SEPARATE CLONE of ANVIL at /Users/richarddje/Documents/github/anvil (own .git, HEAD ecda0e7 2026-07-25, 1.1 GB, clean tree, 525 commits BEHIND this main and 0 ahead), which holds both claude/* branches and the tip 2945bdb. What THIS repository had was two STALE WORKTREE ADMIN ENTRIES under its own .git/worktrees/, cross-linked to another clone's directories -- which is why git worktree list reported worktrees this repo does not own and why git worktree prune would not remove them (the directories exist). 0118's consequence sentence claimed the commits would become unreachable and be GC'd; that is FALSE and is corrected there. THE RULING IS UNTOUCHED -- grounds (a)-(d) are properties of the code and of main, not of where the objects live. EXECUTED: both branches deleted here, both stale registrations removed, residue census clean (1 worktree = the repo itself, 0 claude/* branches, no .git/worktrees, and the objects retained by the other clone). THE 1.1 GB OFF-VOLUME CLONE IS A LARGER §13 MATTER AND IS THE OWNER'S TO RULE ON -- not touched.] VERIFIED: the per-strategy table (verilator 5.046, -Wall, 20 modules x 4 strategies at seed 7) and the 40-module default run; git grep for fanout_counts on main; the merge-base and the 56/24/32 commit split; a durable-layer sweep finding no mention of narrow.rs anywhere.`
  Commit: `this UNUSED-BITS-OF-SIGNAL.0 commit`

- ID: `UNUSED-BITS-OF-SIGNAL.1`
  Status: `done`
  Goal: `Characterise the population before choosing a treatment: which emitted shapes carry the warnings, in what proportion, and which of 0118's five categories each falls under.`
  Acceptance: `A COUNT IS NOT A CHARACTERISATION, and .0 deliberately produced only a count. The 909 warnings over 40 default modules must be attributed: per gate op, per consumer shape (sole Slice[hi:0] -- the tractable case -- against the five categories 0118 records as unclosable by rewriting), and per construction strategy. THE PRODUCER MUST BE RE-RUNNABLE and must report its denominators, because a proportion computed over an unstated corpus is the shape this session met three times. THE FIRST QUESTION IT ANSWERS IS WHETHER THE TRACTABLE CASE IS EVEN THE MAJORITY: the retired branch's pass covered only single-consumer gates whose sole consumer is a Slice[hi:0], and if that shape is a small minority of today's population then options B and C are the only live ones and A/B/C is not a three-way choice at all. DO NOT WRITE A PASS IN THIS LEAF -- the ruling is .2's and it is not owed an implementation until the evidence says which option it should be.`
  Verification: `DONE 2026-08-30. THE ANSWER TO THIS LEAF'S OWN FIRST QUESTION IS NO, AND IT COLLAPSES THE A/B/C CHOICE HARDER THAN THE LEAF ANTICIPATED. Built scripts/unused_bits_census.py (record docs/toolbox/unused-bits-census.md, TOOLBOX.md section 12) and ruled the population in decision 0119. MEASURED 2026-08-30, verilator 5.046, seed 7, default knobs, 40 modules on the default interleaved strategy: 837 warnings over 40 files (36 warned), 39032 signals declared. THE POPULATION IS NOT A NARROWING POPULATION: 600 of 837 (71.7 %) are `Signal is not used` -- read NOWHERE -- which no width rewrite addresses in any form, against 237 (28.3 %) read only in part. Within all 837 the sole-Slice[hi:0] shape the retired branch's pass covered is 71 (8.5 %); a sole Slice[hi:lo] with lo>0 is 153 (18.3 %); several select consumers 13 (1.6 %). THE NUMBER THE RULING ACTUALLY NEEDS IS THE CROSS-TAB 0118 IMPLIES BUT NEVER TAKES -- shape AND an op its identity table covers exactly -- and it is 46 of 837, 5.5 %. So the retired pass, ported perfectly onto today's IR, would address one warning in eighteen. Per-strategy at n=20: sequential 477 (66.2 % dead, 4.6 % rewritable), shuffled 385 (66.2 %, 5.2 %), interleaved 404 (70.5 %, 5.2 %). Driver-side blockers measured at n=40: Mul cross-product carry 43, partial-inclusion Concat 20, variable shift 3; cascade opportunity 111 operands. THREE CORRECTIONS TO .0 AND 0118, ALL ADDITIVE PER 0056 AND ALL RE-DERIVED RATHER THAN ESTIMATED. (i) THE COUNTS WERE INFLATED BY A COUNTING RULE: every cell of 0118's table is over by exactly 2 x files-with-warnings, because grep -c UNUSEDSIGNAL counts verilator's two per-file trailer lines as warnings -- 513/421/440/440 are really 477/385/404/404 and 909 is really 837. Re-derived directly on the same corpus: grep -c UNUSEDSIGNAL = 909, grep -c '^%Warning-UNUSEDSIGNAL' = 837, 36 warned files, 909-837 = 72 = 2x36. (ii) THERE ARE THREE CONSTRUCTION STRATEGIES, NOT FOUR: graph-first is a DEPRECATED ALIAS for interleaved (one match arm in src/gen/module.rs), and its 20 emitted .sv files are BYTE-IDENTICAL to interleaved's -- only manifest.json differs. 0118's fourth column is its third measured twice, so the 440/440 pair that reads as corroboration is a duplicate. This SHARPENS ground (a) rather than weakening it: the branch scoped its pass to an implementation this repository RETIRED for producing 13-27 % orphan gates, not to one that drifted. (iii) 0118'S FIVE CATEGORIES ARE NOT A PARTITION of the warning population and this tree's acceptance criterion cannot be satisfied as literally worded -- cat 5 describes signals that are NEVER warned, cat 1 is a property of the fixpoint, cats 2/3/4 sit on the driver side. The census reports what it can attribute and says so in its own output rather than manufacturing five buckets. The criterion is NOT rewritten (0041 non-license 1); what was delivered in its place is recorded here and in 0119. WHAT MAKES THE NUMBERS TRUSTWORTHY IS AN ORACLE, NOT A PARSER: the census independently predicts verilator's verdict for every signal in both classes and ABORTS AT EXIT 2 on any disagreement in either direction, before a single figure is printed. THAT FLOOR FIRED ON THE FIRST REAL CORPUS AND FOUND A DEFECT IN THIS INSTRUMENT -- the first draft excluded both port directions, which is right for an output and WRONG for an input (mod_7_0003.sv, i_4); rows S14/S15 now assert both halves against verilator. Op names are DERIVED from src/emit/sv.rs's gate_kind_name arms and format! name minters on every run, never copied, and an unknown prefix is a hard failure that names the derived set. FLOORS at exit 2 on an empty corpus and on zero warned signals, because a comfortable zero is what a broken harness reports. CHECKS RUN: --self-test 23/23 rows ok; scripts/check_doctrines.sh green; cargo check --all-targets green; the census re-run at n=40 and at n=20 x 4 strategies; both decision cards' reverify: fields executed through scripts/reverify_run.py (0118 ok, 0119 ok) and 0119's falsified in both legs. NO src/ CHANGE.`
  Commit: `this UNUSED-BITS-OF-SIGNAL.1 commit`

- ID: `UNUSED-BITS-OF-SIGNAL.1a`
  Status: `done`
  Goal: `Answer whether .1's findings survive a change of seed and a change of knobs, and correct the instrument's stated limits with what that shows.`
  Acceptance: `.1 PUBLISHED ITS POPULATION FROM ONE SEED AT DEFAULT KNOBS, and a seed sweep never leaves the knob corner (the point scripts/hunt_sweep.py exists to make). Two axes, and the leaf owes an honest answer on each rather than a reassurance. SEED: re-run the census at several fresh seeds and state whether the ORDERING .1 published as its stable claim -- dead > sole_slice_offset > sole_slice_lsb -- holds, with the spread of the headline proportions. KNOBS: run it at every curated preset and report what happens, INCLUDING the presets where it cannot run at all; a floor that fires is a result, not a gap to hide. If the disagreements are one-directional, say which direction and what that means for every number already published. THEN CORRECT WHAT IS UNDERSTATED: the toolbox record's honest limits name a (seed, count, strategy) triple and omit KNOBS, which is the axis that actually stops the instrument. DO NOT WIDEN THE PARSER IN THIS LEAF -- recording a bounded instrument's bound is the deliverable; extending its reach is .3's call if .3 needs it.`
  Verification: `DONE 2026-08-30. THE FINDINGS HOLD, THE EVIDENCE IS NOW WIDER THAN THE CLAIM, AND ONE PUBLISHED LIMIT WAS UNDERSTATED. RE-DERIVE: the census re-run at the published settings is BYTE-IDENTICAL to .1's output, including corpus regeneration -- both the n=40 default run and the n=20 x 4 strategies run. SEED AXIS, --count 40 default strategy: seed 1 = 856 warnings / 570 (66.6 %) read nowhere / 47 (5.5 %) rewritable; seed 42 = 1015 / 685 (67.5 %) / 50 (4.9 %); seed 999 = 776 / 524 (67.5 %) / 39 (5.0 %); against .1's seed 7 = 837 / 600 (71.7 %) / 46 (5.5 %). THE ORDERING 0119 STAKES ITS STABILITY ON -- dead > sole_slice_offset > sole_slice_lsb -- HOLDS ON ALL FOUR, and the rewritable fraction sits in a 4.9-5.5 % band the single seed could not have shown. KNOB AXIS, the four curated presets at --count 20 seed 7, which is the corner a seed sweep never leaves: arithmetic-heavy RUNS and strengthens the finding (74.5 % read nowhere, 5.3 % rewritable); structured-emission-max, deep-hierarchy and sv2023-upopts each TRIP THE ORACLE FLOOR at exit 2 and publish nothing -- case_mux under the structured-emission surfaces, multi-module files where a name is not unique, and the __u soft-union overlay respectively. THREE OF FOUR REFUSING IS THE INSTRUMENT WORKING: a regex census without the oracle would have printed a number for each. EVERY DISAGREEMENT MEASURED, HERE AND AT .1, IS MISSED-ONLY -- the parse credits a read verilator finds none for, so where it is wrong the census UNDER-COUNTS and cannot invent a warning, which makes every published figure a LOWER BOUND. Both directions are reachable, so the floor now REPORTS the direction it saw rather than asserting the reassuring one, and rows S16/S17 construct one of each. CORRECTED WHAT WAS UNDERSTATED: the toolbox record's honest limits named a (seed, count, strategy) triple and OMITTED KNOBS, which is the axis that actually stops the instrument; knobs are now the first honest-limit bullet and 0119 carries the corroboration additively per 0056. THE PARSER WAS DELIBERATELY NOT WIDENED -- a bounded instrument that knows its bound is worth more than one that guesses past it, and extending its reach is .3's call if .3 needs it. CHECKS RUN: --self-test 25/25 (up from 23); the byte-identity comparison against .1's two published runs; three fresh seeds; four presets; a no-regression re-run on the default corpus (837 / 46 unchanged); 0119's reverify re-executed; scripts/check_doctrines.sh. NO src/ CHANGE.`
  Commit: `this UNUSED-BITS-OF-SIGNAL.1a commit`

- ID: `UNUSED-BITS-OF-SIGNAL.2`
  Status: `pending`
  Goal: `Rule the root-cause treatment for the NARROWING population, on .1's evidence rather than on 0118's framing, and record the refused options with their reasons.`
  Acceptance: `THE POPULATION THIS LEAF RULES ON IS 28.3 % OF THE WARNINGS, NOT ALL OF THEM -- .1 measured that, and a ruling written as though it closed the problem would be false on arrival. Options A/B/C come from 0118: A (change the default strategy) is already recorded void and stays refused; B (demand-aware width selection) and C (per-bit liveness) are live. The ruling must state, for whichever it picks, the SHARE OF THE 837 it reaches -- at most 237, and 46 if it is the retired branch's shape alone -- and must not quote a figure .1 did not measure. Whatever lands after this ruling is opt-in behind its own knob at default 0.0, DUT byte-identical, and carries its metric, repo-owned gate and book section to the ten-surface pattern. DO NOT WRITE THE PASS IN THIS LEAF: this leaf produces the ruling and the shape, and the implementation is its child.`
  Verification: `pending`
  Commit: `pending`

- ID: `UNUSED-BITS-OF-SIGNAL.3`
  Status: `done`
  Goal: `Root-cause the DOMINANT class: 71.7 % of the warnings are signals the emitted text reads nowhere, while ANVIL's own Rule-18 audit reports orphans=0 for the very same module.`
  Acceptance: `TWO MEASUREMENTS OF THE SAME WORD DISAGREE AND THE GAP IS UNMEASURED. Established at .1 and re-derivable in three commands: mod_7_0000 at seed 7 is BYTE-IDENTICAL between a --count 1 run and the census corpus; that run logs orphans=0 compacted=662 nodes=1674 from count_orphan_gates after compact_node_ids; and verilator reports 27 'Signal is not used' plus 10 partial on that exact file. count_orphan_gates is an IR ONE-HOP-OPERAND predicate (src/gen/module.rs) and 'referenced in the emitted text' is a different one; nothing in the repository compares them. THE LEAF MUST FIRST DECIDE WHICH PREDICATE IS RIGHT rather than assume the IR is -- an emitted wire nothing reads is a real quality defect whatever the IR calls it. THE OBVIOUS HYPOTHESIS IS THAT SOME EMITTED FORM DROPS AN OPERAND REFERENCE (render_gate folds a Constant Slice to a literal; the always_comb case/casez emitters render value/wild operands as case LABELS), so a node can be IR-reachable and text-unreferenced at once -- BUT THAT IS A HYPOTHESIS THIS LEAF OWES A MEASUREMENT, not a finding. Do not write a fix before the count is attributed to emitted forms. Note the historical resonance without asserting it: the RETIRED graph-first strategy was deleted for producing 13-27 % orphan gates, and the dominant class today is signals nothing reads.`
  Verification: `DONE 2026-08-30. THE CLASS IS ONE EMITTED FORM AND THIS LEAF'S OWN HYPOTHESIS WAS WRONG. Built scripts/dead_signal_attribution.py (record docs/toolbox/dead-signal-attribution.md, TOOLBOX.md section 12) and ruled in decision 0120. MEASURED 2026-08-30, verilator 5.046, 40 modules ONE PER SEED at seeds 1-40, default knobs: 907 UNUSEDSIGNAL warnings over 39139 declared signals, 591 read nowhere (65.2 %) and 316 read in part (34.8 %). OF THE 591: 586 (99.2 %) are gate nodes EVERY ONE of whose IR readers is a STATICALLY FOLDED case_mux or casez_mux (case_mux 310, casez_mux 284); 0 have a live reader; 5 are flop Q registers, which are not gate nodes and are outside count_orphan_gates population by construction. THE MECHANISM IS render_static_structured_gate (src/emit/sv.rs): a CaseMux/CasezMux/ForFold whose DECISION OPERAND -- operand 0, the selector or the fold source -- is a Constant is resolved AT EMIT TIME, and the emitter prints only the surviving arm or a literal and NAMES NO OTHER OPERAND. Those arms are ordinary gates: interned, validated, declared, driven by their own assign, read by nobody -- and still listed in the CaseMux operand vector, which is exactly what count_orphan_gates asks about, so it reports 0. 1296 of 3720 emitted structured gates are statically folded (case_mux 679/1472, casez_mux 600/1382, for_fold 17/866). WHICH PREDICATE IS RIGHT: NEITHER IS WRONG AND THE REPOSITORY WAS READING ONE AS IF IT ANSWERED THE OTHER. count_orphan_gates correctly audits the CONSTRUCTION claimed-set over the IR operand graph -- what Rule 18 has always meant; verilator audits the EMITTED TEXT. For this tree objective the TEXT predicate is the right one and nothing measured it. THE HYPOTHESIS IN THIS LEAF ACCEPTANCE AND IN book/src/by-construction.md IS REFUTED, cheaply and structurally: render_gate folding a Constant Slice, and the casez pattern/wild-mask operands, BOTH CONSUME Constant NODES (render_casez_pattern asserts it outright), and a constant is never declared as a wire, so neither can produce a warned signal at all. The real form is a THIRD one neither named. count_orphan_gates IS CORROBORATED RATHER THAN ECHOED: of 37797 gate nodes, 793 have no node-to-node IR reader -- an UPPER BOUND, since node_drivers omits flop D, drive-root and instance-input consumers -- and ZERO of those 793 are text-dead, so every one is read in the text, hence non-node-consumed, hence used. WHAT MAKES THE JOIN SOUND: the IR and the artifact come from ONE anvil-mcp session (analyze query=node_drivers plus resources/read anvil://artifact/<run_id>/sv), so there is no did-the-corpus-match assumption; and the node-to-name join is VERIFIED per file on op prefix AND width, not replayed -- because analyze gate_op_str collapses ForFold sub-kinds while the emitter mints them, so a replayed name is wrong for exactly that family (measured: 32 of 1438 names on mod_7_0000) and right for every other. TWO INDEPENDENT DERIVATIONS OF THE FOLD AGREE EXACTLY: the IR condition and the emitted assign-vs-always_comb shape, 1296 of 1296 folded emit as plain assign and 0 of 2424 live ones do. CROSS-CHECKED AGAINST THE OTHER INSTRUMENT ON THE IDENTICAL CORPUS: unused_bits_census.py --corpus reports 907 / 591 / 316, the attribution own denominators to the unit, and 0119 ordering claim (dead > sole_slice_offset > sole_slice_lsb, here 591 > 224 > 78) holds on this structurally different corpus construction. HONEST LIMIT, AND IT IS A PROPERTY OF A SHIPPED SURFACE: MCP analyze regenerates from (seed, knobs) with a fresh Generator, so it reaches MODULE INDEX 0 ONLY and the corpus must be one module per seed; the attribution cannot be taken over 0119 multi-module corpus, and the dead share reads 65.2 % here against that construction 66.6-71.7 % band. CHECKS RUN: --self-test 21/21 (D3d records the join blind spot -- a swap of two nodes identical in op AND width -- as a measured row rather than a claim of totality); the 40-seed run; unused_bits_census.py --corpus on the same corpus; 0120 reverify executed through scripts/reverify_run.py and ALL FOUR LEGS FALSIFIED via scripts/negative_control.sh (leg 2 needed /g because apply slurps with perl -0777 -- the trap TOOLBOX.md section 6 records, met live); cargo check --all-targets; scripts/check_doctrines.sh. NO src/ CHANGE.`
  Commit: `this UNUSED-BITS-OF-SIGNAL.3 commit`

- ID: `UNUSED-BITS-OF-SIGNAL.4`
  Status: `done`
  Goal: `Rule what to do about a statically folded structured gate whose losing arms stay emitted, now that .3 has attributed 99.2 % of the read-nowhere class to exactly that form.`
  Acceptance: `THE ATTRIBUTION IS DONE AND THE RULING IS NOT, AND THIS LEAF MUST NOT INHERIT .3's ANSWER AS A DECISION. Three options and 0120 (d) refuses to pick between them: (i) do not statically fold a resolvable structured gate at all -- the arms stay referenced and the emitted text keeps a case block whose selector is a constant, which some downstream tools will themselves warn about; (ii) fold and PRUNE, so the losing arms leave the IR before emission -- but pruning after construction is the emission-time tree-shake book/src/by-construction.md records as REJECTED (option beta, generate-then-filter), so this option must either be argued past that rejection or refused by it, and that argument is the leaf real work; (iii) leave emission alone and make the AUDIT honest -- a text-level predicate beside count_orphan_gates, which fixes the measurement and not the artifact. THE LEAF MUST STATE, FOR WHICHEVER IT PICKS, THE SHARE OF THE 591 IT REACHES and must not quote a figure .3 did not measure. Whatever lands is opt-in behind its own knob at default 0.0, DUT byte-identical, and carries its metric, repo-owned gate and book section to the ten-surface pattern. A SECOND, SMALLER FORM IS ALREADY REGISTERED AND UNATTRIBUTED: 5 of the 591 are flop Q registers nothing reads, which no existing audit sees because count_orphan_gates counts gates. Rule on it or defer it explicitly; do not let it fall out. DO NOT WRITE THE PASS IN THIS LEAF: this leaf produces the ruling and the shape, and the implementation is its child.`
  Verification: `DONE 2026-08-30. RULED IN DECISION 0122, AND THE LEAF'S OWN THREE-OPTION FRAMING DID NOT SURVIVE IT: there is a FOURTH option, it is the one this project's doctrine already prescribes, and finding it means the generate-then-filter rejection never had to be argued past. THE RULING -- CONSTRAIN THE DECISION OPERAND AT CONSTRUCTION. In all six structured builders the decision operand is bound BEFORE the arms vector (let sel = build_cone(...) then let datas = (0..n_arms).map(...)), so matches!(m.nodes[sel], Node::Constant{..}) -- which is EXACTLY the emitter's fold condition constant_value(m, operands[0]).is_some() -- is decidable one statement before the first arm exists. Constrain sel there and no arm that will be dropped is ever built: nothing is produced-then-filtered, no liveness set is computed over a finished IR, and the test is one node and O(1). That is alpha, not beta, and it is the same move as the two alpha precedents book/src/by-construction.md already lists (forcing the Mux selector to 1 bit; picking hi/lo within [0,K) of an already-chosen source). AND IT IS PARITY WITH AN EXISTING SIBLING RATHER THAN A NEW DISCIPLINE, which is the sharpest fact this leaf found: build_case_mux_pool_only / build_casez_mux_pool_only / build_for_fold_pool_only ALREADY build that operand with pick_terminal_dep_bearing, which filters !e.deps.is_empty() while node_deps gives Node::Constant => DepSet::new() -- so it STRUCTURALLY CANNOT return a Constant and the pool-only lane cannot produce a folded gate at all; the recursive and frame lanes pass an unconstrained build_cone, whose pick_terminal base case MINTS A FRESH CONSTANT whenever terminal_reuse_prob misses. Two siblings disagree about one operand and only one has the property. THE PREDICATE IS THE EMITTER'S, NOT THE SIBLING'S STRONGER ONE, and the difference is load-bearing twice: deps.is_empty() also catches an all-constant Gate that the emitter does NOT fold, so adopting the emitter's exact condition (1) CLOSES the argument -- the emitter folds iff operand 0 is a Constant, the generator guarantees operand 0 is never a Constant, therefore nothing folds -- and (2) keeps the swap free at the very audit this tree is about, because a declined Constant is not a Node::Gate and is never declared as a wire, so it strands no orphan gate, whereas declining a Gate would trade this tree's defect for count_orphan_gates'. OPTION (i) REFUSED ON THREE INDEPENDENT GROUNDS, none of them preference. The fold is the RECORDED REMEDY for a measured Icarus defect (SIGNOFF-SURFACE-EXPANSION.3, 2026-06-05: constant-controlled structured blocks leave Icarus an always_comb with no effective sensitivity, and tool_matrix --iverilog-compile treats warnings as failures), so (i) trades a -Wall-only Verilator QUALITY warning for an ACCEPTANCE-column failure in a repo-owned gate -- the wrong direction on this tree's own opening argument, which is that this class is a quality gap and not a rejection. Three shipped decision-backed surfaces (0028 eighth, 0029 ninth, 0044 qualifiers) define their candidate set as a gate for which render_static_structured_gate returns None, so (i) silently widens all three at once. And it would not close the class anyway -- it keeps the arms referenced by re-introducing the construct a strict frontend already complained about. OPTION (ii) REFUSED BY the option-beta rejection rather than argued past it: pruning losing arms after construction IS beta applied to a narrower population, with every property the book rejects it for present, and (iv) removes any need to weaken a load-bearing doctrine for a prize this size. OPTION (iii) REFUSED AS AN ALTERNATIVE AND ADOPTED AS A BY-PRODUCT: as framed it fixes the measurement and not the artifact, and the objective is the artifact. Its prose half is already discharged (book/src/by-construction.md, corrected at .3). Its surviving telemetry half is NOT that a metric lies -- num_case_mux_blocks / num_casez_mux_blocks / num_for_fold_blocks are documented as blocks BUILT and count precisely that, which is also the right quantity for the knob-firing check USER_GUIDE.md and book/src/knobs.md use them for. What NOTHING counts is how many of those constructions EMIT NO BLOCK AT ALL: .3 measured 1296 of 3720 (34.8 %) with an external instrument, and that figure is unavailable from ANVIL's own surfaces. It is also exactly the counter the ten-surface pattern owes the new knob, so (iii)'s residue lands THROUGH the treatment rather than beside it -- one mechanism, never two. REACH, in .3's own figures with the single derived number labelled as derived: the constraint removes the CAUSE of the 586, which is 99.2 % of the read-nowhere class and 586/907 = 64.6 % of all UNUSEDSIGNAL on that corpus (a ratio of two of .3's figures, NOT a new measurement). It reaches NONE of the 316 Bits of signal are not used -- .2's class, disjoint -- and none of the 5 flop Q. ACCEPTED LIMIT STATED RATHER THAN LEFT IMPLIED: at default 0.0 the knob changes nothing, so the 586 remain in default output until someone rules the default should move; the reach above is not a claim about default artifacts. THE 5 FLOP Q ARE DEFERRED EXPLICITLY AND WITH AN OWNER, not into silence: 0.8 % of the class, cause UNATTRIBUTED, and ruling now would repeat precisely what .3's own acceptance forbade -- do not write a fix before the count is attributed to an emitted form. Registered as .5, whose FIRST job is attribution and not a fix. .4a registered for the implementation and inherits the shape: a knob at default 0.0, DUT byte-identical at the default so tests/snapshots.rs is untouched by the landing commit, the constraint on the decision operand of CaseMux/CasezMux/ForFold in the recursive and frame builders using the emitter's own condition, the static-fold counter, a repo-owned tool_matrix gate and a book section. NO PASS WRITTEN IN THIS LEAF, per its own acceptance. CHECKS RUN: cargo check --all-targets green; cargo test green under scripts/ram_guard.sh (17 suites, 0 failed, including tests/snapshots.rs); 0122's reverify executed through scripts/reverify_run.py; ALL SIX LEGS FALSIFIED with scripts/negative_control.sh probe on a tree left clean afterwards. LEG 6 DID NOT FIRE ON THE FIRST ATTEMPT AND WAS ROOT-CAUSED RATHER THAN WORKED AROUND: the emitter condition occurs TWICE (the CaseMux and CasezMux arms), so a first-match substitution left the second occurrence satisfying the grep and the probe read silent -- the perl -0777 /g trap TOOLBOX.md section 6 records and that .3 met on its own leg 2, met again here. scripts/check_doctrines.sh green. NO src/ CHANGE.`
  Commit: `this UNUSED-BITS-OF-SIGNAL.4 commit`

- ID: `UNUSED-BITS-OF-SIGNAL.4a`
  Status: `active`
  Goal: `Deliver 0122's ruling to the ten-surface pattern: the construction-time constraint and its knob, the static-fold counter, the repo-owned gate and the closing measurement.`
  Children: `UNUSED-BITS-OF-SIGNAL.4a1`, `UNUSED-BITS-OF-SIGNAL.4a1a`, `UNUSED-BITS-OF-SIGNAL.4a1b`, `UNUSED-BITS-OF-SIGNAL.4a2`, `UNUSED-BITS-OF-SIGNAL.4a3`

- ID: `UNUSED-BITS-OF-SIGNAL.4a1`
  Status: `done`
  Goal: `Land the constraint itself: a knob at default 0.0 that stops the recursive and frame builders from giving a CaseMux / CasezMux / ForFold a Constant decision operand, so no arm that will be dropped is ever built.`
  Acceptance: `THE PREDICATE IS THE EMITTER'S OWN AND THE ARGUMENT MUST STAY CLOSED. Use the emitter's exact condition -- operand 0 is a Node::Constant, matching constant_value(m, operands[0]).is_some() -- and NOT the pool-only sibling's stronger !deps.is_empty(), because the stronger one also rejects an all-constant Gate the emitter is happy with and, worse, declining a Gate strands an orphan gate and trades this tree's defect for count_orphan_gates'. A declined Constant costs nothing: it is not a Node::Gate and is never declared as a wire. THE SITES ARE THE THREE RECURSIVE BUILDERS in src/gen/cone/motifs.rs, which the frame lane also calls, and NOT the pool-only three -- but VERIFY that structural claim rather than trusting 0122: assert in a test that the pool-only lane cannot produce a folded gate, so the asymmetry the ruling rests on is checked and not remembered. OPT-IN AND BYTE-IDENTICAL: default 0.0, and tests/snapshots.rs MUST be untouched by the landing commit -- an accepted snapshot here is a defect, not an intended output change. THE KNOB EARNS ITS TEST AT 1.0, NOT AT THE DEFAULT: a default-off knob is trivially byte-identical, so the leaf owes a test that RAISES it and asserts the property directly over the IR -- no structured gate has a Constant operand 0 -- across several seeds, plus the reproducibility guarantee at the raised value. Carry the knob to USER_GUIDE.md, book/src/knobs.md and every ENUMERATION-PARITY-fenced list it belongs to. DO NOT LAND THE COUNTER, THE GATE OR THE MEASUREMENT HERE -- .4a2 and .4a3 own them.`
  Verification: `DONE 2026-08-30. LANDED, AND THE LEAF'S OWN ACCEPTANCE CAUGHT TWO OVERSTATEMENTS IN 0122 -- which is exactly what it was written to do (VERIFY that structural claim rather than trusting 0122). WHAT LANDED: knob dynamic_decision_operand_prob (KnobId::DynamicDecisionOperandProb, steer category selectors, knob_group block_motif), default 0.0, CLI flag, config override, range validation; and a helper in src/gen/cone/motifs.rs applied to the decision operand of the three RECURSIVE builders (build_case_mux_recursive, build_casez_mux_recursive, build_for_fold_recursive), which the frame lane also calls. THE PREDICATE IS THE EMITTER'S OWN, Node::Constant, matching constant_value(m, operands[0]).is_some() -- NOT the stronger !deps.is_empty(), because that also rejects an all-constant Gate the emitter does not fold and, worse, declining a Gate would strand an orphan gate. THE GUARD ORDER IS LOAD-BEARING AND DELIBERATE: prob <= 0.0 returns first, so the default draws NOTHING from the RNG (the aggregate_array_prob idiom) and DUT output is byte-identical -- tests/snapshots.rs is untouched by this commit, which is the oracle, not a claim; the Constant check comes before the roll, so recorded attempts are opportunities rather than every structured gate; and exclude is HONOURED, unlike the pool-only callers which have none in scope. FINDING 1, AND IT CORRECTS 0122 (c): THE CONSTRUCTION-TIME CONSTRAINT IS NECESSARY BUT NOT SUFFICIENT. finalize_generated_module runs ANVIL's own downstream-clean proof passes AFTER every builder, and a decision operand that is structurally dep-bearing but SEMANTICALLY constant is canonicalized into a Node::Constant there, re-creating the emitter's fold condition. ROOT-CAUSED BY NEGATIVE CONTROL RATHER THAN INFERRED, and the first three inferences were WRONG: disabling fold_proven_gates alone did not silence it, nor flatten_posthoc_associative_gates, nor fold_mixed_associative_constants, nor merge_equivalent_gates, nor the first three together -- all FOUR together do. The causes are REDUNDANT, which is why one-at-a-time bisection reported not-it four times and would have been read as exoneration. MEASURED end to end over 3 motifs x 3 strategies x 8 seeds: 258 -> 5 foldable structured gates, a 98.1 % reduction. Registered as .4a1a. FINDING 2, AND IT CORRECTS 0122 (d): THE POOL-ONLY SIBLING IS RETIRED, so parity overstates it and the honest word is precedent. cone::build_graph_first -- the only path to grow_pool_one_unit and hence to build_case_mux_pool_only / build_casez_mux_pool_only / build_for_fold_pool_only -- has ZERO callers, because ConstructionStrategy::GraphFirst routes to Interleaved. What survives is stronger than what is withdrawn: pick_terminal_dep_bearing is live and load-bearing (throughout src/gen/hierarchy.rs and in module.rs's drive-root repair) and the bridge is ALREADY asserted by an existing test, pick_terminal_dep_bearing_rejects_constants, whose own comment names this class -- Regression guard for the 2'h2 == 2'h2 constant-select defect observed in sample output. This repository has fixed this exact class once before, at a different site. A PROCESS NOTE WORTH CARRYING: an early probe printed zero and looked like proof; the probe had been inserted into build_casez_mux_pool_only, whose body is BYTE-IDENTICAL to the recursive builder's and comes first in the file, so a first-match substitution hit the dead lane. A zero from an instrument that was never wired to the subject is the empty-comparison failure, and the denominator is what exposed it. TESTS, TWO AND DELIBERATELY AT DIFFERENT LEVELS: src/gen/cone.rs dynamic_decision_operand_never_builds_a_constant_decision_operand asserts the property WHERE IT IS DECIDABLE -- directly on the three builders, 0 constant decision operands at 1.0 over 8 seeds, with a knob-off control that must be nonzero or the assertion is vacuous; tests/pipeline.rs dynamic_decision_operand_reduces_static_folds_end_to_end asserts the measured REDUCTION (258 -> 5) plus IR validity and byte-reproducibility AT THE RAISED VALUE, and carries the same non-vacuity floor. A whole-pipeline assertion of elimination would have been false, and could not have told this constraint failing apart from the proof passes acting. 0122's reverify leg 1 WENT RED ON THIS COMMIT and correctly so: it pinned the selector and arms as ADJACENT lines and the constraint call sits between them; the window moved -A1 -> -A2, the ordering assertion is unchanged, and the change is recorded in 0122 (C) rather than made silently. CHECKS RUN: cargo check --all-targets; cargo test (17 suites, 0 failed, incl. tests/snapshots.rs -- byte-identity at the default); scripts/hygiene.sh and scripts/book_gate.sh on CI's pinned toolchains; scripts/check_doctrines.sh (13/13); 0122's reverify re-executed and leg 1 re-falsified through scripts/negative_control.sh after the widening. [CORRECTED 2026-08-30 AT .4a1b, ADDITIVELY PER 0056: THE PASS ATTRIBUTION ABOVE IS WRONG -- THE CAUSES ARE TWO, NOT FOUR. fold_proven_gates and merge_equivalent_gates are each individually sufficient; flatten_posthoc_associative_gates and fold_mixed_associative_constants are NOT causes, and disabling exactly the first two reaches the same 369/0 as disabling all four. The OBSERVATION here is untouched (no single disable helps, all four together silence it) and 258 -> 5 re-derives unchanged; only the attribution was wrong, and it was an INFERENCE from disable-one presented as a root-cause. Producer: scripts/static_fold_pass_attribution.py; ruling 0122 (D).] DOCS: USER_GUIDE.md flag table + monotonicity note, book/src/knobs.md new section, book/src/by-construction.md corrected with the measured result and the retired-sibling wording.`
  Commit: `this UNUSED-BITS-OF-SIGNAL.4a1 commit`

- ID: `UNUSED-BITS-OF-SIGNAL.4a1a`
  Status: `pending`
  Goal: `Rule the residue .4a1 measured: a decision operand that is structurally dep-bearing but semantically constant is canonicalized into a Node::Constant by the post-construction proof passes, re-creating the emitter's fold condition after every builder has finished.`
  Acceptance: `THE CAUSE IS MEASURED AND THE TREATMENT IS NOT, AND THIS LEAF MUST NOT INHERIT .4a1's NUMBER AS A DECISION. Established at .4a1 by negative control and CORRECTED at .4a1b (0122 (D)): the causes are TWO -- fold_proven_gates and merge_equivalent_gates, each individually sufficient -- and flatten_posthoc_associative_gates / fold_mixed_associative_constants are NOT causes and are OUT OF THIS LEAF'S SCOPE. Disabling exactly the two reaches the same 369/0 as disabling all four. A ruling that names one pass is still wrong; a ruling that names four would now be wrong in the other direction. Residue 5 of 258 on that fixture; STATE THE SHARE ON THE REAL CORPUS rather than reusing the fixture number, because .4a1's fixture forces one block motif at a time at probability 1.0 and is not the default population. THREE OPTIONS AND THE LEAF OWES THE ARGUMENT: (i) re-establish the property AFTER the proof passes, which is a post-hoc rewrite and must be argued against the same generate-then-filter rejection 0122 (b) refused option (ii) by -- note it substitutes an OPERAND rather than discarding a computed live set, which may or may not survive that test; (ii) make the constraint semantic at construction, which 0122 (A) already notes is structurally incomplete because the proof BECOMES VISIBLE LATE -- src/gen/module.rs says so in its own comment -- so a construction-time semantic check cannot be total; (iii) have the proof passes clean up after themselves: a pass that makes a selector constant is the pass that orphans the arms, so folding the whole structured gate, or declining that particular canonicalization, keeps the invariant local to the pass that breaks it. RULE, DO NOT JUST REPORT. Whatever lands stays opt-in under .4a1's knob and DUT byte-identical at default 0.0.`
  Verification: `pending`
  Commit: `pending`

- ID: `UNUSED-BITS-OF-SIGNAL.4a1b`
  Status: `done`
  Goal: `Re-derive every finding .4 and .4a1 published, and correct what does not hold.`
  Acceptance: `THE TRIGGER IS AN OWNER QUESTION, NOT A FAILING GATE, AND THAT IS THE POINT: nothing in the repository reads a claim published in prose (DOCTRINE_ENFORCEMENT.md section 9), so a wrong root-cause survives every green gate. RE-RUN THE PRODUCERS, DO NOT RE-READ THE PROSE: 0122's reverify, the two tests, the scoped census, and the callers derivation. WHERE A CLAIM IS X CAUSES Y, THE EXPERIMENT MUST DISCRIMINATE -- .4a1's disable-one sweep does not separate two causes from four, and the leave-one-active sweep it needed must be measured as a COUNT, because the repository's own test asserts a REDUCTION and a reduction moves both arms. PROMOTE THE PRODUCER: a corrected number whose only leg is prose is the defect being corrected, one revision later. CORRECT ADDITIVELY per 0056 -- no landed sentence rewritten.`
  Verification: `DONE 2026-08-30. FOUR OF FIVE FINDINGS HOLD; ONE WAS WRONG AND IS CORRECTED ADDITIVELY IN 0122 (D). RE-DERIVED UNCHANGED: 0122's reverify (6 legs, exit 0); the end-to-end measurement 258 -> 5, byte-for-byte the same line; the unit test 0 constant decision operands at the builders; build_graph_first still has ZERO callers in src/ tests/ examples/; the stale-claim census 5 -> 0 scoped ':!docs/tasks/'. WRONG: the PASS ATTRIBUTION. .4a1 published four redundant causes; measurement says TWO -- fold_proven_gates and merge_equivalent_gates are each INDIVIDUALLY sufficient (only-that-pass-active leaves treated 5), while flatten_posthoc_associative_gates and fold_mixed_associative_constants leave treated 0 and are NOT causes. Disabling exactly the two reaches 369/0, identical to disabling all four. THE OBSERVATION .4a1 ACTUALLY MADE IS UNTOUCHED -- no single disable helps, all four together silence it -- and that observation is consistent with two causes and with four, which is exactly why it could not be read as an attribution. TWO BAD EXPERIMENTS, TWO WRONG ANSWERS, AND THE SECOND IS THE ONE WORTH CARRYING. (1) disable-one was an INFERENCE presented as a root-cause. (2) The leave-one-active sweep that would have settled it was then run against the repository's own PASS/FAIL test, which asserts treated < control; disabling a cleanup pass moves BOTH arms (control ranges 258 -> 369), so the test is green at residue 5 and at 0 alike and the sweep reported no pass is sufficient -- a THIRD wrong answer delivered by a passing test. THE RULE: a verdict cannot attribute, because a pass/fail oracle collapses the two arms it is meant to separate; measure the COUNT under each candidate. WHY THE TRAP IS CONVINCING: these passes both CREATE members of the class (making an operand constant) and DESTROY members (folding a foldable gate away), so an experiment watching one arm mistakes the second effect for the first. PROMOTED, because a corrected number whose only leg is prose is the defect one revision later: scripts/static_fold_pass_attribution.py (record docs/toolbox/static-fold-pass-attribution.md, TOOLBOX.md section 12 row), reporting every configuration as the measured (control, treated) pair and FLOORING at exit 2 when a configuration prints no measurement -- a missing number and a measured 0 are the same character and opposite facts, and four rows here are legitimately 0. Its --self-test is 5 rows, including that every candidate is named inside finalize_generated_module (DERIVED from that function, not remembered) and that restore is DELEGATED to negative_control.sh rather than hand-rolled. NOTHING CAUGHT THIS BUT THE OWNER ASKING, which is section 9's blind spot landing on a record that claimed to have root-caused something. CHECKS RUN: scripts/static_fold_pass_attribution.py --self-test (5/5) and the full 10-configuration run plus the minimal-set confirmation; cargo test --test pipeline and --lib for the two knob tests; scripts/check_doctrines.sh (13/13, incl. ENUMERATION-PARITY over the new TOOLBOX row and its record, and LIVE-DOC-CONTAINMENT after bumping docs/toolbox/ index_entries 106 -> 107); tree verified clean after every mutation. NO src/ CHANGE.`
  Commit: `this UNUSED-BITS-OF-SIGNAL.4a1b commit`

- ID: `UNUSED-BITS-OF-SIGNAL.4a2`
  Status: `pending`
  Goal: `Land the static-fold counter 0122 (g) adopts as option (iii)'s surviving residue: how many structured constructions emit no block at all, which no ANVIL surface can report today.`
  Acceptance: `THE GAP IS NOT THAT A METRIC LIES AND THE LEAF MUST NOT SAY IT DOES. num_case_mux_blocks / num_casez_mux_blocks / num_for_fold_blocks are documented as blocks BUILT, count exactly that, and are the right quantity for the knob-firing check USER_GUIDE.md and book/src/knobs.md use them for. What is missing is the OTHER number -- how many of those constructions the emitter resolves away -- which .3 could only get with an external instrument (1296 of 3720). DERIVE IT OVER THE IR WITH THE EMITTER'S OWN CONDITION so the two cannot drift, and split it per op the way the built counters are. IT IS ALSO WHAT MAKES .4a1's KNOB OBSERVABLE, which is why it is a sibling and not an afterthought: raising the knob must drive it toward zero, and that is a test. Carry it to the introspection schema, docs/AGENT_INTROSPECTION_SCHEMA.md, USER_GUIDE.md and the book, with a schema_version bump if and only if the schema contract actually changes -- 0121 is the precedent for arguing that either way rather than bumping to be safe.`
  Verification: `pending`
  Commit: `pending`

- ID: `UNUSED-BITS-OF-SIGNAL.4a3`
  Status: `pending`
  Goal: `Close the surface: the repo-owned tool_matrix gate and book section the ten-surface pattern requires, and the closing measurement this tree's acceptance criterion asks for.`
  Acceptance: `THE MEASUREMENT IS THE TREE'S ACCEPTANCE CRITERION AND IT MUST REPORT WHAT MOVED, NOT WHAT WAS PREDICTED. Re-run scripts/dead_signal_attribution.py at the knob raised against .3's 591 / 586 baseline and state the delta as measured -- if it is not the predicted 586 the leaf reports the shortfall and attributes it, exactly as .1 and .3 did when their own hypotheses failed. Verilator 5.046, Yosys 0.64 and Icarus are available locally, so the corpus run is real and not deferred. THE GATE IS THE REPO-OWNED ONE, in the shape the other emit surfaces already have, with coverage_gaps = [] as the exit criterion. NOTE THE ACCEPTED LIMIT RATHER THAN HIDING IT: the knob ships at 0.0, so this measures a reachable state and not the default artifact, and the leaf must say so where it publishes the number. If the delta warrants revisiting whether the default should move, that is a NEW leaf and a ruling -- do not move a default inside a gate leaf.`
  Verification: `pending`
  Commit: `pending`

- ID: `UNUSED-BITS-OF-SIGNAL.5`
  Status: `pending`
  Goal: `Attribute the second, smaller read-nowhere form -- the 5 flop Q registers nothing reads -- to an emitted form or a construction path, before any treatment is designed.`
  Acceptance: `ATTRIBUTION FIRST, AND THAT IS THE WHOLE OF THIS LEAF. 0120 registered 5 of 591 read-nowhere signals as flop Q registers and 0122 (i) deferred them here precisely because their cause is UNMEASURED; a fix written now would repeat what .3's own acceptance forbade. NO EXISTING AUDIT SEES THEM: count_orphan_gates counts gates, so a flop whose Q nobody reads is outside its population by construction, and scripts/dead_signal_attribution.py classifies them by exclusion (not a gate node) rather than by explaining them. THE LEAF MUST SAY WHICH IT IS: a flop the generator built that no consumer ever took, or a flop whose only consumer was itself dropped at emission -- and the second would make this a sub-case of 0122 rather than a separate form, which is the answer that would change what .4a is worth. STATE THE DENOMINATOR AND WHETHER 5 SURVIVES A CHANGE OF SEED: five on one corpus is a number that may be noise, and .1a already established that this tree tests its findings on fresh seeds before publishing them. DO NOT WRITE A FIX IN THIS LEAF; if the attribution warrants one it is this leaf's child, and if the class turns out to be immaterial say so and close it.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `UNUSED-BITS-OF-SIGNAL.4a2` | `pending` | The static-fold counter — option (iii)'s surviving residue, and what makes `.4a1`'s knob observable from ANVIL's own surfaces. It moves ahead of `.4a1a` because that leaf has to state its share **on the real corpus**, and this is the counter that measures it. |
| 2 | `UNUSED-BITS-OF-SIGNAL.4a1a` | `pending` | The residue `.4a1` measured: the post-construction cleanup passes canonicalize a *semantically* constant decision operand back into a `Node::Constant`. **258 → 5** on `.4a1`'s fixture. **Two** causes — `fold_proven_gates` and `merge_equivalent_gates`, each individually sufficient (`0122` §(D), corrected at `.4a1b`). |
| 3 | `UNUSED-BITS-OF-SIGNAL.4a3` | `pending` | The repo-owned gate, the book section, and the **closing measurement** this tree's acceptance criterion asks for. Last by construction: it measures what the three before it land. |
| 4 | `UNUSED-BITS-OF-SIGNAL.2` | `pending` | The A/B/C ruling, with a **measured and now bounded** reach: at most 28.3 % of 837, and **4.9–5.5 %** across four seeds if it is the retired branch's shape alone. Option A stays void; C is the only one bounded by neither the five categories nor that ceiling. `.3` sharpened the bound from the other side, and `.4` sharpened it again: the class `.2` does **not** cover is one emitted form with its own treatment, so the two are genuinely disjoint. |
| 5 | `UNUSED-BITS-OF-SIGNAL.5` | `pending` | The **5** flop `Q` registers, deferred to an owner at `0122` §(i) rather than into silence. Attribution first — and its one live possibility is that they are a sub-case of `0122` rather than a second form, which is the answer that would change what `.4a` is worth. Last because it is 0.8 % of the class and may not survive a change of seed. |
| — | `UNUSED-BITS-OF-SIGNAL.4a1b` | `done` | **Four of five findings hold; the pass attribution did not.** The causes are **two**, not four — `fold_proven_gates` and `merge_equivalent_gates`, each individually sufficient. `.4a1` inferred redundancy from *disable one*, which cannot separate two causes from four; the sweep that would have settled it was then run against a **pass/fail** test that moves both arms. **A verdict cannot attribute.** Producer promoted; ruling [`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md) §(D). |
| — | `UNUSED-BITS-OF-SIGNAL.4a1` | `done` | **Landed, and it corrected two claims in the ruling it implements.** The knob removes the construction-time cause outright (**0** at the builders); end to end **258 → 5**, because the post-construction proof passes re-create the condition — root-caused by negative control, four passes redundantly. `0122` §(d)'s *parity* also overstated: the pool-only sibling lane is **retired**. Corrections are additive in [`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md) §§(A)–(C). |
| — | `UNUSED-BITS-OF-SIGNAL.4` | `done` | **A fourth option, and the doctrine never had to be weakened.** The decision operand is bound *before* the arms, so the emitter's fold condition is decidable one statement earlier — and the pool-only sibling **already** constrains it. `(i)` refused on three grounds (it re-opens a measured Icarus defect and widens three shipped surfaces), `(ii)` refused **by** the β rejection, `(iii)` adopted as a by-product. Ruling: [`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md). |
| — | `UNUSED-BITS-OF-SIGNAL.3` | `done` | **One form, and the leaf's own hypothesis was wrong.** **586 of 591** read-nowhere signals are gates whose every IR reader is a **statically folded** `case_mux`/`casez_mux`; **0** have a live reader. The two named suspects both consume `Constant` nodes, which are never declared as wires. Producer: [`scripts/dead_signal_attribution.py`](../toolbox/dead-signal-attribution.md); ruling: [`0120`](../decisions/0120-a-statically-folded-case-arm-is-used-in-the-ir-and-dead-in-the-text.md). |
| — | `UNUSED-BITS-OF-SIGNAL.1a` | `done` | **The findings survive a change of seed and the census refuses to guess past a change of knobs.** Ordering holds at seeds 1/42/999; floors at 3 of 4 presets; every disagreement is `missed`-only, so every published figure is a **lower bound**. Corrected the one limit that was understated — knobs. |
| — | `UNUSED-BITS-OF-SIGNAL.1` | `done` | **A count is not a characterisation, and the answer to its own first question was no.** The tractable sole-`Slice[hi:0]` case is **8.5 %** of warnings; the shape-and-identity intersection is **5.5 %**. Producer: [`scripts/unused_bits_census.py`](../toolbox/unused-bits-census.md); ruling: [`0119`](../decisions/0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md). |
| — | `UNUSED-BITS-OF-SIGNAL.0` | `done` | **Ruled on measurement, not on age.** The retired branch's own central claim — a `graph-first`-only asymmetry — **does not reproduce**, and `.1` sharpened why: the `GraphFirst` implementation it measured was *retired*, not drifted. Its analysis survives in [`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md). |

## Decisions

- `2026-08-30` (`.4a1`): **A construction-time guarantee binds the constructor, not the
  artifact.** A property of the emitted output survives end to end only if nothing between
  construction and emission can re-establish the condition. Here four post-construction proof
  passes can, redundantly — so no ruling that names one of them is right, and a
  whole-pipeline test could not have separated "the constraint failed" from "a later pass
  acted". That is why the property is asserted at the builders and the *reduction* is
  asserted end to end.
- `2026-08-30` (`.4a1b`): **A verdict cannot attribute — the count is the subject.**
  Correcting `.4a1`'s own attribution ([`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md) §(D)):
  the causes are **two**, not four. Two bad experiments gave two wrong answers — an
  *inference* from `disable one` (which does not discriminate two causes from four), then
  the right sweep run against a **pass/fail** test asserting a *reduction*, which moves
  **both** arms and stayed green at residue `5` and at `0` alike. Where the claim is *"X
  causes Y"*, measure Y under each candidate and publish the numbers.
- `2026-08-30` (`.4a1`): **One-at-a-time bisection exonerates every member of a redundant
  cause.** Disabling any one changed nothing and read as "not it". *(The count of causes in
  this bullet was corrected at `.4a1b`: two, not four.)*

- `2026-08-30` (`.4`): **A dropped arm is not built — the fold condition is decidable one
  statement before the arms** —
  [`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md).
  The treatment is a **construction-time constraint on the decision operand**, which is α and
  not β, so `book/src/by-construction.md`'s option-β rejection stands unamended. `(i)` is
  refused on three independent grounds, `(ii)` is refused *by* that rejection, and `(iii)` is
  refused as an alternative but adopted as a by-product through the new knob's own metric.
- `2026-08-30` (`.4`): **The fix is parity with an existing sibling, not a new discipline.**
  The pool-only builders already constrain that operand with `pick_terminal_dep_bearing`,
  which cannot return a `Constant` because `node_deps` gives one an empty `DepSet`. The
  recursive and frame builders pass an unconstrained `build_cone`, whose terminal base case
  mints a fresh constant. Only one of two siblings has the property.
- `2026-08-30` (`.4`): **A generator predicate that mirrors an emitter predicate copies it
  exactly.** Using the emitter's own condition — operand 0 is a `Constant` — rather than the
  sibling's stronger `!deps.is_empty()` is what makes the argument *closed* rather than
  approximate, and it is also what keeps the swap free: a declined `Constant` is not a
  `Node::Gate` and emits no text, while declining a `Gate` would strand an orphan.
- `2026-08-30` (`.4`): **An option set written at the wrong boundary can be complete and
  still miss the answer.** `0120` §(d)'s three options are the only three moves available
  *at the emission boundary*; the move that works is one recursion level upstream, at the
  choice that makes the fold possible. Recorded because the reusable part is the diagnosis,
  not the option.

- `2026-08-30` (`.3`): **The dominant class is one emitted form, and both predicates are
  right about their own graph** —
  [`0120`](../decisions/0120-a-statically-folded-case-arm-is-used-in-the-ir-and-dead-in-the-text.md).
  `render_static_structured_gate` resolves a `CaseMux`/`CasezMux`/`ForFold` with a constant
  decision operand at emit time and names no other arm; the arms stay in the IR operand
  vector, which is exactly what `count_orphan_gates` reads. For this tree's objective the
  **text** predicate is the right one, and nothing in the repository measured it.
- `2026-08-30` (`.3`): **A join between a graph and a file is verified per file, never
  replayed.** `analyze` collapses `ForFold`'s sub-kind while the emitter mints it, so a name
  replayed from the analysis op is wrong for exactly that family — 32 of 1,438 on one
  module — and right for every other. A partial, silent wrongness is the failure mode a
  positional-and-verified join does not have, and its own blind spot (`D3d`: two nodes
  identical in op *and* width) is carried as a measured `--self-test` row rather than as a
  claim of totality.
- `2026-08-30` (`.3`): **An upper bound is only usable with the figure that discharges it.**
  793 of 37,797 gates have no node-to-node IR reader, which is not `count_orphan_gates`'
  number and could not be. Zero of the 793 are text-dead, so all are read in the text, hence
  held by a flop `D` / drive root / instance binding, hence `used` — `orphans = 0` derived
  over the emitted graph instead of echoed from the generator's log line.

- `2026-08-30` (`.1a`, owner-delegated): **`.3` outranks `.2`, and the ranking is now
  evidenced rather than argued.** The owner put the call here. Three reasons, in order:
  the read-nowhere class is the **larger** one on every corpus measured (66.6–74.5 % across
  four seeds and one preset); it is the only class with **no owner and no option letter**,
  so leaving it second leaves it unattended; and its root cause can **change what narrowing
  is worth** — a signal nothing reads may be one a rewrite would have narrowed out of
  existence, which would move `.2`'s own ceiling. The cost of being wrong is small and
  symmetric: `.2`'s evidence is already banked and does not decay.
- `2026-08-30` (`.1a`): **A bounded instrument is not widened to cover the corpora it
  refuses.** Three of four knob presets trip the oracle floor. Extending the parse would buy
  three more data points and cost the property that makes every existing point trustworthy —
  that nothing is published unless an external tool agrees. `.3` may widen it if `.3` needs
  it, on its own evidence.

- `2026-08-30` (`.1`): **The population is characterised and it is not the population `0118`
  framed** — [`0119`](../decisions/0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md).
  71.7 % of warnings are signals read nowhere; narrowing's ceiling is 28.3 % and the retired
  branch's shape is 5.5 %.
- `2026-08-30` (`.1`): **A published number gets a producer with a floor, not more care.**
  `0118`'s figures came from a shell one-liner run once, and three separate properties of
  them were wrong — the counting rule, the column independence, and the implicit claim that
  one number described one phenomenon. None was visible in the number. The census's parse
  must agree with verilator on every file before any figure prints, and it exits `2` on an
  empty or silent corpus.
- `2026-08-30` (`.1`): **The five categories are not forced into a partition.** The tree's
  acceptance criterion asks which of five each warning falls under; there is no such mapping,
  for structural reasons (`0119` §4). The criterion is left as written and what was delivered
  in its place is recorded — a criterion is the owner's text, and `0056` makes a correction
  additive.

- `2026-08-30`: The orphaned branch is retired for its **premise**, not its age —
  [`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md). Had
  its measurement still held and its predicate still compiled, porting would have been the
  right call; both failed, independently.
- `2026-08-30`: Everything still true in the branch's analysis is **reproduced in full** in
  `0118` rather than cited to a revision. A citation is only as good as the object it
  resolves to, and these objects are being pruned by owner direction — so a locator here
  would be a retention promise the repository cannot keep.

## Open Questions

- ~~**Which predicate is right for "orphan"?**~~ **ANSWERED at `.3`**
  ([`0120`](../decisions/0120-a-statically-folded-case-arm-is-used-in-the-ir-and-dead-in-the-text.md)):
  neither is wrong — they measure two graphs — and for this tree's objective the **text**
  predicate is the right one. What is now open is not the predicate but the treatment, and
  that is `.4`.

- ~~**Does pruning a losing arm survive the `generate-then-filter` rejection?**~~
  **ANSWERED at `.4`**
  ([`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md)):
  it does **not**, and it did not need to. Option (ii) is option β applied to a narrower
  population and is **refused by** the rejection; the arms come out at construction instead,
  which is α. The rejection stands unamended.

- ~~**The 5 flop `Q` registers nothing reads.**~~ **DEFERRED at `.4`, with an owner**
  ([`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md) §(i)):
  0.8 % of the class and cause **unattributed**, so ruling now would repeat what `.3`'s
  acceptance forbade. `UNUSED-BITS-OF-SIGNAL.5` owns it and attributes before it treats.
  What is still open is whether they are a **second** form at all or a sub-case of `0122`.

- **Does the default ever move?** `0122` §(h) ships the treatment at `0.0`, so the 586 stay
  in default output until someone rules otherwise. That is the shape every comparable
  capability here has, and `.4` deliberately did not re-open it — but it is the question
  that decides whether this tree's objective is actually met or merely made reachable.

- Whether zero `UNUSEDSIGNAL` is achievable at all. `0118` records five pattern categories
  that no finite set of rewrites closes, and multi-hop cascades in particular are
  open-ended. Only option C (per-bit liveness) is not bounded by them, and its cost is
  unmeasured.
- Whether this should be measured under `-Wall` at all, given the shipped adapter does not
  pass it. The counter-argument is `README.md`'s own objective; the tree is opened on that
  and not on a failing gate.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-30` | `UNUSED-BITS-OF-SIGNAL.4a1b` | `scripts/static_fold_pass_attribution.py --self-test` (5/5) and its full 10-configuration run plus the minimal-set confirmation; `0122`'s `reverify:`; both knob tests; the scoped stale-claim census; the `build_graph_first` callers derivation; `scripts/check_doctrines.sh` (13/13). | **Four of five findings re-derive unchanged; the pass attribution was wrong.** `258 → 5`, the builder-level `0`, the zero-caller derivation and the `5 → 0` census all reproduce. The causes are **two**, not four: `fold_proven_gates` and `merge_equivalent_gates` each leave `treated 5` alone, while the other two leave `0`. `.4a1`'s *observation* was sound and its *inference* was not — `disable one` cannot separate two causes from four — and the corrective sweep was then run against a **pass/fail** test asserting a reduction, which moves both arms and returned a third wrong answer while green. Producer promoted so the next reader re-runs rather than trusts. |
| `2026-08-30` | `UNUSED-BITS-OF-SIGNAL.4a1` | `cargo check --all-targets`; `cargo test` (17 suites, 0 failed, incl. `tests/snapshots.rs`); the two new tests — `dynamic_decision_operand_never_builds_a_constant_decision_operand` (unit, `src/gen/cone.rs`) and `dynamic_decision_operand_reduces_static_folds_end_to_end` (integration); `scripts/hygiene.sh` and `scripts/book_gate.sh` on CI's pinned toolchains; `scripts/check_doctrines.sh` (13/13); `0122`'s `reverify:` re-executed and leg 1 **re-falsified** after its window was widened; `scripts/negative_control.sh` used to root-cause the residue (four passes disabled together). | **The constraint lands, and implementing it corrected two claims in the ruling.** At the builders the property is absolute — **0** constant decision operands at `1.0` across 8 seeds, with a non-vacuous knob-off control. End to end it is a **reduction**: **258 → 5** foldable structured gates (3 motifs × 3 strategies × 8 seeds, 98.1 %), because `finalize_generated_module`'s downstream-clean proof passes canonicalize a *semantically* constant operand back into a `Node::Constant`. **Root-caused by negative control, and the first four inferences were wrong**: no single pass silences it — all four must be disabled, so one-at-a-time bisection reported "not it" four times. `0122` §(d)'s *parity* also overstated: the pool-only sibling lane is **retired** (`build_graph_first` has zero callers). Default `0.0` draws nothing from the RNG — `tests/snapshots.rs` untouched. |
| `2026-08-30` | `UNUSED-BITS-OF-SIGNAL.4` | `cargo check --all-targets`; `cargo test` under `scripts/ram_guard.sh` (17 suites, 0 failed, incl. `tests/snapshots.rs`); `0122`'s `reverify:` through `scripts/reverify_run.py`, then **all six legs falsified** with `scripts/negative_control.sh probe` on a tree verified clean afterwards; `scripts/check_doctrines.sh`; a direct source re-derivation of the two facts the ruling rests on — the selector bound before the arms in the recursive builders, and `pick_terminal_dep_bearing`'s `!deps.is_empty()` filter against `node_deps`' `Node::Constant => DepSet::new()`. | **A fourth option, and the by-construction doctrine never had to be weakened.** The decision operand is bound one statement **before** the arms, so the emitter's own fold condition is decidable before the first arm exists — and the **pool-only sibling already constrains it**, so the fix is parity, not a new discipline. `(i)` refused on three independent grounds — it re-opens the measured Icarus defect the fold was added to fix (an acceptance-column gate), widens three shipped decision-backed surfaces, and does not close the class; `(ii)` refused **by** the β rejection; `(iii)` refused as an alternative, adopted as a by-product through the knob's own static-fold counter. Reach **586 / 99.2 %** of the read-nowhere class (`586/907 = 64.6 %` of warnings, derived). **Leg 6 did not fire first time and was root-caused**: the emitter condition occurs twice, so a non-`/g` substitution left the second satisfying the grep — `TOOLBOX.md` §6's `perl -0777` trap, met again. |
| `2026-08-30` | `UNUSED-BITS-OF-SIGNAL.3` | `scripts/dead_signal_attribution.py --self-test` (21/21); the attribution at `--seed-start 1 --seeds 40`; `scripts/unused_bits_census.py --corpus` on the **identical** corpus; `0120`'s `reverify:` through `scripts/reverify_run.py`, then **all four legs falsified** with `scripts/negative_control.sh probe`; `cargo check --all-targets`; `scripts/check_doctrines.sh`; a direct re-derivation of the two starting figures (`--trace medium` logging `orphans=0 compacted=662 nodes=1674`, and verilator's 27 + 10 on the same `mod_7_0000`). | **The dominant class is ONE emitted form, and this leaf's own hypothesis was refuted.** **586 of 591** read-nowhere signals (99.2 %) are gates whose **every** IR reader is a statically folded `case_mux`/`casez_mux`; **0** have a live reader; 5 are flop `Q`. The mechanism is `render_static_structured_gate` resolving a constant-selector structured gate at emit time and naming no other arm. The two hypothesised forms both consume `Constant` nodes, which are never declared as wires, so neither could ever have produced a warned signal. Two independent derivations of the fold agree exactly (**1,296 of 1,296**), and the census agrees on the population to the unit (**907 / 591 / 316**). |
| `2026-08-30` | `UNUSED-BITS-OF-SIGNAL.1a` | Census re-run at the published settings and `diff`ed against `.1`'s output; three fresh seeds (1, 42, 999) at `--count 40`; all four curated knob presets at `--count 20`; `--self-test` (25/25); a no-regression re-run on the default corpus; `0119`'s `reverify:` re-executed; `scripts/check_doctrines.sh`. | **The findings hold and the evidence is now wider than the claim.** Re-run is **byte-identical**. The ordering holds at every seed, with the rewritable fraction in a **4.9–5.5 %** band. `arithmetic-heavy` strengthens it (74.5 % read nowhere); the other three presets **floor at exit 2** and publish nothing, which makes **knobs** the binding limit — a limit the toolbox record had omitted. Every disagreement is `missed`-only, so every figure is a **lower bound**. |
| `2026-08-30` | `UNUSED-BITS-OF-SIGNAL.1` | `scripts/unused_bits_census.py --self-test` (23/23); the census at `--count 40 --strategies interleaved` and at `--count 20 --strategies all`; `scripts/check_doctrines.sh`; `cargo check --all-targets`; `scripts/reverify_run.py` on both `0118` and `0119`, with `0119`'s field falsified in each leg; a direct re-derivation of the counting-rule delta (`grep -c UNUSEDSIGNAL` 909 vs `grep -c '^%Warning-UNUSEDSIGNAL'` 837 over 36 warned files); `diff -rq` on the two strategy corpora. | **The tractable case is not the majority — it is 8.5 %, and 5.5 % once the identity table is intersected with it.** 71.7 % of warnings are signals read nowhere, which narrowing does not address. The census's oracle floor fired on the first real corpus and found a defect in the census itself (input ports wrongly excluded). `0118`'s counts are over by `2 x files-with-warnings` and its fourth strategy column is its third, byte-identical. |
| `2026-08-30` | `UNUSED-BITS-OF-SIGNAL.0` | Per-strategy `verilator --lint-only -Wall` over 20 modules × 4 strategies at seed 7, plus a 40-module default run; `git grep fanout_counts` on `main`; merge-base and commit-split derivation; a durable-layer sweep for any mention of `narrow.rs`. | **The branch's premise is falsified and its remedy is void.** `seq 0 → 513`, `shuf 0 → 421`; the asymmetry it scoped its pass by is gone. `fanout_counts` does not exist on `main`. **Nothing in any durable layer named the branch** — it predates the task-tree doctrine by a month. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `UNUSED-BITS-OF-SIGNAL.4a1b` | `UNUSED-BITS-OF-SIGNAL.4a1b — a verdict cannot attribute` | Corrects `.4a1`'s pass attribution additively (`0122` §(D)): two causes, not four. Adds `scripts/static_fold_pass_attribution.py`, its `docs/toolbox/` record and its `TOOLBOX.md` §12 row. **No `src/` change.** |
| `UNUSED-BITS-OF-SIGNAL.4a1` | `UNUSED-BITS-OF-SIGNAL.4a1 — a dropped arm is not built, at the builders` | Adds `dynamic_decision_operand_prob` (knob, CLI flag, override, validation, `knob_group`) and the constraint in `src/gen/cone/motifs.rs`; two tests; `USER_GUIDE.md`, `book/src/knobs.md`, `book/src/by-construction.md`; additive corrections `0122` §§(A)–(C). Registers `.4a1a`. **First `src/` change in this tree.** |
| `UNUSED-BITS-OF-SIGNAL.4` | `UNUSED-BITS-OF-SIGNAL.4 — a dropped arm is not built` | Decision `0122`: the treatment is a construction-time constraint on the decision operand (α), so the option-β rejection stands. Registers `.4a` (implementation) and `.5` (the deferred flop-`Q` class); corrects `book/src/by-construction.md` with the ruling. **No `src/` change.** |
| `UNUSED-BITS-OF-SIGNAL.3` | `UNUSED-BITS-OF-SIGNAL.3 — a statically folded case arm is used in the IR and dead in the text` | Adds `scripts/dead_signal_attribution.py`, its `docs/toolbox/` record and its `TOOLBOX.md` section 12 row; decision `0120`; corrects `book/src/by-construction.md`'s stated hypothesis with the measured form. Registers `.4`. **No `src/` change.** |
| `UNUSED-BITS-OF-SIGNAL.1a` | `UNUSED-BITS-OF-SIGNAL.1a — the findings hold, and the knob axis is the limit` | Seed and knob sweeps; the floor now names its disagreement direction (rows `S16`/`S17`); honest limits corrected; `0119` corroborated additively. **No `src/` change.** |
| `UNUSED-BITS-OF-SIGNAL.1` | `UNUSED-BITS-OF-SIGNAL.1 — a count is not a characterisation, and the population is mostly dead signals` | Adds `scripts/unused_bits_census.py`, its `docs/toolbox/` record and `TOOLBOX.md` section 12; decision `0119`; additive corrections to `0118`. Registers `.2` and `.3`. **No `src/` change.** |
| `UNUSED-BITS-OF-SIGNAL.0` | `UNUSED-BITS-OF-SIGNAL.0 — a stale branch is retired for its premise, not its age` | Registers this tree and decision `0118`; precedes the owner-directed deletion of both worktrees and both branches. **No `src/` change.** |

## Changelog

- `2026-08-30` (`.4a1b`): **The correction's own attribution needed correcting.** `.4a1`
  published *four redundant causes*; measurement says **two** — `fold_proven_gates` and
  `merge_equivalent_gates`, each individually sufficient. It was an inference from
  `disable one` presented as a root-cause, and the sweep that would have caught it was then
  run against a **pass/fail** test that cannot attribute. Found by the owner asking whether
  the findings still hold, not by any mechanism. Producer promoted to
  `scripts/static_fold_pass_attribution.py` so the next reader re-runs rather than trusts.

- `2026-08-30` (`.4a1`): **The constraint landed and the ruling lost two claims to it.** At the
  builders the property is absolute; end to end it is **258 → 5**, because ANVIL's own
  downstream-clean proof passes re-create the fold condition *after* construction — a second
  producer `0122` did not consider, root-caused by negative control and owned by `.4a1a`. The
  *parity* claim also fell: the pool-only sibling lane is retired. Both corrected additively.
  **The leaf's acceptance is what found them** — it required the asymmetry to be asserted in a
  test rather than trusted, and the test failed on its first run.

- `2026-08-30` (`.4a`): **Split before implementation, and the mis-sizing was mine.** `.4a` was
  registered one commit earlier carrying `0122` §(h)'s whole shape — the constraint, the
  counter, the gate, the book section and the closing measurement — which is four
  independently reviewable things and `docs/TASK_TREE.md`'s splitting criteria 1 and 2 in one
  node. It is now a container over `.4a1` (the constraint and its knob — the only child that
  changes generated RTL), `.4a2` (the static-fold counter) and `.4a3` (the gate, the book
  section and the closing measurement). `0122` §(h) is unamended: the shape is preserved
  across the three, not reduced.

- `2026-08-30` (`.4`): **Ruled, and the leaf's own three-option framing did not survive it.**
  There is a fourth option: constrain the decision operand at **construction**, one statement
  before the arms exist. It is α, so the `generate-then-filter` rejection the leaf expected to
  argue past was never in the way — and it is **parity with a sibling that already does it**,
  not a new discipline. `(i)` refused on three grounds, `(ii)` refused by the rejection,
  `(iii)` adopted as a by-product. `.4a` registered for the implementation; the 5 flop `Q`
  registers deferred to `.5` **with an owner**, because their cause is still unattributed.

- `2026-08-30` (`.3`): **Attributed, and the leaf's own hypothesis did not survive it.**
  99.2 % of the read-nowhere class is one emitted form — a statically folded
  `case_mux`/`casez_mux` whose losing arms stay declared and driven. Both forms the leaf
  and the book had named consume `Constant` nodes and could never have produced a warned
  signal. The predicate question is closed: the two audits measure two graphs, both are
  right, and the text one is the one this objective needs. `.4` registered for the ruling;
  the book paragraph corrected with the measurement.

- `2026-08-30` (`.1a`): **Re-verified on the owner's question, and widened rather than
  re-asserted.** The published run reproduces byte-identically; the ordering survives three
  fresh seeds; the knob axis is where the instrument stops, and it stops loudly. One
  understated limit corrected. `.3` confirmed ahead of `.2` on the owner's delegation.

- `2026-08-30` (`.1`): **Characterised, and the characterisation moved the tree's centre of
  gravity.** The dominant class is signals nothing reads — 71.7 % — which `0118`'s
  narrowing frame does not reach, so `.3` is registered ahead of the A/B/C ruling `.2`. Three
  numbers published at `.0` are corrected additively: the counts, the column count, and the
  claim that the five categories partition the population.

- `2026-08-30`: **Created, from an orphaned branch the owner asked about.** Two worktrees of
  this repository were found on the boot volume; one held **56 commits not on `main`**
  (32 substantive) implementing a 2065-line narrowing pass, recorded in **no** durable layer.
  Re-deriving its claims found its central measurement falsified and its own cheapest remedy
  void, so the code is retired and its analysis preserved
  ([`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md)) —
  but the **problem it attacked is live and unowned**, at 36 of 40 default modules, which is
  what this tree is for.
