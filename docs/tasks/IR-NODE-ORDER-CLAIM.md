# IR-NODE-ORDER-CLAIM: a compaction pass documents an IR invariant the tree does not satisfy

## Metadata

- Tree ID: `IR-NODE-ORDER-CLAIM`
- Status: `done`
- Roadmap lane: `Quality / signoff-grade emission — generator correctness`
- Created: `2026-08-30`
- Last updated: `2026-11-06`
- Owner: repo-local workflow (opened on a measured falsification found while implementing `UNUSED-BITS-OF-SIGNAL.4a1a1`)

## Goal

`ir::compact::compact_node_ids` states, in a comment that explains *why* its remapping is
correct:

> Order-preserving so topological order is preserved. Operands of any Gate keep
> `new_id < parent_new_id` because they had `old_id < parent_old_id` (**IR invariant**).

**The parenthesised invariant does not hold.** This tree owns the gap: establish what
actually depends on node order, then either restore the invariant, weaken the claim to what
is true, or record that nothing depends on it.

## The measurement that opened this tree

`2026-08-30`, default knobs, `dynamic_decision_operand_prob` **off** — so this is the
default artifact and not a knob-reachable state:

- seed 1: gate **665** (`And`) reads operand **823**;
- seed 1, with the knob at `1.0`: gate **74** (`Or`) reads operand **828**.

Both are ordinary combinational gates, not the structured gates the knob touches, so the
violation is **pre-existing** and not produced by `UNUSED-BITS-OF-SIGNAL.4a1a1`'s repair.

**What this does and does not establish.** It establishes that the stated invariant is
false. It does **not** establish that anything is broken: `compact_node_ids` performs a
consistent renumbering either way, and a module whose operands are not id-ordered still
emits legal SystemVerilog, because continuous assignments are order-independent. What is
wrong today is the **claim** — and a false claim in a comment that exists to justify a
correctness argument is worth exactly as much as the argument it justifies.

**Why it matters beyond tidiness.** `operand_id < gate_id` is the cheap, obvious guard for
*"can this node transitively read that node?"*, and it is unsound here.
`UNUSED-BITS-OF-SIGNAL.4a1a1` reached for it, measured it false, and had to take a strictly
stronger route — substituting only a **leaf endpoint**, whose fan-in is empty. The next
author to reach for the id comparison will find the same comment asserting it is safe.

## Non-Goals

- **Not a renumbering pass.** Restoring the invariant by topologically sorting the IR is one
  possible treatment among several, and it changes every emitted artifact.
- **Not a claim that a defect exists.** No incorrect output has been attributed to this. The
  tree may legitimately conclude that nothing depends on node order and that the fix is to
  the comment.
- **Not the acyclicity question.** Whether the combinational graph has a cycle is a
  different property, asserted directly by
  `dynamic_decision_operand_repair_introduces_no_combinational_cycle`; a module can be
  acyclic and not id-ordered, which is exactly the state measured here.

## Acceptance Criteria

- The population is measured: how many gates violate the ordering, in how many modules, at
  default knobs — with denominators.
- The **producer** is attributed: which pass or construction step creates a
  higher-id operand, established by measurement rather than by reading.
- Everything that depends on node order is enumerated — emission order, the projection
  surfaces (`function` / `task` / `generate` / `always_comb`), `compact_node_ids`' own
  argument — with the answer for each.
- The claim in `compact_node_ids` is made true, or narrowed to what is true, with the
  reason recorded.

## Task Tree

- ID: `IR-NODE-ORDER-CLAIM`
  Status: `done`
  Goal: `The comment justifying compact_node_ids' order-preservation says something true, and anything that relies on node order is known.`
  Children: `IR-NODE-ORDER-CLAIM.0`, `IR-NODE-ORDER-CLAIM.1`, `IR-NODE-ORDER-CLAIM.1a`, `IR-NODE-ORDER-CLAIM.2`, `IR-NODE-ORDER-CLAIM.3`

- ID: `IR-NODE-ORDER-CLAIM.0`
  Status: `done`
  Goal: `Register this tree: a load-bearing comment states an IR invariant that two measurements falsify, and the next author to trust it will build an unsound guard on it.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, docs/TASK_TREE.md carries its row, and the measurement is recorded with an explicit statement of what it does NOT establish.`
  Verification: `DONE 2026-08-30. Registered from a falsification measured while implementing UNUSED-BITS-OF-SIGNAL.4a1a1, which needed to know whether a node with a smaller NodeId could transitively read a given gate. MEASURED at default knobs with the knob OFF -- the default artifact: seed 1, gate 665 (And) reads operand 823; and with the knob at 1.0, gate 74 (Or) reads operand 828. Both are ordinary combinational gates rather than the structured gates the knob touches, so the violation is PRE-EXISTING. WHAT IT DOES NOT ESTABLISH, stated rather than left implied: nothing is known to be broken. compact_node_ids renumbers consistently whether or not the input is ordered, and a non-ordered module still emits legal SystemVerilog because continuous assignments are order-independent. What is wrong is the CLAIM. THE COST IS ALREADY PAID ONCE: .4a1a1 reached for operand_id < gate_id as its acyclicity guard, found it false, and had to take the strictly stronger leaf-endpoint route instead -- and the comment that misled it is still there for the next author. NOT FIXED HERE: attributing the producer and enumerating what depends on node order is .1's, and any repair that renumbers changes every emitted artifact.`
  Commit: `this IR-NODE-ORDER-CLAIM.0 commit`

- ID: `IR-NODE-ORDER-CLAIM.1`
  Status: `done`
  Goal: `Measure the population and attribute the producer: how many gates violate the ordering, in how many modules, and which pass or construction step creates a higher-id operand.`
  Acceptance: `TWO INSTANCES ARE NOT A POPULATION and this leaf must not rule on .0's pair. State, at default knobs over a seed sweep: how many gates read an operand at or above their own id, out of how many gates, in how many of how many modules. THEN ATTRIBUTE, BY MEASUREMENT AND NOT BY READING: the candidates are the operand rewrites in ir::compact (fold_proven_gates' remap, merge_equivalent_gates' remap, the associative flatteners) and any construction-time in-place rewrite. The discriminating experiment is leave-one-active, not disable-one -- 0122 (D) records why that distinction cost this repository three wrong answers, and the cost of relearning it is the same here. THE COUNT IS THE SUBJECT: report the violating-gate count under each configuration, never a pass/fail. A PRODUCER WITH A FLOOR: assert the gate denominator beside the hit count, because a scan that matched nothing reports the same comfortable zero as a clean tree. DO NOT WRITE A FIX -- .2 rules it.`
  Verification: `DONE 2026-09-01. THE POPULATION, at default knobs over 40 seeds (generate_module, the flat DUT lane, which hierarchy_depth = 0 makes the shipped default artifact): 197 of 37,809 gates (0.52 %) read an operand at or above their own id, in 35 of 40 modules, over 197 of 113,077 operand edges (0.17 %). EXACTLY ONE violating operand per violating gate -- the gate and edge numerators are the same 197 -- and the kind partition, added because the mechanism below predicted it, is 197 of 197 Node::Constant. .0's pair was 2 of a class this size. THE ATTRIBUTION IS ONE PASS, AND IT IS NOT THE ONE THE COMMENT IS IN. Disabling fold_mixed_associative_constants takes the class 197 -> 0 with the gate denominator held at 37,830 against the baseline 37,809: the class moved, the population did not. Three passes reduce without closing -- fold_proven_gates 197 -> 29, merge_equivalent_gates -> 178, flatten_posthoc_associative_gates -> 193 -- and eight of the fifteen return the baseline with numerator AND denominator identical to the byte. COMPACT_NODE_IDS, WHOSE COMMENT CARRIES THE FALSE CLAIM, IS THE ONE PASS MEASURED NOT TO BREAK IT: disabling it RAISES the count to 250 of 46,526, so on this population it REMOVES 53, and run alone it produces 0 of 44,014. ALL THREE ARMS ARE REPORTED BECAUSE NEITHER SUBSUMES THE OTHER, which is 0122 (D)'s rule applied rather than cited: disable-one asks what is NECESSARY, leave-one-active what is SUFFICIENT ALONE, and here all 15 isolation arms measure 0 -- nothing produces a violation by itself, because the producer needs an earlier pass to create the two same-width constant operands it aggregates. Publishing either arm as THE attribution is the inference 0122 (D) records as wrong. THE MECHANISM, corroborating and predicted BEFORE the kind partition was measured: fold_mixed_associative_constants aggregates a gate's constant operands and calls m.intern_constant, which APPENDS a fresh Constant at the end of the arena and writes it back into an associative gate that is earlier in it -- operand_id > gate_id by construction. The witness is seed 0, gate 48 Add reading operand 1293, a Constant of width 30. THE PRODUCERS ARE TRACKED, which is the half .0 did not have: its figure came from a probe that was reverted, leaving a published number with no command a reader can run (the defect POOL-INDEX-STALENESS.1 corrected). This leaf ships ir_node_order_violation_census in tests/pipeline.rs -- which asserts the gate and operand DENOMINATORS and deliberately asserts nothing about the violation count, because that ruling is .2's -- and scripts/ir_node_order_attribution.py (record docs/toolbox/ir-node-order-attribution.md, TOOLBOX.md section 12 row), whose --self-test derives the candidate set from finalize_generated_module in BOTH directions so a pass added tomorrow trips a floor instead of being silently left out. NOT RULED HERE: what depends on node order, and whether the invariant is restored, the comment narrowed, or the class recorded as harmless, is .2's. NO src/ CHANGE. [CORRECTED 2026-09-01 AT .1a, ADDITIVELY PER 0056 -- THREE DEFECTS, ONE OF THEM THE MECHANISM. (1) THE MECHANISM SENTENCE ABOVE IS WRONG. It says a value the arena does not hold is APPENDED at the end; that is intern_constant's minority branch. max_ast_instances defaults to 1, so the REUSE branch fires whenever the value already exists, returns vec.last() and appends nothing. Measured: of 279 aggregate operands that outrank their gate at install time, 35 (12.5 %) are the fresh append and 244 (87.5 %) are reuse. The real producer is a VALUE-KEYED DEDUP TABLE HANDING BACK THE NEWEST DUPLICATE -- 244 of 244 reuse cases returned the HIGHEST id of their key, 228 of them with more than one instance to choose from, because rebuild_instance_tables repopulates const_instances from the arena in ascending id order and does NOT apply the cap. THE EVIDENCE ABOVE COULD NOT SEPARATE THEM: 197 of 197 operands are Constant is satisfied by both branches, which is 0122 (D)'s does-not-discriminate failure committed inside a leaf that cites 0122 (D). (2) 0.52 % AND 35 OF 40 ARE PROPERTIES OF THE SEED WINDOW 0..40, published as if they were the population -- CLAIM_VERIFICATION.md section 4's named gap. Three windows: 197/37,809 in 35/40 (0.521 %), 164/40,278 in 36/40 (0.407 %), 179/35,792 in 32/40 (0.500 %). The honest form is 0.41-0.52 % of gates in 32-36 of 40 modules. THE KIND PARTITION GOT STRONGER, not weaker: 540 of 540 across all three. (3) compact_node_ids REMOVES 53 is a NET figure (250 - 197 across two different graphs); only removed minus created = 53 is measured. EVERYTHING ELSE RE-DERIVED UNCHANGED: the window-0 census to the digit, the sole necessary producer, the three reducers, the eight inert passes, all 15 isolation arms at 0, and compaction cleared.] CHECKS RUN: scripts/ir_node_order_attribution.py --self-test (7/7); negative_control.sh probe over the self-test, confirming S6 goes RED when a candidate is dropped; the 32-configuration sweep, tree verified clean afterwards; cargo test --test pipeline ir_node_order_violation_census --nocapture; cargo check --all-targets; cargo test; scripts/hygiene.sh; scripts/check_doctrines.sh.`
  Commit: `this IR-NODE-ORDER-CLAIM.1 commit`

- ID: `IR-NODE-ORDER-CLAIM.1a`
  Status: `done`
  Goal: `Re-derive every finding .1 published, and correct what does not hold.`
  Acceptance: `THE TRIGGER IS AN OWNER QUESTION, NOT A FAILING GATE, and that is the point twice over: DOCTRINE_ENFORCEMENT.md section 9 records that nothing in this repository reads a claim published in prose, and .1's own commit passed 14 doctrines, 963 tests and two lint gates with the defect in it. RE-RUN THE PRODUCERS, DO NOT RE-READ THE PROSE -- the census, the self-test, and the decisive attribution arms. THE KNOWN DEFECT, found by reading intern_constant rather than the record: .1 published a MECHANISM sentence -- a value the arena does not hold is APPENDED at the end -- describing one branch of a producer that has two, and max_ast_instances defaults to 1, so the OTHER branch (reuse vec.last(), the most recently created instance of that width/value) is the one that fires whenever the value already exists. Both branches can outrank the gate. The evidence .1 offered -- 197 of 197 violating operands are Constant -- is satisfied by BOTH, which is 0122 (D)'s does-not-discriminate failure committed inside a leaf that cites 0122 (D). MEASURE THE SPLIT, do not reason it: probe is_new at the call site through negative_control.sh, report the counts, and RECONCILE against the census 197 rather than publishing a number from a different population. ALSO OWED: whether the population figure is a property of the seed window 0..40 (a second window, because a point estimate from one window is CLAIM_VERIFICATION.md section 4's named gap), and the net-versus-gross wording on compact_node_ids removes 53. CORRECT ADDITIVELY per 0056 -- no landed sentence in a dated record rewritten; live docs and the book are corrected in place, as .4a1b did. PROMOTE THE PRODUCER: a corrected mechanism whose only leg is prose is the defect being corrected, one revision later. DO NOT WRITE A FIX -- .2 still rules.`
  Verification: `DONE 2026-09-01. THREE OF .1'S CLAIMS DO NOT HOLD; THE LOAD-BEARING CONCLUSION DOES. THE MECHANISM WAS WRONG AND IT IS THE ONE THAT MATTERED. .1 published that the aggregate is a value the arena does not hold, APPENDED at its end. Measured at the call site through negative_control.sh: of 505 aggregate installs, 279 return an id that outranks its gate, and of those only 35 (12.5 %) are that fresh append -- 244 (87.5 %) come from intern_constant's REUSE branch, which appends nothing. max_ast_instances defaults to 1, so reuse fires whenever a constant of that width/value already exists. THE CORRECTED MECHANISM IS SHARPER THAN THE WRONG ONE AND IT IS MEASURED, NOT READ: the producer is A VALUE-KEYED DEDUP TABLE HANDING BACK THE NEWEST DUPLICATE. intern_constant's reuse branch returns vec.last(), and rebuild_instance_tables -- run at the end of fold_proven_gates, merge_equivalent_gates, fold_mixed_associative_constants and compact_node_ids -- repopulates const_instances from the arena in ASCENDING id order and does NOT apply the cap, so last means highest. 244 of 244 reuse cases returned the highest id of their key; 228 of 244 had more than one instance to choose from, so the choice was real and not forced. A table keyed by value has no notion of position, so it hands a gate a node the gate could not have read when it was built. WHY .1 COULD NOT HAVE CAUGHT THIS WITH THE EVIDENCE IT HAD: 197 of 197 violating operands are Constant is satisfied by BOTH branches. That is 0122 (D)'s does-not-discriminate failure, committed inside a leaf whose own Decisions section cites 0122 (D), and it passed 14 doctrines, 963 tests and two lint gates. Nothing read it but the owner asking. DEFECT 2, A POINT ESTIMATE PUBLISHED AS A POPULATION: 0.52 % and 35 of 40 are properties of seeds 0..40. Three windows now: 0..40 gives 197/37,809 in 35/40 (0.521 %), 40..80 gives 164/40,278 in 36/40 (0.407 %), 200..240 gives 179/35,792 in 32/40 (0.500 %) -- an interval of 0.41-0.52 % over 32-36 of 40 modules, which is CLAIM_VERIFICATION.md section 4's rider that .1 did not apply. THE KIND PARTITION REPLICATED AND GOT STRONGER: 540 of 540 across all three windows. DEFECT 3, NET REPORTED AS GROSS: compact_node_ids removes 53 is 250 - 197 across two different graphs; only removed minus created = 53 is measured. DEVELOPMENT_NOTES.md said net; TOOLBOX.md, the book and the leaf said removes. A FOURTH FINDING, FROM THE MACHINE RATHER THAN THE CODE: the first window-0 run STALLED BEFORE main at 0:00.00 CPU and was floored by its deadline at EXIT 124 rather than reporting a smaller number. That is 0126's recorded quirk, confirmed live rather than assumed -- syspolicyd at 12 % CPU with 3,718 minutes accumulated, against the 3,155 minutes 0126 recorded on 2026-08-30. 0126 names loops that shell out without a deadline as unprotected and deliberately does not enumerate them; THIS INSTRUMENT WAS ONE OF THEM, running cargo test 32 times per sweep, and now carries CHILD_TIMEOUT_S raising the existing ProbeError floor so a stalled child is recorded UNMEASURABLE and never prints a digit. WHAT SURVIVES, RE-DERIVED AND NOT RE-READ: the window-0 census to the digit, the sole necessary producer (197 -> 0, denominator 37,830), the three reducers, the eight inert passes numerator and denominator to the byte, all 15 isolation arms at 0, and compact_node_ids cleared. PROMOTED, because a corrected mechanism whose only leg is prose is the defect being corrected one revision later: --attribute-intern (the split, measured at the call site, reconciled against the census rather than differenced from it), --seed-start plus IR_NODE_ORDER_SEED_START on the census so a reader can move the window and falsify the rate, and self-test row S8. NOT RULED HERE: .2 still owns the enumeration and the ruling. NO src/ CHANGE. CHECKS RUN: --self-test (8/8); --attribute-intern; the census at three windows under a deadline; cargo check --all-targets; cargo test; scripts/hygiene.sh; scripts/check_doctrines.sh; tree verified clean after every mutation.`
  Commit: `this IR-NODE-ORDER-CLAIM.1a commit`

- ID: `IR-NODE-ORDER-CLAIM.2`
  Status: `done`
  Goal: `Enumerate what depends on node order, then rule: restore the invariant, narrow the claim, or record that nothing depends on it.`
  Acceptance: `THE ENUMERATION COMES FIRST AND IT IS THE LEAF'S REAL WORK. At least: emit/sv.rs's statement order; the projection surfaces that lower a cone into PROCEDURAL code, where order is NOT free (function / task / cone-function / multi-output-task / always_comb); compact_node_ids' own correctness argument; and any consumer that walks m.nodes assuming operands precede their gate. For each, state whether it is affected and how it was checked. THEN RULE. (i) Restore the invariant by topologically renumbering -- total, and it changes EVERY emitted artifact, so it is an intended output change under COMMIT.md's snapshot-acceptance protocol and needs its own justification beyond tidiness. (ii) Narrow the comment to what is true and state what compact_node_ids actually guarantees (a consistent renumbering), which costs nothing and fixes the thing that is actually wrong. (iii) Assert the invariant somewhere so it cannot silently rot -- only honest if (i) makes it true first. IF THE ANSWER IS THAT NOTHING DEPENDS ON IT, SAY SO PLAINLY AND CLOSE THE TREE: a false comment removed is a real repair, and inventing work to justify the tree would be worse than closing it.`
  Verification: `Completed through .2a and .2b. .2a enumerates the consumers. .2b records the surviving invariant and its gate in decision 0127.`
  Commit: `0eec5096`
  Children: `IR-NODE-ORDER-CLAIM.2a`, `IR-NODE-ORDER-CLAIM.2b`

- ID: `IR-NODE-ORDER-CLAIM.2a`
  Status: `done`
  Goal: `Enumerate every consumer of IR node order and state, per consumer, whether it is affected and how that was checked.`
  Acceptance: `THIS IS THE ENUMERATION .2 CALLS ITS REAL WORK and it comes before any ruling. At least: emit/sv.rs's statement and expression order; the projection surfaces that lower a cone into PROCEDURAL code, where order is NOT free (function / task / cone-function / multi-output-task / always_comb); compact_node_ids' own correctness argument; and any consumer that walks m.nodes assuming operands precede their gate. FOR EACH, state affected-or-not AND HOW IT WAS CHECKED -- a reading of the emitter is a reading and must be labelled one; a test that fails when the order is disturbed is a measurement. DO NOT RULE HERE -- .2b rules.`
  Verification: `DONE 2026-09-01. FIVE CONSUMERS ENUMERATED; FOUR ARE IMMUNE BY CONSTRUCTION AND ONE IS NOT, AND THE ONE THAT IS NOT IS SAVED BY A PROPERTY OF THE POPULATION RATHER THAN BY ITS OWN DESIGN. (1) emit/sv.rs's continuous assigns -- NOT AFFECTED. SystemVerilog evaluates continuous assignments order-independently, and every operand renders through node_ref, which returns const_literal(width, value) for a Node::Constant -- so a constant operand is an INLINE LITERAL and needs no preceding statement at all. Checked by reading node_ref plus the byte-identity oracle. (2) The procedural projection surfaces -- NOT AFFECTED, and immune STRUCTURALLY rather than by luck, which is the opposite of what the leaf expected. cone_function_emit builds its body by a POST-ORDER FAN-IN WALK, pushing each absorbable interior gate after its children, so it DERIVES a topological order instead of assuming the arena is one; its own module docs say so, and its boundary-leaf rule explicitly excludes constants. Checked by reading the walk. (3) compact_node_ids' own correctness argument -- NOT AFFECTED. Its remap scans ascending and assigns consecutive new ids, so it PRESERVES whatever order it is given and neither needs nor establishes operand_id < gate_id; the parenthesised claim is about its INPUT and is simply not load-bearing for its output. Checked by measurement at .1: disabled it gives 250 of 46,526, run alone 0 of 44,014. (4) validate.rs and introspect/analyze.rs -- NOT AFFECTED. Every arena walk found is either a per-node check (validate.rs's operand-bounds and gate-shape passes) or a memoized recursion (analyze.rs's reach/path builders); none carries an operand-indexed accumulator. Checked by reading all seven forward passes the grep returns. (5) metrics.rs's combinational-depth pass -- STRUCTURALLY AFFECTED, AND THE ONLY ONE. It is a single ASCENDING forward walk that reads depth[operand] while filling depth[gate], which is exactly the assumption at issue: an operand that outranks its gate has not been visited, reads 0, and the gate's depth is under-computed. IT IS SOUND TODAY ONLY BECAUSE THE CLASS IS 100 PERCENT CONSTANTS -- a Constant never receives a depth[] entry, so reading it early and late both yield 0. THAT IS A PROPERTY OF THE POPULATION, NOT OF THE PASS, and it is now MEASURED rather than read: ir_node_order_metrics_depth_is_order_independent recomputes the same quantity by memoized recursion, which cannot depend on arena order, and requires agreement. 40 of 40 modules agree, deepest 94, with a floor asserting the window contained a gate at all so a leaf-only sweep cannot report a comfortable 0 against 0. THE ENUMERATION'S REAL RESULT: the falsified invariant is harmless today for one measurable reason -- every violating operand is a Constant -- and the WEAKER invariant that is actually load-bearing is operands precede their gate UNLESS the operand is a Constant. .2b rules on gating that. NO src/ CHANGE. CHECKS RUN: cargo test --test pipeline ir_node_order (2 passed); cargo check --all-targets; cargo test; scripts/hygiene.sh; scripts/check_doctrines.sh.`
  Commit: `this IR-NODE-ORDER-CLAIM.2a commit`

- ID: `IR-NODE-ORDER-CLAIM.2b`
  Status: `done`
  Goal: `Measure the candidate treatments, then rule: restore the invariant, narrow the claim, or record that nothing depends on it.`
  Acceptance: `MEASURE THE TREATMENT, DO NOT PRICE IT BY REASONING -- .1a's Open Question asked how much intern_constant returning vec.first() instead of vec.last() would recover and REFUSED to estimate it; the owner's answer is that refusing to measure what is measurable is not humility. Run it: substitute first() for last() through negative_control.sh, measure the class in the FINISHED module (which counts the remap-propagated route as well as the direct one), and run tests/snapshots.rs, which is the byte-identity ORACLE for the cost. THE COST QUESTION HAS A STRUCTURAL HALF ALREADY: emit/sv.rs's node_ref renders Node::Constant as const_literal(width, value), so a constant NodeId never appears in the emitted text -- but the id still participates in dynamic.sort_unstable() and in structural signatures, so output CAN still move and the snapshot oracle decides it, not that reading. THEN RULE, on .2a's enumeration plus this measurement, and state what the ruling does NOT claim -- the hierarchy lane, the curated knob profiles and the non-DUT lanes stay unmeasured.`
  Verification: `DONE 2026-09-01, decision 0127. TWO TREATMENTS REFUSED WITH NUMBERS, ONE ADOPTED, AND THE ADOPTED ONE IS NOT THE ONE .2 EXPECTED TO BE HONEST. REFUSED (i), TOPOLOGICAL RENUMBERING: it changes EVERY emitted artifact to establish a property .2a measured that nothing depends on. README.md principle 3 makes byte-identical output a guarantee rather than a preference, so spending it needs a beneficiary and the enumeration found none. REFUSED (iv), intern_constant returning vec.first() instead of vec.last() -- THE OPTION .1a RAISED AND DECLINED TO ESTIMATE, MEASURED HERE BECAUSE DECLINING TO MEASURE WHAT IS MEASURABLE IS NOT HUMILITY. Substituted through negative_control.sh, tree restored: 197 -> 34 violating gates, 35 of 40 -> 21 of 40 modules, denominator held at 37,812 against 37,809. It recovers 83 percent AND DOES NOT REACH 0, so it makes the strong invariant no truer and buys no gate. Its cost came from the BYTE-IDENTITY ORACLE rather than from an argument: tests/snapshots.rs moves 3 of 6, and every change is COMMUTATIVE-OPERAND REORDERING (mux_20 ^ and_75 ^ 3 h4 becomes 3 h4 ^ mux_20 ^ and_75) because dynamic.sort_unstable() orders operands by id and a lower-id constant sorts to the front. Semantically neutral, textually real. Paying an intended-output change for 83 percent of a property nothing consumes is the wrong trade, refused on that arithmetic and not on taste. ADOPTED (ii) PLUS (iii), AND (iii) IS THE PART THAT MATTERS. The comment now states what the pass actually guarantees -- the mapping is MONOTONE, survivors visited ascending and taking the next new index, so old_i < old_j implies new_i < new_j -- and says explicitly that the old premise was false, so the sentence cannot be read back as an invariant. THE WEAKER INVARIANT THAT IS TRUE IS NOW GATED: a gate's operands precede it UNLESS the operand is a Node::Constant. .2 said option (iii) was only honest if (i) made the invariant true first, which is correct OF THE STRONG ONE; the weak one is true today without (i), and it is exactly what the consumers rely on -- node_ref renders a Constant as an inline literal needing no statement, wire or name, and metrics.rs never assigns a depth[] entry to a non-gate. ir_node_order_outranking_operands_are_constants is the tripwire and BOTH ITS FLOORS WERE MADE TO GO RED ON PURPOSE (negative_control.sh probe, exit 101 twice, tree restored byte-identical): widening the predicate so non-constants qualify fires the offender assertion, and making the class unreachable fires the vacuity floor, so a window that stopped sampling the class cannot pass silently. WHAT THIS RULING DOES NOT CLAIM, stated rather than left implied: the population is the flat DUT lane at default knobs -- hierarchy_depth > 0, the curated knob profiles and the microdesign/frontend lanes are UNMEASURED; 540 of 540 is an observation over three 40-seed windows and not a proof, which is precisely why the property is gated rather than assumed; and the first() figure is one run of one treatment, not an enumeration of the treatment space. CHECKS RUN: cargo test --test pipeline ir_node_order (3 passed); two negative-control probes; scripts/reverify_run.py --changed re-running 0127's six structural legs; cargo check --all-targets; cargo test; scripts/hygiene.sh; scripts/check_doctrines.sh.`
  Commit: `this IR-NODE-ORDER-CLAIM.2b commit`

- ID: `IR-NODE-ORDER-CLAIM.3`
  Status: `done`
  Goal: `Correct the sites that still state the invariant 0127 ruled false.`
  Acceptance: `Every surviving statement that the arena is in topological order, or that a gate's operands always have smaller ids, is narrowed to the true claim. This is a comment-and-prose leaf: no emitted byte moves.`
  Verification: `DONE 2026-11-06. 0127 CORRECTED ONE COMMENT AND LEFT SIX OTHER SITES SAYING THE SAME FALSE THING, found by a reader-driven rewrite of by-construction.md and then enumerated by git grep over src/ and book/src for topological, IR invariant, strictly smaller and operand_id. Two of the six sit on the one consumer 0127 calls order-dependent: src/metrics.rs carried it as a field doc (always in topological order, no forward references by construction) and as the comment directly above the depth walk (arena-index monotonicity). The others: src/ir/compact.rs's module-level Guarantees list, one fixture test's doc comment there, src/ir/multi_output_task_emit.rs's module docs, and book/src/factorization.md's step 4. WHY 0127 MISSED THEM: it amended the comment that carried the phrase IR invariant, and .2a enumerated consumers of node ORDER rather than statements OF the claim, so a second-order search was never run. ALL SIX ARE CORRECTED: book/src/factorization.md, two in src/metrics.rs, two in src/ir/compact.rs, one in src/ir/multi_output_task_emit.rs. Comments and prose only, so the emitted output cannot move. RESIDUE OF THE SEARCH, READ ONE BY ONE: cone_function_emit.rs and the book's knobs.md and structured-emission.md use topological for an order they derive, which is true; terminals.rs and compact.rs step 3 state the falsity; architecture.md, emit/sv.rs and ir/intern.rs use IR invariant about other properties. Checks: cargo check --all-targets; cargo test --lib ir::compact, ir::multi_output_task_emit and metrics; scripts/hygiene.sh; mdbook build; book_link_scan.py; check_doctrines.sh via the hook.`
  Commit: `IR-NODE-ORDER-CLAIM.3 — the ruling changed one comment and six others still said it`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `IR-NODE-ORDER-CLAIM.3` | `done` | **Corrected `2026-11-06`.** `0127` changed one comment; six more sites, two of them on the only order-dependent consumer, still said the false thing. Comments and prose only. |
| — | **None active — tree `done`** | `done` | All four Acceptance Criteria met. `0127` narrows the claim and gates the weaker invariant that is true; the two renumbering-shaped treatments are refused **with their numbers**. |
| — | `IR-NODE-ORDER-CLAIM.2b` | `done` | **Ruled `2026-09-01`** ([`0127`](../decisions/0127-the-invariant-is-false-nothing-depends-on-it-and-the-weaker-true-one-is-gated.md)). `first()` measured at **197 → 34** (83 %, reaches no gate, moves 3 of 6 snapshots) and **refused**. |
| — | `IR-NODE-ORDER-CLAIM.2a` | `done` | **Enumerated `2026-09-01`.** Four consumers immune by construction; **`metrics.rs`'s depth pass is not** — it is saved only by the class being 100 % `Constant`, now measured at **40/40** modules agreeing with an order-independent recomputation. |
| — | `IR-NODE-ORDER-CLAIM.2` | `done` | The ruling, which depends on what turns out to consume node order — and the honest outcome may be to narrow a comment and close. It waits on `.1a`: a ruling built on `.1`'s mechanism sentence would inherit its defect. |
| — | `IR-NODE-ORDER-CLAIM.1a` | `done` | **Corrected `2026-09-01`.** `.1`'s mechanism was the **minority** branch: **244 of 279** outranking operands come from dedup-table **reuse**, **35** from the append it published. `244/244` reuse cases return the **highest** id of their key. Rate is an interval, **0.41–0.52 %**. |
| — | `IR-NODE-ORDER-CLAIM.1` | `done` | **Measured `2026-09-01`.** **197 of 37,809** gates in **35 of 40** modules; **197 of 197** violating operands are `Constant`; sole necessary producer `fold_mixed_associative_constants` (**197 → 0**), and `compact_node_ids` **removes 53** rather than creating any. |
| — | `IR-NODE-ORDER-CLAIM.0` | `done` | **Registered `2026-08-30`.** `compact_node_ids` calls `operand_id < gate_id` an IR invariant; measured false on the **default** artifact at seed 1 (gate 665 reads operand 823). |

## Decisions

- `2026-08-30` (`.0`): **A comment that justifies a correctness argument is worth what the
  argument is worth.** `compact_node_ids`' remap is fine either way, so nothing visibly
  broke — which is exactly why the claim survived. The cost lands on the *next* reader:
  `UNUSED-BITS-OF-SIGNAL.4a1a1` needed precisely this property, took the comment at its word,
  and only found out because it wrote a test for it.
- `2026-08-30` (`.0`): **The finding is a falsification, not a defect, and the record says so
  in both directions.** Publishing this as *"the IR is broken"* would be an over-claim; filing
  it as *"a comment is stale"* would be an under-claim, because the invariant is the natural
  guard for a reachability question and its absence is what forced a stronger design one
  leaf earlier.

- `2026-09-01` (`.1`): **The pass whose comment states the invariant is the one pass measured
  not to break it.** `compact_node_ids` is where the false claim lives, so it was the obvious
  suspect; disabling it *raises* the count to **250 of 46,526** and it produces **0 of 44,014**
  alone. On this population it **removes 53** violating gates and creates none that either arm
  can see. The producer is `fold_mixed_associative_constants`, three passes away and named in
  no comment about node order.
- `2026-09-01` (`.1`): **Three arms, because `disable one` and `leave one active` answer
  different questions and neither subsumes the other.** `0122` §(D) rules that the
  discriminating experiment is leave-one-active, and it is — for *sufficiency*. Here **all 15**
  isolation arms measure **0**, which alone would read as *"no pass produces this"*: false.
  Disable-one supplies the other half — exactly one pass takes the class to `0`, three reduce
  it, eight are inert to the byte. The producer needs an earlier pass to create what it acts
  on, and only both arms together say so.
- `2026-09-01` (`.1`): **A denominator held constant is what makes a moved class a result.**
  Removing the producer takes 197 → 0 with the gate count at **37,830** against the baseline's
  **37,809**. Without that second number the same row is equally consistent with the generator
  having stopped producing gates.

- `2026-09-01` (`.1a`): **A leaf can cite the rule it is about to break.** `.1`'s Decisions
  section states that `0122` §(D)'s discriminating-experiment rule needs both arms, and in the
  same commit it published a **mechanism** whose evidence — *197 of 197 operands are
  `Constant`* — is satisfied by both branches of the producer. The rule was applied to the
  *pass* question and not to the *branch* question one level down. **The trigger for
  re-asking was the owner, not a gate**, exactly as `DOCTRINE_ENFORCEMENT.md` §9 records: the
  wrong sentence passed 14 doctrines, 963 tests and two lint gates.
- `2026-09-01` (`.1a`): **The corrected mechanism is better than the one it replaces, and that
  is the usual shape.** *"A new node is appended"* is an accident of arena growth. *"A
  value-keyed dedup table hands back the newest duplicate"* is a design property with a name,
  a measurement (**244 of 244** at the highest id, **228 of 244** with a real choice) and a
  consequence `.2` can act on. The wrong answer was the tidier one.
- `2026-09-01` (`.1a`): **A rate published from one seed window is a point estimate wearing a
  denominator.** `197 of 37,809` is exact and reproducible, which is what made *0.52 %* feel
  measured; it is still a property of seeds `0..40`. Two further windows put the interval at
  **0.41–0.52 %**. The partition that replicated — `Constant` at **540 of 540** — is the one
  that was safe to state flatly, and `.1` stated both in the same voice.

## Open Questions

- ~~**Does any procedural projection depend on it?**~~ **ANSWERED by `.2a`: no, and structurally.**
  `cone_function_emit` builds its body by a **post-order fan-in walk**, deriving a topological
  order rather than assuming the arena is one. The order-dependent consumer turned out to be
  `metrics.rs`'s depth pass, which the tree had not suspected.
- ~~**Is the violation reachable at construction, or only through the cleanup passes?**~~
  **ANSWERED by `.1`, `2026-09-01`: only through the cleanup passes.** Every violating operand
  is a `Node::Constant` (**197 of 197**) and the sole necessary producer is
  `fold_mixed_associative_constants`, which runs after every builder. Construction interns a
  gate only once its operands exist, so *"operands precede their gate"* holds of a
  freshly-built module and is broken by a later aggregate.
- ~~**Would `vec.first()` recover the class?**~~ **ANSWERED by `.2b`, and the deferral was the
  mistake.** `.1a` called it *"unmeasured and must not be assumed"* and handed it on; it was
  measurable in one experiment. **Measured: 197 → 34** (83 %, 35 of 40 → 21 of 40 modules,
  denominator held), which **reaches no gate**, and **3 of 6** snapshots move by commutative-operand
  reordering. **Refused with the number** ([`0127`](../decisions/0127-the-invariant-is-false-nothing-depends-on-it-and-the-weaker-true-one-is-gated.md) §(b)).
- **Is the class a fact about the flat lane only?** **Still open, and `0127` says so in terms
  rather than claiming otherwise.** `hierarchy_depth > 0`, the curated knob profiles and the
  microdesign / frontend lanes are unmeasured. The gate
  `ir_node_order_outranking_operands_are_constants` samples the flat lane only, so a hierarchy
  design breaking the weak invariant would not be caught. A successor tree would own that.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-11-06` | `IR-NODE-ORDER-CLAIM.3` | `git grep` over `src/` and `book/src` for the claim's phrasings; `cargo check --all-targets`; focused `cargo test --lib`; `scripts/hygiene.sh`; `mdbook build`; `scripts/book_link_scan.py`. | Six statements across four files narrowed; every other hit read and left, with the reason recorded in the leaf. No emitted byte can move: comments and prose only. |
| `2026-09-01` | `IR-NODE-ORDER-CLAIM.2b` | `cargo test --test pipeline ir_node_order -- --nocapture` (3 passed); two `negative_control.sh probe` runs making the new gate's offender path and vacuity floor go **RED** (exit 101 each, tree restored byte-identical); the `vec.first()` treatment measured under `negative_control.sh` with `tests/snapshots.rs` as the cost oracle; `python3 scripts/reverify_run.py --changed` re-running `0127`'s six structural legs; `cargo check --all-targets`; `cargo test`; `scripts/hygiene.sh`; `scripts/check_doctrines.sh`. | **Two treatments refused with numbers, one adopted.** Topological renumbering **refused** — it changes every artifact for a property with no measured beneficiary. `vec.first()` **measured at 197 → 34** (83 %, 35/40 → 21/40 modules, denominator held at 37,812 vs 37,809): recovers most of the class, **reaches no gate**, and moves **3 of 6** snapshots by commutative-operand reordering — **refused on that arithmetic**. **Adopted:** the comment now states the pass's real guarantee (a **monotone** remap) and that the old premise was false, and the weaker true invariant — *operands precede their gate unless the operand is a `Constant`* — is **gated**, with both floors proved RED on purpose. |
| `2026-09-01` | `IR-NODE-ORDER-CLAIM.2a` | `cargo test --test pipeline ir_node_order -- --nocapture` (2 passed, the new depth-agreement test among them); `cargo check --all-targets`; `cargo test`; `scripts/hygiene.sh`; `scripts/check_doctrines.sh`. | **Four of five consumers are immune by construction; the fifth is immune only by a property of the population.** `emit/sv.rs`'s continuous assigns are order-independent and a `Constant` operand renders as an **inline literal** (`node_ref` → `const_literal`), needing no statement. The procedural projections build their bodies by a **post-order fan-in walk**, deriving topological order rather than assuming it. `compact_node_ids`' remap is order-*preserving*, so the invariant is not load-bearing for its output. `validate.rs` / `analyze.rs` walks are per-node or memoized. **`metrics.rs`'s ascending depth pass reads `depth[operand]` while filling `depth[gate]`** and is sound only because a `Constant` never gets a `depth[]` entry — measured by recomputing with memoized recursion: **40/40 modules agree, deepest 94**, floored on the window containing a gate. |
| `2026-09-01` | `IR-NODE-ORDER-CLAIM.1a` | `scripts/ir_node_order_attribution.py --self-test` (8/8, S8 added for the new probe); `--attribute-intern` (the branch split, measured at the call site through `negative_control.sh`); the census at three seed windows under a 300–420 s deadline; `cargo check --all-targets`; `cargo test`; `scripts/hygiene.sh`; `scripts/check_doctrines.sh`; tree verified clean after every mutation. | **Three of `.1`'s claims fail; the conclusion holds.** (1) **Mechanism wrong**: of **505** aggregate installs, **279** outrank their gate — **35 (12.5 %)** by the fresh append `.1` published, **244 (87.5 %)** by dedup-table **reuse**. **244 of 244** reuse cases return the **highest** id of their key, **228** with more than one instance to choose from. (2) **Point estimate**: 0.52 % is seeds `0..40`; three windows give **197/37,809 · 164/40,278 · 179/35,792** → **0.41–0.52 %** over **32–36 of 40** modules. The `Constant` partition **replicated at 540 of 540**. (3) **Net reported as gross** on `compact_node_ids removes 53`. (4) From the machine: window 0 first **floored at `EXIT 124`** on `0126`'s pre-`main` stall (`syspolicyd` 12 % CPU, **3,718 min** vs `0126`'s 3,155) — the instrument now carries `CHILD_TIMEOUT_S`. Unchanged on re-derivation: window-0 census to the digit, sole necessary producer, three reducers, eight inert passes, 15 isolation arms at 0, compaction cleared. |
| `2026-09-01` | `IR-NODE-ORDER-CLAIM.1` | `scripts/ir_node_order_attribution.py --self-test` (7/7); `negative_control.sh probe` over that self-test, confirming S6 goes RED when a candidate is dropped; the full 32-configuration sweep, tree verified clean after it; `cargo test --test pipeline ir_node_order_violation_census -- --nocapture`; `cargo check --all-targets`; `cargo test`; `scripts/hygiene.sh`; `scripts/check_doctrines.sh`. | **The population, and a producer that is not the pass the claim is in.** 40 seeds, default knobs, flat lane: **197 of 37,809 gates (0.52 %)** in **35 of 40 modules**, **197 of 113,077 operand edges**, one violating operand per gate, **197 of 197** of them `Node::Constant`. Disabling `fold_mixed_associative_constants` alone takes it **197 → 0** with the denominator held at **37,830** vs 37,809; `fold_proven_gates` → **29**, `merge_equivalent_gates` → **178**, `flatten_posthoc_associative_gates` → **193**; eight passes return the baseline numerator *and* denominator to the byte. `compact_node_ids` disabled → **250 of 46,526** (it removes **53**); alone → **0 of 44,014**. All **15** leave-one-active arms are **0**, so nothing is sufficient alone. Both producers are tracked — the census test and the instrument — which is what `.0`'s reverted probe was not. |
| `2026-08-30` | `IR-NODE-ORDER-CLAIM.0` | An assertion over every gate's operands in `tests/pipeline.rs`, run against the knob-off control and the knob-on arm at default knobs, seeds 1–8; the temporary control-arm probe reverted afterwards and the tree verified clean. | **The stated IR invariant is false on the default artifact.** Seed 1, knob **off**: gate 665 (`And`) reads operand 823. Knob on: gate 74 (`Or`) reads operand 828. Both ordinary combinational gates, so the violation is pre-existing rather than knob-induced. Recorded with an explicit statement that **no defect is attributed** — `compact_node_ids` renumbers consistently either way and the emitted SV stays legal; what is wrong is the claim. `UNUSED-BITS-OF-SIGNAL.4a1a1` consequently took the strictly stronger leaf-endpoint guard rather than the id comparison. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `IR-NODE-ORDER-CLAIM.3` | `IR-NODE-ORDER-CLAIM.3 — the ruling changed one comment and six others still said it` | Comments and prose only. |
| `IR-NODE-ORDER-CLAIM.2b` | `IR-NODE-ORDER-CLAIM.2b — the invariant is false, nothing depends on it, and the weaker true one gets the gate` | The ruling (`0127`). Narrows `compact_node_ids`' comment and gates the weak invariant. **The only leaf in this tree that touches `src/`** — a comment. |
| `IR-NODE-ORDER-CLAIM.2a` | `IR-NODE-ORDER-CLAIM.2a — four consumers are immune by construction, one by a property of the population` | Enumerates every consumer of node order and measures the only order-dependent one. **No `src/` change.** |
| `IR-NODE-ORDER-CLAIM.1a` | `IR-NODE-ORDER-CLAIM.1a — the mechanism was the minority branch, and the rate was one window` | Corrects three of `.1`'s claims additively per `0056`; promotes `--attribute-intern`, `--seed-start` and a `0126` deadline. **No `src/` change.** |
| `IR-NODE-ORDER-CLAIM.1` | `IR-NODE-ORDER-CLAIM.1 — 197 of 37,809, and the producer is not the pass that claims it` | Ships `ir_node_order_violation_census` (`tests/pipeline.rs`) and `scripts/ir_node_order_attribution.py` + its record. **No `src/` change** — the ruling is `.2`'s. |
| `IR-NODE-ORDER-CLAIM.0` | `IR-NODE-ORDER-CLAIM.0 — a comment states an IR invariant the tree does not satisfy` | Registers this tree from a falsification measured while implementing `UNUSED-BITS-OF-SIGNAL.4a1a1`. **No `src/` change.** |

## Changelog

- `2026-08-30`: **Created, from a guard that turned out to be unsound.**
  `UNUSED-BITS-OF-SIGNAL.4a1a1` needed to know whether a lower-id node could transitively read
  a given gate. `ir::compact::compact_node_ids` says it cannot, in a comment calling
  `operand_id < gate_id` an *IR invariant*. Measured false on the default artifact at seed 1.
  The repair took a stronger route; the comment is still there.

- `2026-09-01` (`.1`): **Measured and attributed.** The class is **197 of 37,809** gates in
  **35 of 40** default-knob modules, every violating operand a `Constant`, and the sole
  necessary producer is `fold_mixed_associative_constants` — which interns an aggregate onto
  the end of the arena and writes it back into an earlier gate. `compact_node_ids`, whose
  comment carries the claim, is measured to **remove** 53 of them and create none. `.2` now
  has a producer to rule against, and three of its four Open Questions are its own.

- `2026-09-01` (`.1a`): **Re-derived on an owner challenge; three claims corrected.** `.1`'s
  mechanism named `intern_constant`'s **append** branch, which is **35 of 279**; the producer is
  the **reuse** branch handing back the **newest duplicate** (**244 of 244** at the highest id of
  its key). `0.52 %` was one seed window — the interval is **0.41–0.52 %**. `removes 53` is a
  **net** figure. The conclusion `.1` was written to establish is untouched, and the `Constant`
  partition replicated at **540 of 540** across three windows.

- `2026-09-01` (`.2a`): **The enumeration found one order-dependent consumer, and it is not in
  the emitter.** `metrics.rs`'s combinational-depth pass walks the arena ascending and reads
  `depth[operand]`; it is sound only while every outranking operand is a `Constant`, which never
  receives a `depth[]` entry. Now measured at **40/40** against an order-independent
  recomputation. The projections turned out immune *structurally* — they topologically sort —
  which is the opposite of what the leaf expected to find.

- `2026-09-01` (`.2b`): **Closed.** `0127` rules: the invariant is false, nothing depends on it,
  topological renumbering and `vec.first()` are both **refused with their measured numbers**, and
  what lands is the weaker invariant that is true — *operands precede their gate unless the
  operand is a `Constant`* — with a gate whose floors were made to go RED on purpose. All four
  Acceptance Criteria met. The tree opened on a false comment and closes on a true gate.
