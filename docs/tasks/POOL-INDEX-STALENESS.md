# POOL-INDEX-STALENESS: the signal pool is a stale index after the cleanup passes

## Metadata

- Tree ID: `POOL-INDEX-STALENESS`
- Status: `done`
- Roadmap lane: `Quality / signoff-grade emission — generator correctness`
- Created: `2026-08-30`
- Last updated: `2026-08-31`
- Owner: repo-local workflow (opened on a measured defect found while implementing `UNUSED-BITS-OF-SIGNAL.4a1a1`)

## Goal

`gen::cone::pick_terminal_dep_bearing` is documented as *"guaranteed to return a
dep-bearing node"* and is relied on, in three decision records, as **structurally unable to
return a `Node::Constant`**. That guarantee holds during construction and **lapses after
`finalize_generated_module`'s cleanup passes have run.** This tree owns the gap: bound it,
rule the treatment, and close it.

## The measurement that opened this tree

`ir::compact::fold_proven_gates` rewrites a provably-exact gate into a `Node::Constant`
**in place** — the `NodeId` does not change — and `SignalPool`'s entry for that id keeps
the `DepSet` recorded when the node was added. So the pool's `!e.deps.is_empty()` filter,
which is the *whole* mechanism behind the guarantee, is reading a record of what the node
**used to be**.

Two callers sit downstream of those passes, and both are affected:

| caller | default | consequence |
| --- | --- | --- |
| `gen::module::repair_constant_output_roots` | **on** | installs a `Node::Constant` as a drive root — precisely the defect it exists to repair |
| `gen::module::repair_static_fold_decision_operands` (`.4a1a1`) | off (`dynamic_decision_operand_prob`) | leaves the structured gate statically folded — the defect it exists to repair |

**Measured `2026-08-30`, and the default-on one is measured on the default artifact.** Over
200 default-knob seeds, `repair_constant_output_roots` was handed a node that had become a
`Node::Constant` on **2** seeds (3 and 38) — so on those the "repair" replaced a constant
output root with a constant. On seed 5 the opt-in sibling was handed one for **4 of 10**
repairs.

**The 4-of-10 figure is not the same rate as the 2-of-200 figure and must not be read as
one.** They count different things (repairs versus seeds) on different call frequencies;
`.1` owes both denominators properly.

## Non-Goals

- **Not a change to the cleanup passes.** Rewriting a gate into a constant in place is
  correct and is the whole point of `fold_proven_gates`; what is stale is the *index*, not
  the graph.
- **Not a redesign of `SignalPool`.** A pool that revalidates on every read, or one that is
  rebuilt after every pass, is one possible treatment among several and this tree rules
  rather than assumes.
- **Not the `UNUSED-BITS-OF-SIGNAL` objective.** That tree is about emitted RTL computing
  bits nobody reads. This one is about a helper's guarantee lapsing, which that tree
  happened to trip over.

## Acceptance Criteria

- The population is measured, not just the two instances: how often each caller receives a
  stale entry, with denominators stated, over a seed sweep at default knobs.
- Every *other* reader of a pool `DepSet` downstream of the cleanup passes is enumerated,
  so the fix is scoped to a known set rather than to the two callers that happened to be
  noticed.
- The treatment is ruled with the refused options recorded, and the ruling states whether
  the default artifact changes — it almost certainly does, since the candidate set on a
  default-on path moves, so a snapshot change here is an *intended output change* and must
  be accepted deliberately per `COMMIT.md`'s snapshot-acceptance protocol.
- `pick_terminal_dep_bearing`'s doc comment stops asserting a guarantee it does not have
  after construction.

## Task Tree

- ID: `POOL-INDEX-STALENESS`
  Status: `done`
  Goal: `The dep-bearing terminal helper's guarantee is either true wherever it is called, or is documented and enforced as construction-time-only.`
  Children: `POOL-INDEX-STALENESS.0`, `POOL-INDEX-STALENESS.1`, `POOL-INDEX-STALENESS.2`, `POOL-INDEX-STALENESS.2a`, `POOL-INDEX-STALENESS.3`

- ID: `POOL-INDEX-STALENESS.0`
  Status: `done`
  Goal: `Register this tree: a documented structural guarantee lapses after the cleanup passes, and a shipped default-on repair silently fails because of it.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, docs/TASK_TREE.md carries its row, and the measurement that opened it is recorded with what it does and does not establish.`
  Verification: `DONE 2026-08-30. Registered from a defect measured while implementing UNUSED-BITS-OF-SIGNAL.4a1a1, which needed the same helper one pass later and found it returning Node::Constant. THE MECHANISM IS THE POOL, NOT THE PICK: fold_proven_gates rewrites a Gate into a Node::Constant IN PLACE, so the NodeId is unchanged and SignalPool's entry keeps the DepSet from when the node was added; the !deps.is_empty() filter that implements the guarantee is therefore reading what the node used to be. MEASURED: repair_constant_output_roots -- DEFAULT-ON -- was handed a node that had become a Node::Constant on 2 of 200 default-knob seeds (3 and 38), so on those seeds the repair replaced a constant output root with a constant; the opt-in sibling was handed one for 4 of 10 repairs on seed 5. The two figures count different things and .1 owes both denominators. NOT FIXED HERE and deliberately so: the fix moves the candidate set on a default path and therefore the emitted artifact, which is an intended output change needing its own ruling and a deliberate snapshot acceptance -- landing it inside an opt-in leaf that owes byte-identity would have been the wrong shape twice over.`
  Commit: `this POOL-INDEX-STALENESS.0 commit`

- ID: `POOL-INDEX-STALENESS.1`
  Status: `done`
  Goal: `Measure the class before sizing a remedy: how often each downstream caller receives a stale pool entry, and which other readers of a pool DepSet sit after the cleanup passes.`
  Acceptance: `TWO DENOMINATORS, NOT ONE, AND THE LEAF MUST NOT REUSE .0's TWO INSTANCES AS A RATE. .0 measured 2 of 200 SEEDS for the default-on caller and 4 of 10 REPAIRS for the opt-in one; those are different units on different call frequencies and neither is the population. State, per caller: how many calls it makes, how many receive a stale entry, and on how many seeds that changes the artifact. THEN ENUMERATE THE READERS: every site that reads a PoolEntry DepSet, classified by whether it can run after finalize_generated_module's cleanup passes -- the fix must be scoped to a known set rather than to the two callers that happened to be noticed, and pick_terminal (the non-strict sibling) is the first one to check. A PRODUCER WITH A FLOOR, per this repository's habit: a comfortable zero here is exactly what a mis-scoped extractor reports, so the census must state its call count beside its hit count. DO NOT WRITE A FIX IN THIS LEAF -- .2 rules it.`
  Verification: `DONE 2026-08-30. THE FINDING HOLDS, WITH ALL THREE DENOMINATORS, AND THE ATTRIBUTION IS MEASURED RATHER THAN READ. Built scripts/constant_output_root_census.py (record docs/toolbox/constant-output-root-census.md, TOOLBOX.md section 12). MEASURED 2026-08-30 over 200 modules one per seed at default knobs: 2 of 28 REPAIR CALLS (7.1 %, across 27 of 200 modules where the repair fires at all), 2 of 513 OUTPUT PORTS (0.39 %), 2 of 200 MODULES (seeds 3 and 38, emitting assign o_2 = 8'h0 and assign o_1 = 2'h0). THE ACCEPTANCE'S WARNING WAS EXACTLY RIGHT AND .0's OWN FRAMING WAS THE WEAKEST OF THE THREE: 2 of 200 SEEDS reads as a rate and is a module count; the EXPOSURE at the call site is 7.1 %, an order of magnitude above what that phrasing suggests, while the ARTIFACT rate is 0.39 %, below it. Neither converts into the other -- they are three populations. IT READS THE ARTIFACT, NOT THE GENERATOR, and that is the repair of .0's own method: .0's figure came from a temporary eprintln! that was then reverted, leaving a published number with no producer -- the failure 0122 (D) and CLAIM_VERIFICATION.md leg 3 both name, committed one commit after correcting it. The consequence is externally visible (a constant drive root emits as assign o_N = <literal>), so the headline needs no probe and cannot go stale against a refactor. Where a probe IS the only route -- the per-call rate, which no external surface shows -- the CENSUS owns the mutation and reverts it, so the number stays re-runnable. ATTRIBUTION, LEAVE-ONE-ACTIVE AND NOT DISABLE-ONE (0122 (D)): baseline 2, only fold_proven_gates active 2 (THE IDENTICAL TWO SEEDS AND PORTS), only flatten_posthoc_associative_gates active 0, both disabled 0, and the pool filter reading the NODE 0. THE OUTPUT-PORT DENOMINATOR HOLDS AT 513 IN EVERY ARM, so a moved population cannot be read as a result. A CORRECTION TO .0, ADDITIVE PER 0056: .0 named fold_proven_gates as THE mechanism; src/ir/compact.rs has TWO production in-place constant rewrites, the second being flatten_posthoc_associative_gates' Xor all-cancel case. It was found by READING after the tree was registered, and CLEARED by MEASURING -- 0 with only it active. So .0's attribution is confirmed and its implied exclusivity was unearned at the time it was written. Row S9 now derives the writer set from compact.rs, so an attribution over the wrong set fails in the self-test rather than in the report. THE READER ENUMERATION THE ACCEPTANCE ASKS FOR, complete over the sites that can run after an in-place rewrite: repair_constant_output_roots EXPOSED and default-on; repair_static_fold_decision_operands no longer exposed since UNUSED-BITS-OF-SIGNAL.4a1a1 routed it through pick_terminal_dep_bearing_post_construction, which reads the node; repair_profiled_input_coverage and enforce_planned_interface_profile NOT exposed -- both reach the pool only through thread_profiled_input_into_output, which uses cone::node_deps (the node) and otherwise only ADDS entries; and every pick_terminal_dep_bearing call in src/gen/hierarchy.rs and src/gen/cone/ NOT exposed, because they run while a module is still being built and no in-place rewrite has happened yet. That last row is a reading of the source rather than a measurement, and is recorded as such. THE REMEDY IS VALIDATED BUT NOT ADOPTED: making the filter read the node takes the class to 0 of 513. .2 owns the ruling, because it changes the candidate set on a default path. ONE FACT .2 SHOULD START FROM: during construction no node has been rewritten in place, so a Constant is already excluded by the pool's own empty-DepSet record -- which is an argument that the node-truth filter is byte-identical everywhere EXCEPT where the staleness actually bites, and .2 should measure that rather than assume it. NOT FIXED HERE, per this leaf's own acceptance. CHECKS RUN: --self-test 11/11; the census at --seeds 200; --attribute-writers (3 configurations, 3 rebuilds); --attribute; --call-rate; the tree verified clean after every mutating run; scripts/check_doctrines.sh. NO src/ CHANGE.`
  Commit: `this POOL-INDEX-STALENESS.1 commit`

- ID: `POOL-INDEX-STALENESS.2`
  Status: `done`
  Goal: `Rule the treatment on .1's evidence, and record the refused options.`
  Acceptance: `THE OPTIONS ARE NOT OBVIOUSLY THREE AND THE LEAF OWES THE ENUMERATION, but at least these: (i) the helper reads the NODE rather than the pool record, which is local and total and changes the default artifact; (ii) the passes that rewrite a node in place UPDATE the pool entry, which keeps the index true and is the fix closest to the cause; (iii) the pool is rebuilt or revalidated once after the cleanup passes, which is the coarsest and may be the cheapest to reason about; (iv) the guarantee is documented as construction-time-only and every post-construction caller carries its own check -- which is what .4a1a1 did as a local expedient and is NOT acceptable as the general answer, because it leaves the shipped default-on caller broken. WHICHEVER IS PICKED, THE DEFAULT ARTIFACT ALMOST CERTAINLY MOVES: the candidate set on a default-on path changes, so tests/snapshots.rs will fail. That is an INTENDED output change under COMMIT.md's snapshot-acceptance protocol -- review the .snap diff, accept deliberately, and land it in the same slice as the cause. Do not treat a snapshot failure here as a bug in the fix without reading the diff.`
  Verification: `DONE 2026-08-30. RULED AT decision 0125: ADOPT (i) -- THE PICKER'S ADMISSIBILITY BECOMES A PROPERTY OF THE NODE -- WITH (vi) AS ITS FLOOR; REFUSE (ii), (iii), (iv); DEFER (v) AND (vii). SEVEN OPTIONS, NOT THE FOUR THE ACCEPTANCE NAMED: (i) node-truth in the picker; (ii) every writer updates the pool; (iii) revalidate/rebuild the pool after the cleanup passes; (iv) document construction-time-only plus per-caller checks; (v) DELETE THE DUPLICATE -- PoolEntry stops carrying deps at all; (vi) the repair validates its own RESULT, a floor rather than a treatment; (vii) retire the dead construction-time enforcement surface. THE ACCEPTANCE'S ONE INSTRUCTION WAS TO MEASURE .1's STARTING FACT RATHER THAN ASSUME IT, AND THE FACT IS FALSE. .1 recorded that during construction a Constant is already excluded by the pool's own empty-DepSet record; measured over 200 default-knob modules the INDEX carries 4 of 298,975 contaminated entries in 4 of 200 modules as CONSTRUCTION leaves it, against 6,782 of 298,975 in 182 of 200 where the repair reads it. THE CONSTRUCTION-TIME WRITER IS NOT AN IN-PLACE REWRITE, so no derivation over compact.rs -- including this census's own S9 row -- could contain it: intern_gate returns the id of a node it did not create, and the caller's if is_new { pool.add(id, width, deps) } then records the asked-for gate's DepSet against a Node::Constant. Attributed per short-circuit: fold_constants 6 of 77,762; apply_peephole 0 of 61,956; flatten_associative 0 of 21. The 6 UPPER-BOUNDS the measured 4 and that is the only relation the two are entitled to. THE READER, SAME CORPUS: pick_terminal_dep_bearing returned a Node::Constant on 2 of 28 calls, ALL 28 FROM THE REPAIR AND 0 FROM CONSTRUCTION -- on the default artifact the guarantee has exactly one live reader and it is the broken one, because the construction-time call sites sit in gen::cone::build_graph_first (ZERO CALLERS since ConstructionStrategy::GraphFirst stopped routing to it) or behind dynamic_decision_operand_prob (default 0.0). THE TWO HALVES POINT OPPOSITE WAYS AND BOTH ARE LOAD-BEARING: the index is broadly wrong (2.3 % of entries, 91 % of modules), the artifact barely (0.39 % of ports), and what separates them is that almost nothing reads the index -- so a treatment sized on the artifact figure alone is sized on an accident of call frequency. (ii) IS REFUSED ON THE ARITHMETIC, NOT THE TASTE: an option whose correctness is every writer remembers dies the moment the writer set is open, and .2 measured a writer outside the set .0/.1 derived. (iii) re-creates the defect one level up -- it makes the index true AT A POINT in the pass order when the property needed is true WHENEVER READ -- and is the more expensive of the two (an O(pool) walk per module over 298,975 entries against a variant check on 28 calls). (iv) is refused by the acceptance and now also by measurement: construction-time-only is itself false. BASELINE RE-DERIVED BEFORE ANY NEW ARM: 2 of 513 ports, seeds 3 and 38, the same two drivers as .1. THE REMEDY RE-RUN AT THE MOMENT OF WRITING rather than quoted from .1: 2 -> 0 of 513, the denominator holding at 513. TWO THINGS .3 OWES, BOTH MEASURED RATHER THAN CAUTIONARY: tier 2 (the width-adapter fallback) filters the SOURCE entry with the same predicate and can adapt FROM a literal, and .1's validated mutation patched tier 1 only -- so extending there is a NEW claim needing its own measurement; and the picker's panic plus src/gen/hierarchy.rs's EIGHT pre-check guards must call the same predicate, or a narrowed picker turns a silent defect into an abort. NO src/ CHANGE IN THIS LEAF. CHECKS RUN: census --self-test 15/15 (S11-S14 new, S14 catching a fourth intern_gate short-circuit the first candidate set missed); --seeds 200; --guarantee-exposure; --attribute-construction; --attribute; the tree verified clean after every mutating run; scripts/check_doctrines.sh.`
  Commit: `this POOL-INDEX-STALENESS.2 commit`

- ID: `POOL-INDEX-STALENESS.2a`
  Status: `done`
  Goal: `Record the environment condition that silently truncated .2's 200-seed sweep, so the next session does not re-derive it from a four-minute hang.`
  Acceptance: `A DIAGNOSIS, NOT A SHRUG. The stall must be attributed with tools and each candidate ruled out by a measurement rather than by plausibility -- the instrument, the program, the repository volume, and only then the environment. THE TREATMENT IS BOUNDED TO WHAT A CLONE MAY DO: a deadline on every binary invocation, with a timeout reported as a FLOOR and never as a smaller number, because a truncated sweep and a clean one publish the same figure. NO SYSTEM-LEVEL REPAIR IS ATTEMPTED -- the mitigations need sudo and are the owner's, and an agent restarting a system daemon is exactly the class of act this repository does not perform unasked. THE HONEST LIMIT IS PART OF THE RECORD: no arm was run with the daemon healthy, so the attribution is strong and not experimentally proved, and the record must say so rather than round it up.`
  Verification: `DONE 2026-08-31, measured 2026-08-30. RECORDED AT decision 0126. WHAT HAPPENED: .2's 200-seed sweep stopped dead on a child -- anvil --seed 1 --count 1, from a binary cargo build --release had written seconds earlier -- that sat FOUR MINUTES AT 0:00.00 CPU with no stdout and no stderr, and the parent blocked on it. RULED OUT IN ORDER, EACH BY A MEASUREMENT: not the instrument, since the same stall reproduced with every mutation reverted and the tree byte-identical to HEAD; not main, since sample <pid> put its only thread in _dyld_start at a 96K physical footprint, so it had not finished dynamic linking; not the volume, which 0031 makes the obvious suspect and therefore the one to measure -- 2.4 GB/s write and 19.3 GB/s read at that same moment; and finally syspolicyd, the code-signing policy daemon every exec of a freshly written unsigned binary consults, in state Rs at 56-67 % CPU with 3,155 minutes -- 52 hours -- of accumulated CPU over an 8-day uptime. The stalls were intermittent and cleared on their own, which fits a queue draining. THE TREATMENT IS VISIBILITY ONLY: scripts/constant_output_root_census.py now puts BINARY_TIMEOUT_S on every binary invocation and raises its ProbeError on expiry -- the same class as a mutation that matched nothing -- so a run that did not finish is a floor rather than a low count. NOT REPAIRED FROM INSIDE THE CLONE, DELIBERATELY: restarting the daemon or excluding the build tree from Spotlight both need sudo and are the owner's call. HONEST LIMITS RECORDED RATHER THAN ROUNDED UP: the attribution is consistent and not proved by a controlled arm, because a healthy-daemon state is not one a clone can produce on demand; and one instrument carries the deadline, not the class -- other scripts/ harnesses shell out in loops without one and are deliberately not enumerated here. CHECKS RUN: scripts/check_doctrines.sh 13/13; python3 scripts/reverify_run.py --changed green on 0126. NO src/ CHANGE.`
  Commit: `this POOL-INDEX-STALENESS.2a commit`

- ID: `POOL-INDEX-STALENESS.3`
  Status: `done`
  Goal: `Implement 0125: the dep-bearing picker's admissibility becomes a property of the NODE, at both tiers, through one predicate the hierarchy guards also call -- and the intended snapshot change is accepted in the same slice.`
  Acceptance: `THE RULING IS 0125 AND THIS LEAF EXECUTES IT RATHER THAN RE-OPENING IT. (a) ONE PREDICATE, NOT TWO: factor the admissibility test into a single named function in src/gen/cone/terminals.rs and call it from BOTH tiers of pick_terminal_dep_bearing AND from the eight src/gen/hierarchy.rs pre-check guards -- a narrowed picker beside an unnarrowed guard converts a silent defect into the picker's panic, which is worse than the defect. (b) TIER 2 IS A NEW CLAIM, NOT AN EXTENSION OF .1's ZERO: .1's mutation patched tier 1 only, so measure tier 2's effect separately -- the width-adapter fallback can adapt FROM a literal and mint a gate whose recorded deps are non-empty. (c) THE FLOOR, option (vi): repair_constant_output_roots asserts its own RESULT is not a Node::Constant, so a recurrence is loud rather than invisible. State what it does on violation and why that is right in a release build. (d) THE SNAPSHOT MOVES AND THAT IS INTENDED: tests/snapshots.rs is expected to fail; review the .snap diff, accept via cargo insta accept, and land it in THIS slice, explained by this cause. Do not treat the failure as a bug in the fix without reading the diff. (e) THE DOC COMMENT AND THE BOOK STOP DESCRIBING AN INDEX: pick_terminal_dep_bearing's doc says how the guarantee is now enforced; book/src/by-construction.md's "a Constant's DepSet is empty, so it structurally cannot return one" is already corrected by .2 and must agree with the code after this leaf. (f) MEASURED BEFORE->AFTER with the census, not the mutation: run --seeds 200 on the landed tree and report the pair, plus --guarantee-exposure to show the reader figure go to 0 of 28.`
  Verification: `DONE 2026-08-31. EXECUTED 0125 WITHOUT RE-OPENING IT, AND THE RULING'S OWN FIVE-LEG REVERIFY STILL PASSES ON THE LANDED TREE (python3 scripts/reverify_run.py on 0125, exit 0) -- leg 2 exists precisely so a deviation shows up as a diff at the repair's call site, and there is none. (a) ONE PREDICATE: cone::is_dep_bearing_source(m, e) = !e.deps.is_empty() && !matches!(m.nodes[e.node as usize], Node::Constant { .. }) in src/gen/cone/terminals.rs, with the guard form cone::pool_has_dep_bearing_source(m, pool, exclude). Called from BOTH tiers of pick_terminal_dep_bearing, from pick_terminal_dep_bearing_post_construction (whose acyclic-leaf-endpoint requirement stays its own, exactly as 0125 says), and from ELEVEN src/gen/hierarchy.rs pre-checks. 0125 NAMED EIGHT AND THE COMPLETE SET IS ELEVEN -- an additive correction per 0056, found by enumerating every guard that gates a picker call rather than every guard that matched the string: the other three build a temporary pool filtered on deps.has_ports() / has_flop_virtuals() / has_instance_output_virtuals(), each of which IMPLIES a non-empty DepSet but says nothing about the NODE, so a temp pool holding only stale constants would be non-empty while the narrowed picker found nothing -- the same panic the eight were narrowed to prevent. THE WRITER SET WAS OPEN AND SO WAS THE GUARD SET; this tree has now been bitten by that shape twice. (b) TIER 2 IS MEASURED, NOT INHERITED: it filters the SOURCE entry with the same predicate, and pick_terminal_dep_bearing_tier2_does_not_adapt_from_a_stale_constant is its own #[test]. What tier 2 MINTS also cannot be a Constant, and that is derived rather than assumed: make_width_adapter interns only Slice and multi-operand Concat; fold_constants handles neither op, and apply_peephole folds a Slice to a constant only when its operand already is one. (c) THE FLOOR, option (vi): repair_constant_output_roots asserts its result is not a Node::Constant. A HARD assert!, LIVE IN RELEASE, and that is measured rather than stylistic -- every gate, census and corpus run here builds --release, which is exactly where debug_assert! compiles away, and the defect was measured in release. OBSERVED FIRING: with the predicate re-broken and the floor left in, --floor-fires aborts at SEED 3 OF A --release BUILD, the same seed .1 recorded as assign o_2 = 8'h0;. (d) THE SNAPSHOT MOVED AND WAS ACCEPTED DELIBERATELY, after reading both diffs. TWO of six: dedup_canonical_signatures loses mod_42_0002 ENTIRELY -- a child module whose whole body was assign o_0 = 1'h0; -- and its parent now instantiates mod_42_0000 with a real input; bounded_recursive_library changes one drive root from casez_mux_5 to xor_11, which is collateral RNG movement (both are dep-bearing gates) and not a defect either way. Literal-driven module outputs across all six snapshots go 1 -> 0. Verilator -Wall verdicts are IDENTICAL before and after on both files (26 warnings / 0 hard errors on the first, 0 / 0 on the second) and yosys synth -noabc exits 0 on both. COMMIT.md's step-1 command for this was INVALID and this slice is the first ever to run it: INSTA_UPDATE=accept is not a value insta 1.47.2 accepts, and it fails as SIX panics -- one on the invalid value inside a OnceLock and five on the resulting PoisonError -- naming the wrong cause. Corrected in COMMIT.md to INSTA_UPDATE=always. (e) THE DOC COMMENT AND THE BOOK STOP DESCRIBING AN INDEX: pick_terminal_dep_bearing, its post-construction sibling, dynamic_decision_operand's claim in motifs.rs, book/src/structural-rules.md Rule 20 and book/src/by-construction.md all now say the predicate reads the node. (f) MEASURED BEFORE->AFTER WITH THE CENSUS, RE-RUN AT THE MOMENT OF WRITING: constant-driven output ports 2 -> 0 of 513 in 0 of 200 modules, THE PORT DENOMINATOR HOLDING AT 513; the reader 2 -> 0 of 28, THE CALL DENOMINATOR HOLDING AT 28; and the INDEX deliberately UNMOVED at 4 and 6,782 of 298,975 -- the guarantee was repaired at the reader, not at the record, which is the whole of 0125. THE CENSUS ARM INVERTED WITH THE LANDING: applying a landed repair is not an experiment, so --attribute now REMOVES the treatment (DOCTRINE_ENFORCEMENT.md section 9's delete-the-subject test) and the IDENTICAL two ports return -- seeds 3 and 38, assign o_2 = 8'h0; and assign o_1 = 2'h0;. It removes TWO subjects because 0125 adopted (i) WITH (vi): with only the predicate gone the floor fires and there is no artifact left to count, which is why --floor-fires is its own arm. AN UNRELATED TEST FAILED AND IT WAS NOT A REGRESSION -- ROOT-CAUSED RATHER THAN CLASSIFIED: gate_categories_are_exercisable_end_to_end reported red_and missing. Measured over 128 seeds in both arms, the worst first-hit seed is 0 for bitwise/arith/struct/shift, 14 for compare either way, and 26 -> 38 for reduce, against a window of 32 -- so red_and was never lost (it fires on ~1 seed in 64 there) and the test had been passing with FIVE SEEDS of unmeasured margin. SEED_WINDOW is now a named constant at 128, over 3x the measured worst, carrying both tables; fitting it to 39 would repeat what 0036 (c) and 0040 (c) refuse. The producer is promoted to scripts/category_coverage_margin.py (record docs/toolbox/category-coverage-margin.md, TOOLBOX.md section 6) because a committed constant needs a runnable producer. CHECKS RUN: cargo check --all-targets; cargo test (17 targets, ALL GREEN, incl. tests/snapshots.rs after acceptance); the three new #[test]s each proved non-vacuous through scripts/negative_control.sh probe ... fires (exit 101 in every case, tree restored byte-identical each time); census --self-test 18/18 (S15 the one-predicate floor, S16 the release-assert floor, S17 the second mutation target); census --seeds 200 --guarantee-exposure --floor-fires --attribute; category_coverage_margin --self-test 8/8; verilator --lint-only -Wall and yosys synth -noabc on both accepted snapshots; scripts/check_doctrines.sh 13/13; python3 scripts/reverify_run.py on 0125. Tree verified clean after every mutating run.`
  Commit: `this POOL-INDEX-STALENESS.3 commit`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | **None active** | — | **`.3` closed `2026-08-31`: the tree's Acceptance Criteria are all met.** The population is measured with three denominators, every downstream pool reader is enumerated, the treatment is ruled at `0125` with its refusals, and `pick_terminal_dep_bearing` no longer asserts a guarantee it does not have. Two things stay **unowned and are recorded as open questions, not as leaves here**: option **(v)** (delete `PoolEntry.deps`) and option **(vii)** (retire `build_graph_first`). |
| — | `POOL-INDEX-STALENESS.3` | `done` | **The guarantee is a property of the node, and it holds at every reader.** Ports **2 → 0 of 513** (denominator held at 513), reader **2 → 0 of 28** (held at 28), index deliberately **unmoved** at 4 / 6,782 of 298,975. `0125` named **eight** hierarchy guards; the complete set is **eleven**. Two snapshots accepted deliberately. |
| — | `POOL-INDEX-STALENESS.2a` | `done` | **The environment, not the code.** `.2`'s sweep was truncated by a child stalled in `_dyld_start` at zero CPU; `syspolicyd` held **52 h** of CPU. Treated with a **deadline reported as a floor** ⇒ [`0126`](../decisions/0126-a-freshly-built-binary-can-stall-before-main-and-a-gate-cannot-tell.md). |
| — | `POOL-INDEX-STALENESS.2` | `done` | **Ruled `2026-08-30`** at `0125`: adopt **(i)**, refuse **(ii)/(iii)/(iv)**, defer **(v)/(vii)**. `.1`'s starting fact is **false** — the index is contaminated **4 of 298,975** entries *before* any cleanup pass, by `intern_gate`'s `fold_constants` short-circuit, a writer no derivation over `compact.rs` could contain. |
| — | `POOL-INDEX-STALENESS.1` | `done` | **Measured, and the attribution is decisive.** **2 of 28** repair calls (7.1 %), **2 of 513** output ports, **2 of 200** modules. `fold_proven_gates` alone reproduces the identical two; `compact.rs`'s *second* in-place constant rewrite is **not** a cause. Producer: [`constant_output_root_census.py`](../toolbox/constant-output-root-census.md). |
| — | `POOL-INDEX-STALENESS.0` | `done` | **Registered `2026-08-30`.** A documented structural guarantee lapses after the cleanup passes, and a **default-on** repair silently fails because of it — measured on 2 of 200 default-knob seeds. |

## Decisions

- `2026-08-30` (`.0`): **A guarantee implemented by an index is only as true as the index.**
  `pick_terminal_dep_bearing` cannot return a `Constant` *because the pool never records one
  as dep-bearing* — which is a statement about the pool, not about the pick. Any pass that
  rewrites a node **in place** breaks it silently, and three decision records
  ([`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md) §(d)/§(e),
  [`0124`](../decisions/0124-an-operand-is-substituted-not-filtered.md) §(a)) lean on the
  guarantee without stating that it is scoped to construction.
- `2026-08-30` (`.2`, [`0125`](../decisions/0125-a-guarantee-is-a-property-of-the-node-not-of-the-index-that-answers-for-it.md)):
  **The guarantee is repaired at the reader, because it is a promise about a returned
  node.** Adopt option (i) — the picker's admissibility becomes a property of the node —
  with option (vi), a result-side assertion in the repair, as its floor. Option (ii) is
  refused on **arithmetic** rather than taste: its correctness is *"every writer
  remembers"*, and `.2` measured a writer outside the set `.0`/`.1` derived from
  `compact.rs`. Option (iii) makes the index true *at a point* when the property needed is
  true *whenever read*. Option (iv) would have documented something now known to be false.
- `2026-08-30` (`.2`): **An open writer set is what kills a writer-side fix.** The
  construction-time contamination does not come from an in-place rewrite at all —
  `intern_gate` returns the id of a node it did not create, so the caller's
  `if is_new { pool.add(id, width, deps) }` records the asked-for gate's `DepSet` against a
  `Node::Constant`. `fold_constants` alone: **6 of 77,762** short-circuits.
- `2026-08-30` (`.0`): **The defect was found by a second caller needing the same property
  one pass later.** Nothing observed the first one: `repair_constant_output_roots` has
  shipped default-on and its failure is invisible — a constant output root replaced by a
  constant looks exactly like a repair that had nothing to do.

## Open Questions

- **`(v)` — should `PoolEntry` carry a `DepSet` at all?** `0125` refused to fold it in: it
  touches ~50 `pool.add` sites and the **write** path, since `make_width_adapter`
  propagates the *recorded* `src_deps` into a freshly interned gate. **Not owned by any
  tree yet** — this bullet is the whole record of it until one is registered.
- **`(vii)` — `gen::cone::build_graph_first` has zero callers, and Rule 20's documented
  *"Construction-time enforcement"* lives inside it.** Measured here as a by-product: **0
  of 28** picker calls came from construction. Retiring shipped code is a different subject
  with its own risk, and the documentation defect is separable from the deletion. **Not
  owned by any tree yet.**

### Answered

- **Does `pick_terminal` (the non-strict sibling) have the same exposure?** `.1` answered
  the exposure and `0125` ruled the treatment: it reads the same possibly-stale field but
  **promises nothing a stale record can break** — tier 2 admits any matching-width entry
  and tier 4 mints a fresh constant, so a stale tier-1 entry degrades a *preference*, not a
  guarantee. Deliberately unchanged, as is `try_share`, which runs during construction.
- **Is `2 of 200 seeds` material?** Superseded by `.1`'s three denominators and by `.2`'s
  measurement of the index: the artifact rate (0.39 % of ports) is small **because almost
  nothing reads the index**, not because the index is nearly right (2.3 % of entries, 91 %
  of modules). Sizing the treatment on the artifact figure alone would have been sizing it
  on an accident of call frequency.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-31` | `POOL-INDEX-STALENESS.3` | **Execute `0125`, prove the tests are not vacuous, and re-derive the pair at the moment of writing.** `cargo check --all-targets`; `cargo test` (17 targets, all green, incl. `tests/snapshots.rs` after acceptance); the three new `#[test]`s each run through `scripts/negative_control.sh probe … fires` (exit 101 in every case, tree restored byte-identical each time); `scripts/constant_output_root_census.py --self-test` (18/18, rows `S15`/`S16`/`S17` new) and `--seeds 200 --guarantee-exposure --floor-fires --attribute`; `scripts/category_coverage_margin.py --self-test` (8/8); `verilator --lint-only -Wall` and `yosys -p "…synth -noabc"` on both accepted snapshots; `scripts/check_doctrines.sh` 13/13; `python3 scripts/reverify_run.py` on `0125`. Tree verified clean after every mutating run. | **The guarantee holds at the reader, and the index is deliberately still wrong.** Constant-driven output ports **2 → 0 of 513** in **0 of 200** modules, the port denominator holding at **513**; the reader **2 → 0 of 28**, the call denominator holding at **28**; the index **unmoved** at 4 and 6,782 of 298,975. `0125`'s own five-leg `reverify` passes on the landed tree, so the implementation did not deviate from what was ruled. **`0125` named eight `hierarchy.rs` guards and the complete set is eleven** — the other three filter a temp pool on `has_ports()` / `has_flop_virtuals()` / `has_instance_output_virtuals()`, which imply a non-empty `DepSet` but say nothing about the node. **The floor is live in release and was observed firing** at seed 3 of a `--release` build with the predicate re-broken. Verilator verdicts identical before and after on both accepted snapshots (26/0 and 0/0 warnings, 0 hard errors); `dedup_canonical_signatures` loses a child module whose whole body was `assign o_0 = 1'h0;`. **Two defects found on the way, both outside this tree's subject**: `COMMIT.md`'s `INSTA_UPDATE=accept` is invalid for the pinned `insta` and fails as six panics naming the wrong cause (corrected here); and `gate_categories_are_exercisable_end_to_end` had **five seeds** of unmeasured margin, which this change spent — root-caused over 128 seeds in both arms, not classified. |
| `2026-08-30` | `POOL-INDEX-STALENESS.2` | **Rule the treatment, and measure the fact `.1` said not to assume.** `scripts/constant_output_root_census.py --self-test` (15/15, rows S11–S14 new); `--seeds 200` (the baseline, re-derived before any new arm); `--guarantee-exposure`; `--attribute-construction`; `--attribute`; the tree verified clean after every mutating run; `scripts/check_doctrines.sh`. No `src/` change. | **Ruled at [`0125`](../decisions/0125-a-guarantee-is-a-property-of-the-node-not-of-the-index-that-answers-for-it.md), and `.1`'s starting fact is false.** The index carries **4 of 298,975** contaminated entries in **4 of 200** modules *as construction leaves it*, against **6,782 of 298,975** in **182 of 200** where the repair reads it — so the guarantee lapses at construction too. The construction writer is **`intern_gate`'s `fold_constants` short-circuit** (**6 of 77,762**; `apply_peephole` **0 of 61,956**, `flatten_associative` **0 of 21**), which is **not an in-place rewrite**, so no derivation over `compact.rs` could have found it. The reader: **2 of 28** calls returned a `Node::Constant`, **all 28 from the repair, 0 from construction**. Baseline reproduced at 2 of 513 (seeds 3, 38); the remedy re-run at **2 → 0 of 513**, denominator holding at 513. |
| `2026-08-30` | `POOL-INDEX-STALENESS.1` | **Read the artifact, state three denominators, and attribute by leave-one-active.** `scripts/constant_output_root_census.py --self-test` (11/11); the census at `--seeds 200`; `--attribute-writers`; `--attribute`; `--call-rate`; the tree verified clean after every mutating run; `scripts/check_doctrines.sh`. | **The finding holds and `.0`'s framing was the weakest of three.** Per **call** **2 of 28** (7.1 %) — an order of magnitude above what *2 of 200 seeds* suggests; per **output port** 2 of 513 (0.39 %) — below it; per **module** 2 of 200. Attribution: `fold_proven_gates` alone reproduces the **identical** two seeds and ports, and `flatten_posthoc_associative_gates` — a second in-place constant rewrite `.0` did not name — is **not a cause**, found by reading and cleared by measuring. The port denominator holds at **513 in every arm**. The reader-side remedy reaches **0**, validated and left to `.2`. |
| `2026-08-30` | `POOL-INDEX-STALENESS.0` | A temporary probe in `repair_constant_output_roots` reporting when its replacement is a `Node::Constant`, run over 200 default-knob seeds; the same probe in the `.4a1a1` repair at seed 5; the probes reverted and the tree verified clean afterwards. | **A documented structural guarantee lapses after the cleanup passes, and a default-on repair silently fails because of it.** `repair_constant_output_roots` received a `Node::Constant` on **2 of 200** default-knob seeds; `repair_static_fold_decision_operands` on **4 of 10** repairs at seed 5. Mechanism: `fold_proven_gates` rewrites a gate into a constant **in place**, and the pool entry for that `NodeId` keeps its old `DepSet`. Recorded with both denominators and with an explicit note that they are **not** the same rate. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `POOL-INDEX-STALENESS.3` | `POOL-INDEX-STALENESS.3 — the guarantee reads the node, at every reader, and the snapshot moved as ruled` | Adds `cone::is_dep_bearing_source` / `pool_has_dep_bearing_source` and routes both picker tiers, the post-construction sibling and **eleven** `hierarchy.rs` pre-checks through them; adds the release-live result-side floor in `repair_constant_output_roots`; three new `#[test]`s; **two accepted `.snap` files**; inverts the census's `--attribute` arm and adds `--floor-fires`; widens `SEED_WINDOW` from a measurement and promotes its producer to `scripts/category_coverage_margin.py`. Corrects `COMMIT.md`'s invalid `INSTA_UPDATE` value. |
| `POOL-INDEX-STALENESS.2` | `POOL-INDEX-STALENESS.2 — the guarantee is repaired at the reader, and the index was already wrong` | Adds [`0125`](../decisions/0125-a-guarantee-is-a-property-of-the-node-not-of-the-index-that-answers-for-it.md), three census modes (`--guarantee-exposure`, `--attribute-construction`, a binary deadline) and four `--self-test` rows. Corrects `.1`'s stated starting fact and the book's *"structurally cannot return one"*. **No `src/` change.** |
| `POOL-INDEX-STALENESS.1` | `POOL-INDEX-STALENESS.1 — three denominators, and the attribution is measured` | Adds `scripts/constant_output_root_census.py`, its `docs/toolbox/` record and its `TOOLBOX.md` §12 row. Corrects `.0`'s single-writer framing additively. **No `src/` change.** |
| `POOL-INDEX-STALENESS.0` | `POOL-INDEX-STALENESS.0 — a guarantee implemented by an index is only as true as the index` | Registers this tree from a defect measured while implementing `UNUSED-BITS-OF-SIGNAL.4a1a1`. **No `src/` change.** |

## Changelog

- `2026-08-31` (`.3`): **the guarantee is a property of the node now, and the index is
  deliberately still wrong.** One predicate — `cone::is_dep_bearing_source` — decides
  admissibility for both picker tiers, the post-construction sibling and every
  `hierarchy.rs` pre-check that gates a picker call, so a guard cannot drift from the
  picker it guards. Ports **2 → 0 of 513**, reader **2 → 0 of 28**, both denominators
  held; the index unmoved at 4 / 6,782 of 298,975, because what was wrong was never the
  index. **`0125` named eight guards and the complete set is eleven** — the same
  open-set shape that refuted option (ii), arriving a second time on the *guard* side:
  three builders filter a temp pool on a predicate that implies non-empty deps and says
  nothing about the node. **The floor is a hard `assert!`, live in release**, and it was
  seen firing at seed 3 of a `--release` build — `debug_assert!` would have been silent
  in the only build every gate, census and corpus run uses. Two snapshots accepted after
  reading both diffs; one loses a child module whose whole body was `assign o_0 = 1'h0;`.
  **Two defects found on the way, neither this tree's subject and both fixed or owned:**
  `COMMIT.md`'s snapshot-acceptance command named a value the pinned `insta` rejects, and
  a coverage sweep's seed window turned out to be a **five-seed** margin nobody had
  measured — root-caused over 128 seeds rather than classified as a regression.

- `2026-08-31` (`.2a`): **the sweep that stopped was the machine, and the repository's answer
  is a floor rather than a fix.** A child sat four minutes at **zero CPU** in `_dyld_start`;
  the instrument, the program and the repository volume were each ruled out by measurement
  before `syspolicyd` — pegged with **52 hours** of accumulated CPU — was named. Every binary
  invocation now carries a deadline, and a timeout is a **floor, never a smaller number**. No
  system-level repair from inside a clone: the mitigations need `sudo` and are the owner's
  ⇒ [`0126`](../decisions/0126-a-freshly-built-binary-can-stall-before-main-and-a-gate-cannot-tell.md).

- `2026-08-30` (`.2`): **Ruled — and the leaf's own instruction to measure `.1`'s starting
  fact was the one that mattered.** `.1` left `.2` the fact that construction cannot
  contaminate the pool, and told it to measure rather than assume; the index carries **4 of
  298,975** contaminated entries **before any cleanup pass runs**. The writer is
  `intern_gate`'s `fold_constants` short-circuit — **not an in-place rewrite**, so the
  writer set `.0` and `.1` derived from `compact.rs` was structurally unable to contain it,
  and that is what makes option (ii) (*every writer updates the pool*) refusable on
  arithmetic instead of taste. The **reader** figure is the other half and points the other
  way: **2 of 28** calls, **all 28 from the repair**, **0 from construction** — the artifact
  is barely wrong because almost nothing reads a broadly wrong index. Adopt **(i)** with
  **(vi)** as its floor; **(v)** and **(vii)** recorded as unowned. `.3` executes it,
  including the two things `0125` says it owes: tier 2 is a **new** claim rather than an
  extension of `.1`'s zero, and the picker's `panic!` plus eight `hierarchy.rs` guards must
  call the same predicate.

- `2026-08-30` (`.1`): **Measured — and the leaf's own warning about `.0`'s number was right.** *2 of 200 seeds* reads as a rate and is a module count. The **exposure** at the call site is **2 of 28 (7.1 %)**; the **artifact** rate is **2 of 513 output ports (0.39 %)**. Three populations, none convertible into another. The census reads the **artifact** rather than the generator, which repairs `.0`'s method as well as its number: `.0`'s figure came from a probe that was then reverted, leaving a published claim with no producer — one commit after correcting exactly that. Attribution is **leave-one-active**: `fold_proven_gates` alone reproduces the identical two, and a **second** in-place constant rewrite `.0` had not named is **not a cause** — found by reading, cleared by measuring. The reader-side remedy reaches **0 of 513**, validated as an experiment and left to `.2` to rule.

- `2026-08-30`: **Created, from a defect the next leaf tripped over.**
  `pick_terminal_dep_bearing`'s *"structurally cannot return a `Constant`"* is a property of
  the **pool**, and `fold_proven_gates` rewrites nodes in place without updating it. The
  opt-in caller that found this could work around it locally; the **default-on** caller
  cannot, and has been silently failing at the one thing it exists to do.
