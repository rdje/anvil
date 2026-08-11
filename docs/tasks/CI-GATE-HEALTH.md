# CI-GATE-HEALTH: the E4 backstop has been red since at least `2026-06-24`, on three independent defects, and nothing in the repository observes that

## Metadata

- Tree ID: `CI-GATE-HEALTH`
- Status: `active`
- Roadmap lane: `Workflow / gate quality — the E4 backstop`
- Created: `2026-08-11`
- Last updated: `2026-08-12`
- Owner: repo-local workflow

## Goal

`.github/workflows/*` runs green on a push to `main`, so that the enforcement layer
`DOCTRINE_ENFORCEMENT.md` §7 calls **un-bypassable** is actually executing.

## Non-Goals

- **Not** a redesign of what CI covers. The workflow already mirrors `COMMIT.md`'s
  non-negotiable checklist; this tree makes the existing gate run, it does not widen it.
- **Not** the heavy downstream matrix. `ci.yml`'s own header says the multi-hour
  `tool_matrix` gates stay local by design, and that stands.
- **Not** a licence to weaken a check to make it pass. A green obtained by deleting an
  assertion is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies.

## Acceptance Criteria

- Every registered workflow **parses**, so GitHub can schedule it at all.
- The `CI` workflow completes inside its job timeout, with `cargo test` and
  `mdbook test book` both green.
- Each repair is verified by a **named, re-runnable oracle** that reproduced the failure
  first — not by pushing and hoping.
- The measured cost of the slow path is recorded, and reducing it is owned by a leaf
  rather than left as a comment.

## Task Tree

- ID: `CI-GATE-HEALTH`
  Status: `active`
  Goal: `The E4 backstop runs green on a push to main.`
  Children: `.1` (diagnose all three), `.2` (the unparseable workflow), `.3` (the mdBook doctest), `.4` (the job timeout), `.5` (the 36-minute test binary), `.6`–`.8` (registered `2026-08-12` on re-audit: confirm the repairs against real CI, gate the parse class, record the E4 finding in layer C)

- ID: `CI-GATE-HEALTH.1`
  Status: `done`
  Goal: `Root-cause every red signal on the last push, from CI's own artifacts rather than by guessing, and register what is found.`
  Acceptance: `The last push (614ad7e, 2026-08-08) produced two red signals and the run before it produced a third that the second masked. Each must be root-caused to a named file and line with a locally re-runnable reproduction, never to a plausible story. A defect is only handled if a task-tree owns it (0041), so anything found is registered here before any repair.`
  Verification: `DONE — THREE INDEPENDENT DEFECTS, and the headline is that the un-bypassable layer has not been green since at least 2026-06-24. DOCTRINE_ENFORCEMENT.md §7 calls CI "the un-bypassable backstop … a non-compliant branch cannot merge", and §9 already states the honest limit — "only as strong as CI actually running". It has not been running to green for ~7 weeks, and nothing in the repository observes that, which is why this is a tree and not a fix. (1) THE CI WORKFLOW EXCEEDED ITS JOB TIMEOUT. Annotation on 614ad7e, quoted: "The job has exceeded the maximum execution time of 45m0s". Per-step timings from the GitHub API: doctrine enforcement 35 s, cargo fmt 2 s, cargo clippy 26 s, then cargo test CANCELLED at 2,644 s against ci.yml's timeout-minutes: 45. The run before it (2026-06-24) finished cargo test in 2,464 s — INSIDE the limit — so this is a threshold that was crossed by drift, not a new breakage, and the identical 45m20s wall time on both the 2026-07-25 and 2026-08-08 runs is the timeout firing, not a coincidence. (2) mdbook test book FAILS, AND (1) HAD BEEN HIDING IT. On 2026-06-24, cargo test passed and the very next step failed in 0 s; on 2026-08-08 the timeout meant that step never ran, so the run's conclusion changed from failure to cancelled while a second defect sat unrepaired behind it. Cause, read from the log rather than inferred: book/src/agent-mcp.md carries TWO fenced blocks with NO language tag, at lines 174 and 245. mdbook hands an untagged fence to rustdoc as a Rust doctest, so it tries to COMPILE PROSE — "expected one of ! or ::, found :" on the resource URI anvil://catalog/knobs, and "unknown start of token: \u{b7}" on the middle dots separating the tool names. REPRODUCED LOCALLY, which is what makes it a defect rather than a report: mdbook test book exits 101 with those exact two FAILED doctests. A census over all 30 chapters finds exactly these 2 untagged fences and no others, so the fix is bounded and the class is closed at the same time. (3) THE action-selftest WORKFLOW HAS NEVER PARSED. It fails in 0 s with zero jobs and GitHub's own "This run likely failed because of a workflow file issue". The decisive evidence is not the message: the workflows API lists it with name = ".github/workflows/action-selftest.yml" while its three siblings list as CI, Deploy mdBook to GitHub Pages and Release — GitHub falls back to the PATH exactly when it cannot read the file's own name: key, so the file has never once been parsed since it landed 2026-06-21. LOCATED EXACTLY, with a parser rather than by eye: ruby -ryaml reports "mapping values are not allowed in this context at line 99 column 43", which is `run: echo "Self-test skipped clean: no downstream tools on the runner."` — a PLAIN (unquoted) YAML scalar may not contain ": ", and column 43 is that colon. The file is otherwise clean: no tabs, no CR, and its non-ASCII is confined to prose comments. THE SLOW PATH IS MEASURED, NOT ESTIMATED, and it is one binary. Attributing wall-clock between consecutive "Running <binary>" timestamps in the 2026-06-24 log: tests/pipeline.rs 2,193.3 s of the 2,464 s step = 89.0 %, against unittests src/lib.rs 70.1 s, tests/book_examples.rs 159.2 s, and every other target under 5 s. That is registered as .5 rather than acted on here, because tests/ is CODE under the docs/TASK_TREE.md boundary and because making a slow test fast is a different question from making a red gate green. ONE INFERENCE WAS RECORDED HERE AS A FACT AND IS CORRECTED IN PLACE ON RE-AUDIT (2026-08-12), because a wrong recorded fact is worse than none: this leaf first said "the binary self-reports 15 passed; 1 ignored" against 134 #[test] in the file, and offered the mismatch to .5 as a mystery to explain. THERE IS NO MYSTERY — THE PAIRING WAS THE DEFECT. cargo's output is BLOCK-BUFFERED through a pipe, so GitHub timestamps the flush and not the event: four zero-test binaries (divergence_e2e, frontend_parity, hunt_e2e, microdesign_parity) print their Running lines and their whole output inside the SAME millisecond as pipeline.rs's, and a line-order parse attributes the first "test result:" it meets to the wrong binary. The "finished in 0.00s" on that very line is the tell, and it was in the log the whole time. THE 134 IS VERIFIED REAL and is not an artefact: line-anchored grep gives 134, occurrences inside string literals 0, and 134 following fn declarations. WHAT SURVIVES AND WHAT DOES NOT: the 2,193.3 s attribution stands, because it rests on the interval between two consecutive Running lines under sequential binary execution and never on a result line; the per-binary PASS COUNT read from this log does not stand and is withdrawn. .5 therefore starts from a local, unbuffered measurement rather than from a phantom to explain. THE TRANSFERABLE RULE, which is why this is written out rather than quietly edited: a buffered log gives reliable ORDER and unreliable TIME, so any measurement taken from it must rest on the ordering of markers, never on which line landed at which timestamp. bash scripts/check_doctrines.sh green on all 10.`
  Commit: `5fa5239`

- ID: `CI-GATE-HEALTH.2`
  Status: `done`
  Goal: `Make .github/workflows/action-selftest.yml parse, so GitHub can schedule it at all.`
  Acceptance: `Line 99's plain scalar is quoted or made a block scalar, in the style the rest of the file already uses. Verified BEFORE the push by a real YAML parser (ruby -ryaml, the one that located it), not by reading it — the file has looked correct to every reader for seven weeks. The post-push oracle is named in advance and is not "the run went green": the workflows API must list this workflow under its name: ("Action self-test") instead of its path, because that fallback is precisely the parse failure's signature. NOTE the run may still legitimately not appear — its on.push.paths filter means an ordinary commit does not trigger it — so "no run" and "a green run" are BOTH passes here and "a run titled by path" is the only failure.`
  Verification: `DONE — the file parses, for the first time since it landed 2026-06-21. THE FIX IS ONE LINE AND THE REASON IT WAS INVISIBLE IS THE INTERESTING PART: run: echo "Self-test skipped clean: no downstream tools on the runner." is a PLAIN YAML scalar, and a plain scalar may not contain ": " — the parser reads clean: no as a nested mapping key and aborts the document at line 99 column 43. It is idiomatic shell, it is correct English, and it reads as obviously fine to a human; only a parser sees it. Repaired by making the body a BLOCK scalar (run: \x7c), which is the form the rest of this file already uses for every multi-line step, so the fix is a consistency restoration rather than an escape trick. A comment records the mechanism at the site, because the next author writing a one-line run: with a colon in it will reintroduce it otherwise. THE ORACLE, run before any push because CI's loop is 45 minutes: ruby -ryaml over all four workflows plus the composite action.yml — all five parse, and action-selftest.yml now yields name="Action self-test" where GitHub had been falling back to the path. NEGATIVE-CONTROLLED, and the control is the defect itself rather than a synthetic one: reverting the block scalar to the original plain form via scripts/negative_control.sh (which refuses a zero-count substitution, so the mutation is proved to have landed) makes the parser FAIL, and the restore is verified byte-identical. THE POST-PUSH ORACLE IS NAMED IN ADVANCE, and it is deliberately not "the run went green": gh api repos/rdje/anvil/actions/workflows must list this workflow under name: "Action self-test" instead of its path. The workflow may legitimately not run at all — its on.push.paths filter covers only action.yml, scripts/anvil_hunt_action.sh and itself — so no-run and green-run are both passes, and a run titled by PATH is the only failure. HONEST LIMIT: this proves GitHub's YAML parser will accept the document, since ruby's is a conforming YAML 1.1 parser and the failure mode was a spec-level one. It does not prove the JOB will pass, which needs a run this commit does not trigger.`
  Commit: `0bfe6bb`

- ID: `CI-GATE-HEALTH.3`
  Status: `done`
  Goal: `Make mdbook test book green: the two untagged fences in book/src/agent-mcp.md stop being compiled as Rust.`
  Acceptance: `Tag both fences text so rustdoc skips them. Do NOT rewrite the prose to appease the compiler — the middle dots and the anvil:// URIs are correct documentation and the defect is the missing tag. The oracle is mdbook test book exiting 0, having exited 101 on the same tree beforehand, so the control is the reproduction itself and needs no mutation. Also state the version gap honestly: CI pins mdbook v0.4.40 while the local check runs v0.5.2, so the local green is strong evidence and not proof of the pinned version's behaviour. An untagged-fence census over book/src is re-run to confirm the class is empty afterwards, not just these two instances.`
  Verification: `DONE — mdbook test book goes 101 -> 0, and the whole diff is two backtick fences gaining the word text. THE DEFECT IS THE MISSING TAG, NOT THE PROSE, and the fix respects that: mdbook hands a fence with NO language to rustdoc as a Rust doctest, so the two blocks listing the MCP tool names and the anvil:// resource URIs were being COMPILED — failing on "unknown start of token: \u{b7}" (the middle-dot separators) and "expected one of ! or ::, found :" (the URI scheme). Rewriting that prose to satisfy a compiler would have damaged correct documentation to work around a two-character omission; tagging the fences text is the repair. THE ORACLE IS THE REPRODUCTION, so no synthetic control is needed and none is claimed: mdbook test book exited 101 on this tree beforehand with exactly the two FAILED doctests CI reported, and exits 0 after. mdbook build book also 0. THE DIFF IS PROVED MINIMAL rather than asserted: git diff over book/src/agent-mcp.md is 2 insertions / 2 deletions, both of them ``` -> ```text, so no rendered word changed and no other chapter was touched. THE CLASS IS CLOSED, NOT JUST THE INSTANCE: a census over all 30 book/src chapters now reports 0 untagged fences, where it reported exactly these 2 before — so this cannot recur silently from a neighbouring chapter that was already broken. VERSION GAP STATED RATHER THAN GLOSSED, as the acceptance required: the local oracle is mdbook v0.5.2 while ci.yml pins v0.4.40, so the green is strong evidence and not proof of the pinned build. It is strong because the behaviour relied on is mdbook's oldest and most stable rule — only untagged and rust-tagged fences reach rustdoc — and because the failure being repaired was itself produced by v0.4.40 on exactly these two fences. bash scripts/check_doctrines.sh green on all 10, BOOK-LINK-TARGETS and ENUMERATION-PARITY's SUMMARY.md pair included.`
  Commit: `74f0979`

- ID: `CI-GATE-HEALTH.4`
  Status: `done`
  Goal: `Give the CI job a timeout that fits the work it is actually asked to do.`
  Acceptance: `THE MEASUREMENT DECIDES THE NUMBER, and the number is not chosen to fit today: cargo test measured 2,464 s green and 2,644 s when cancelled, so a 45-minute ceiling sits inside the observed range and will keep firing. Raise it with the headroom stated as a multiple of the measured cost, exactly as this repository derives every other limit — a figure picked by eye would be an imported number wearing a unit. THIS IS EXPLICITLY THE SYMPTOM, NOT THE CAUSE, and saying so is the point: .5 owns the 89 % that makes the number necessary, and the ratchet applies here too — lowering this timeout again once .5 lands is free and expected. DO NOT raise it to something so large that a genuinely hung job burns a runner for hours; the timeout's other job is to bound a hang, and that job is still live.`
  Verification: `DONE — 45 -> 90 minutes, and the number is arithmetic over two measurements rather than a round figure that felt safe. THE OLD CEILING SAT INSIDE THE RANGE OF THE WORK IT BOUNDED, which is why it fired rather than protected: cargo test measured 2,464 s green on 2026-06-24 and was CANCELLED at 2,644 s on 2026-08-08, so 45 min = 2,700 s fell BETWEEN two observations of the same step. THE DERIVATION, re-runnable as arithmetic: floor = 2,644 s (the cancelled step, itself only a LOWER bound since the step never finished) + ~75 s of other steps (doctrine driver 35, clippy 26, fmt 2, checkout/setup ~12) = 2,719 s = 45.3 min — i.e. a green job today ALREADY exceeds the old limit, which explains why every push since has been red rather than merely slow. drift = 2,644 - 2,464 = 180 s over the six weeks between the two runs. ceiling = floor + 10 x drift = 4,519 s = 75.3 min, rounded up to the next modest boundary = 90 min, which is 1.99x the floor. Ten increments of the measured drift is roughly a year at the observed growth rate, so this does not need re-raising every few weeks — the failure mode of a ceiling fitted to today, which is what 45 had become. THE TIMEOUT'S OTHER JOB IS PRESERVED AND WAS NOT FORGOTTEN: a wedged job still dies at 90 minutes, well inside GitHub's own 6-hour hosted cap, so this buys headroom without turning the bound off. THIS IS EXPLICITLY THE SYMPTOM AND THE RECORD SAYS SO AT THE SITE: tests/pipeline.rs is 2,193 s = 89.0 % of the step, owned by .5, and the comment in ci.yml states that lowering this number again afterwards is free and expected — the same ratchet direction the containment doctrine uses, where lowering a limit needs no authority and raising one does. ORACLE: ruby -ryaml over all four workflows plus action.yml — all five parse, and ci.yml reads back timeout-minutes = 90 across 10 steps, so the value landed where it was aimed rather than into a comment. The arithmetic above reproduces from the two cited measurements with no hidden constant.`
  Commit: `f6d2e3c`

- ID: `CI-GATE-HEALTH.5`
  Status: `pending`
  Goal: `tests/pipeline.rs costs 2,193 s — 89.0 % of the whole cargo test step. Find out why, and reduce it.`
  Acceptance: `CODE LEAF: tests/ is code under the docs/TASK_TREE.md boundary, so this leaf owns the change before any edit. DO NOT CHASE THE 15-vs-134 QUESTION .1 ORIGINALLY POSED — it was withdrawn on re-audit (2026-08-12) as a log-pairing artefact of block-buffered output, and 134 #[test] is verified real. Start instead from a LOCAL, unbuffered run, because the CI log can no longer be asked for per-test cost: it gives reliable order and unreliable time. Measure per-test cost before changing anything (cargo test --test pipeline -- --nocapture --test-threads=1, or a nextest run), because a suite dominated by ONE test and a suite of many uniformly slow tests have different repairs. LEGITIMATE OUTCOMES INCLUDE "it is correctly this expensive": this crate's tests generate and validate real RTL, and decision 0003's resource-safe validation policy exists because that work is genuinely heavy. If so, the repair is parallelism or partitioning in ci.yml, never deleting coverage — and NEVER weakening tests/snapshots.rs, the byte-identical guard, which COMMIT.md protects by name. Whatever lands, .4's raised timeout should come back down afterwards.`
  Verification: `pending`
  Commit: `pending`

- ID: `CI-GATE-HEALTH.6`
  Status: `pending`
  Goal: `Confirm the three repairs against the real GitHub, on the first push that runs CI — because none of them is verified there yet.`
  Acceptance: `REGISTERED 2026-08-12 ON RE-AUDIT, because "verified locally, will be checked when someone next pushes" is state that lives in a conversation and therefore does not exist. .2/.3/.4 each named a post-push oracle in its own Verification; nothing owned the act of reading them, and an unowned obligation is exactly what 0041 §(f) refuses. THE THREE ORACLES, already named and not to be renegotiated here: (1) gh api repos/rdje/anvil/actions/workflows must list action-selftest under name: "Action self-test" rather than under its PATH — path-titled is the parse-failure signature, and NOTE that no run at all is also a pass, since that workflow's on.push.paths filter covers only action.yml, scripts/anvil_hunt_action.sh and itself; (2) the CI run completes inside timeout-minutes: 90, and its per-step timings are recorded so .4's floor and drift get a THIRD data point rather than staying a two-point line; (3) the mdbook test book step reaches conclusion success, which it has not done since before 2026-06-24. IF ANY OF THE THREE FAILS, this leaf does not repair it — it records what was observed and registers the repair, so that a red CI never again becomes a fact only a human happens to notice. NO PUSH IS REQUESTED BY THIS LEAF: the cadence is 250 (0041 §(d.2)) and below it an agent neither pushes nor re-raises it, so this leaf simply waits for the push that the cadence produces.`
  Verification: `pending`
  Commit: `pending`

- ID: `CI-GATE-HEALTH.7`
  Status: `done`
  Goal: `Gate the defect class .2 repaired: no tracked workflow or composite-action file may fail to parse.`
  Acceptance: `REGISTERED 2026-08-12 ON RE-AUDIT. .2's finding was deferred to the owner as "whether that earns a check is your call", and on re-reading that was the wrong disposal: DOCTRINE_ENFORCEMENT.md's own thesis is that a rule which is not mechanically checked is a suggestion, and §8(E) says a project ADDS a doctrine by writing check_<id>.sh plus one registry line. A parse check mints no policy — it does not decide how work is done, it asserts that a file the enforcement architecture DEPENDS ON can be read at all — so the "not an agent's to mint" reservation that correctly applies to a concurrency cap does not apply here. THE SUBJECT IS UNOWNED, which is §10's actual test for a new doctrine rather than an assertion inside an existing one: none of the ten registered doctrines opens .github/workflows/ at all. THE ARCHETYPE IS STRUCTURAL (§3): re-derives a fact about the tree, cannot be faked, cheap enough for pre-commit. THE PARSER IS THE DESIGN RISK AND IS SETTLED HERE RATHER THAN DISCOVERED: python3 in this repository has NO pyyaml (measured), ruby ships psych 3.1.0 both on macOS and on ubuntu-latest, so ruby is the parser — and the absence of EVERY parser must be a LOUD FAILURE, never a skip, because a check that silently degrades to a presence test is the §9 vacuity failure this doctrine family exists to prevent (the same choice verify_changes_archive.sh already makes when neither shasum nor sha256sum is present). COUNT-FLOORED on a DERIVED floor: at least as many files parsed as git ls-files reports under .github/workflows/ plus the root action.yml, so a broken extractor fails rather than passes with zero files. NEGATIVE CONTROL IS FREE AND ALREADY DEMONSTRATED at .2: reverting the block scalar to a plain one makes the parser fire. REMEMBER THE ENUMERATION COST BEFORE STARTING, since it is what makes this a slice rather than a one-liner: ENUMERATION-PARITY holds the doctrine registry against §10's table and FOUR fenced sites (README.md, book/src/architecture.md, docs/knowledge/doctrine-enforcement.md, CODEBASE_ANALYSIS.md), so an eleventh doctrine touches all five or the gate fails.`
  Verification: `DONE — WORKFLOW-PARSE is the ELEVENTH registered doctrine, and the driver reports all 11 holding with ENUMERATION-PARITY at exact parity over 11 entries and every one of the four fenced sites naming it. WHAT IT ASSERTS: every tracked .github/workflows/* and action.yml parses, AND carries at least one document whose root is a mapping. THE SECOND HALF IS ANTI-VACUITY, NOT SCHEMA VALIDATION, and it is load-bearing: an EMPTY file is perfectly valid YAML that parses into ZERO documents, so "did it parse?" alone would pass a file carrying no workflow whatsoever — the exact vacuous pass this doctrine family exists to remove. It stops there deliberately: no assertion about on:, jobs: or runs:, which would be schema validation this check does not do and GitHub does better. THE PARSER WAS SETTLED IN ADVANCE, AS THE ACCEPTANCE REQUIRED: python3 here has no pyyaml (re-measured), ruby ships psych 3.1.0. Psych.parse_stream is used rather than any load — it builds the node tree and constructs NO Ruby objects, so the verdict is pure SYNTAX and cannot trip over a tag psych declines to instantiate, an alias depth, or a safe-load policy, and it reads every document rather than the first. Note psych 3.1.0 has no unsafe_load_file at all, which a load-based first draft would have discovered the hard way. NO PARSER IS A LOUD FAILURE AND THAT IS PROVEN, NOT PROMISED: the control runs the check under a PATH built to contain every tool it needs EXCEPT ruby, and requires exit 1 with a message naming the missing parser. Trimming PATH is not sufficient on macOS, where ruby sits in /usr/bin beside git, so the probe builds a shim directory of symlinks — and it asserts ruby is absent from that directory before trusting the result. NEGATIVE-CONTROLLED ON A CONSTRUCTED FIXTURE (0047 rung R1, so there is no substitution to mis-apply): scripts/control_workflow_parse.sh, 13 rows, all PASS. Six fire — and the FIRST replays the real 2026-06-21 line verbatim in shape, so if that row ever goes silent the gate has stopped protecting what it was written for; the others are a tab indent, an unclosed quote, a bad indent, an EMPTY file, and a document whose root is a sequence. Five assert SILENCE on the near-misses that would get a gate deleted: the block-scalar repair .2 actually applied, the same message quoted, a colon with NO following space (legal in a plain scalar), the on: key YAML 1.1 reads as boolean true, and a multi-document file. The 13th proves an empty file LIST fails rather than reading as clean. The control discriminates exit codes — 1 is a breach, 0 is silent, anything else is THE CHECK IS BROKEN — carrying forward the lesson MARKDOWN-TABLE-CONTINUITY.4 paid for hours earlier, where a bare nonzero test read a syntax error as four correct firings. THE §9 VACUITY TEST WAS RUN ON ALL FOUR NEW FENCED SITES AND IT CAUGHT SOMETHING, WHICH IS THE PART WORTH READING. The first probe mutated WORKFLOW-PARSE to WORKFLOW-PARSED-OUT and every site reported SILENT. That is not a defect in the sites: covers_fenced_set greps for a SUBSTRING, and the id is a substring of its own replacement. Re-run with a non-containing token, all four FIRE. The finding is real and general — the predicate is satisfied by any longer token containing the id — so it is recorded as an honest limit AT THE PREDICATE, with the measurement that makes it a statement about present risk rather than immunity: no registered id is a substring of another (11 ids, 0 pairs), and no site contains a superstring without the id. It is deliberately NOT tightened to a word boundary, because these fences hold ids inside backticks, mid-sentence, and at list heads, so a boundary model would encode an assumption about surrounding punctuation whose failure mode is CRY WOLF on a correct document. THE TRANSFERABLE RULE: a vacuity probe must DELETE its subject, never RENAME it — a rename tests the mutation you wrote, a deletion tests the predicate. bash scripts/check_doctrines.sh green on all 11; mdbook build book clean.`
  Commit: `this commit`

- ID: `CI-GATE-HEALTH.8`
  Status: `pending`
  Goal: `Record in layer C what this tree measured about E4, so the finding outlives the tree that found it.`
  Acceptance: `REGISTERED 2026-08-12 ON RE-AUDIT, and the gap it closes is a memory-architecture one rather than a CI one. MEMORY_ARCHITECTURE.md §4 routes "a durable fact that will matter beyond this unit of work" to a decision record; §3 makes task files layer B, which is per-unit work memory that closes with the unit. The finding here is not per-unit: DOCTRINE_ENFORCEMENT.md §7 calls E4 the layer that "cannot be defeated from a clone", §9 concedes it is "only as strong as CI actually running", and this tree turned that conceded limit into a MEASURED one — ~7 weeks red, three unrelated defects accumulated, discovered only because a human asked. Left in a task file it is lost the day the tree closes. WHAT THE RECORD MUST CONTAIN, so it is not merely a retelling: the measured instance with its dates; WHY no ordinary doctrine check can observe it (a check must be deterministic and network-free per §4(3), and CI's verdict lives behind an API — so this limit is STRUCTURAL, not an unwritten check, which is the part a later session would otherwise re-derive); and the honest boundary that .7's parse check narrows the class of defects that can start CI but does nothing about a gate that runs and is simply never read. DOCTRINE_ENFORCEMENT.md §9's honest-limits list is amended to cite the record, since that list already carries this claim in the abstract and can now carry it with a measurement. DO NOT propose scheduled CI here: the tree's Open Questions records it as owner-facing on cost grounds, and a decision record is not the place to mint a workflow policy.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `CI-GATE-HEALTH.8` | `pending` | The E4 finding is layer-C material sitting in a layer-B file; it dies when this tree closes. `.7` has now fixed the boundary that record must state — the parse class is gated, the *unread verdict* is not. |
| 2 | `CI-GATE-HEALTH.6` | `pending` | Waits for the cadence's next push — no push requested. |
| 3 | `CI-GATE-HEALTH.5` | `pending` | The 89 %. A code leaf, and the one that makes `.4`'s number shrink again. |
| — | `CI-GATE-HEALTH.7` | `done` | **`WORKFLOW-PARSE` is the eleventh doctrine**, and the driver reports all 11 holding. Parses every tracked workflow + `action.yml` **and** requires a mapping document, because an *empty* file parses into zero documents. Ruby psych via `parse_stream` (pure syntax, no object construction); **a missing parser fails loudly**, proven under a PATH built without `ruby`. 13-row constructed-fixture control whose first row replays the real `2026-06-21` line. |
| — | `CI-GATE-HEALTH.4` | `done` | **45 → 90 min, derived rather than picked.** The old ceiling sat *inside* the observed range of the step it bounded (2,464 s green, 2,644 s cancelled), so a green job today already exceeded it. `floor 2,719 s + 10 × the measured 180 s/6-week drift → 75.3 min → 90`, which is 1.99× the floor and still bounds a hang. Explicitly the symptom; `.5` owns the 89 %. |
| — | `CI-GATE-HEALTH.3` | `done` | **`mdbook test book` 101 → 0.** Two fences with no language tag were being compiled as Rust doctests — prose, middle dots and `anvil://` URIs handed to rustdoc. The whole diff is ``` → ```text, twice. The **class** is closed too: the untagged-fence census over all 30 chapters now reads 0. |
| — | `CI-GATE-HEALTH.2` | `done` | **It parses — for the first time since it landed `2026-06-21`.** A plain YAML scalar may not contain `": "`, so an ordinary one-line `run: echo "… clean: no …"` aborted the whole document at line 99. Repaired to a block scalar, the form every other step here already uses. Negative-controlled by the defect itself: reverting makes the parser fail. |
| — | `CI-GATE-HEALTH.1` | `done` | **Three defects, each root-caused to a file and line, two reproduced locally.** The finding above the three: the layer `DOCTRINE_ENFORCEMENT.md` §7 calls un-bypassable has not been green since `2026-06-24`, and **nothing in the repository observes that** — §9's stated honest limit, live. |

## Decisions

- **`2026-08-11` — a red CI is a defect of the enforcement architecture, not of a workflow file.**
  `DOCTRINE_ENFORCEMENT.md` layers E1→E4 and calls E4 the layer that "cannot be defeated from a
  clone". Its §9 already concedes the limit — *"only as strong as CI actually running"* — and this
  tree is that limit turning up in practice: three unrelated defects accumulated undetected because
  the only thing that reads CI's verdict is a human who happens to look. Registered as a tree so
  the state is durable rather than session-local.

- **`2026-08-11` — the repairs are ordered so that each one's failure is the NEXT thing CI reports.**
  `.2` before `.3` before `.4` is not arbitrary. The timeout (`.4`) masked the mdBook failure (`.3`)
  once already, and raising the timeout first would have spent a 45-minute run rediscovering a
  defect already reproduced locally in one second. Fix what is known, then lift the lid.

- **`2026-08-11` — every repair is verified locally BEFORE the push, and the post-push oracle is
  named in advance.** *"Push and see"* is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies,
  and it is especially wrong here because CI's feedback loop is 45 minutes long. `.2` has a YAML
  parser, `.3` has `mdbook test book`, `.4` has the measurement it is derived from.

## Open Questions

- **Why does `tests/pipeline.rs` report 15 tests when it holds 134 `#[test]` occurrences?** Recorded
  at `.1`, owned by `.5`. It does not affect the 2,193 s measurement, which is taken from the
  timestamps either side of the binary, but it decides what that time is spent on.
- **Should CI run on a schedule as well as on push?** A gate that only runs on push, at a
  200-commit push cadence (`0041` §(d)), can be red for weeks by construction — which is exactly
  what happened. Not proposed here; it is an owner-facing question about cost, and this tree does
  not mint workflow policy on its own.

## Blockers

- None. `.5` is the only leaf touching `src/`- or `tests/`-class code, and it owns that change itself.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-12` | `.7` | `bash scripts/check_doctrines.sh green on ALL 11 — WORKFLOW-PARSE registered, ENUMERATION-PARITY at EXACT parity over 11 entries, and all four fenced live-registry sites naming it. bash scripts/check_workflow_parse.sh: 5 tracked workflow / composite-action files parse and carry a mapping document. bash scripts/control_workflow_parse.sh: 13 rows, 13 PASS, exit 0 — 6 firing (the real 2026-06-21 colon-space line FIRST, a tab indent, an unclosed quote, a bad indent, an EMPTY file parsing to zero documents, a sequence-rooted document), 5 silent on near-misses (the block-scalar repair, the same message quoted, a colon with NO following space, the on: key YAML 1.1 reads as boolean true, a multi-document file), 1 proving a MISSING PARSER fails loudly and by name under a PATH built without ruby, and 1 proving an empty file LIST fails rather than reading as clean. The control discriminates exit codes: 1 breach, 0 silent, anything else THE CHECK IS BROKEN. §9 VACUITY TEST on all four new sites via scripts/negative_control.sh, which refuses a zero-count substitution so the mutation is proved landed: deleting the id makes every site FIRE. Its first run reported SILENT on all four and that was the PROBE, not the sites — the mutation renamed WORKFLOW-PARSE to WORKFLOW-PARSED-OUT and covers_fenced_set greps a SUBSTRING; recorded as an honest limit at the predicate with the measurement that bounds it (11 ids, 0 substring pairs). mdbook build book clean.` | `.7 done — the class that killed CI for seven weeks is gated; 11 doctrines` (gate + docs; no `src/` ⇒ DUT byte-identical) |
| `2026-08-11` | `.4` | `ci.yml timeout-minutes 45 -> 90, derived as arithmetic over two measurements. The old ceiling sat INSIDE the observed range of the step it bounded — cargo test 2,464 s green (2026-06-24) vs 2,644 s CANCELLED (2026-08-08) against 45 min = 2,700 s — so a green job today already exceeded it. floor = 2,644 (a lower bound; the step never finished) + ~75 s other steps = 2,719 s = 45.3 min; drift = 2,644 - 2,464 = 180 s per 6 weeks; ceiling = floor + 10 x drift = 4,519 s = 75.3 min, rounded up to 90 min = 1.99x floor, i.e. about a year of growth at the observed rate. The bound-a-hang job is preserved: 90 min is well inside GitHub is own 6-hour hosted cap. Stated at the site as the SYMPTOM — tests/pipeline.rs is 89.0 % of the step, owned by .5 — with lowering declared free and expected afterwards. ORACLE: ruby -ryaml over all four workflows plus action.yml all parse, and ci.yml reads back timeout-minutes = 90 over 10 steps. bash scripts/check_doctrines.sh green on all 10.` | `.4 done — the CI ceiling now fits the work it bounds` (workflow config; no `src/`, DUT byte-identical) |
| `2026-08-11` | `.3` | `mdbook test book: 101 -> 0 on this tree, having failed beforehand with exactly the two FAILED doctests CI reported (agent-mcp.md lines 174 and 245). mdbook build book: 0. The reproduction IS the control, so no mutation is claimed. Diff proved minimal: git diff book/src/agent-mcp.md is 2 insertions / 2 deletions, every one of them ``` -> ```text, so no rendered word changed. CLASS CLOSED, not just the instance: the untagged-fence census over all 30 book/src chapters now reports 0, where it reported exactly 2. Version gap stated: local mdbook v0.5.2 vs ci.yml's pinned v0.4.40, so this is strong evidence rather than proof of the pinned build — strong because only untagged and rust-tagged fences have ever reached rustdoc, and because v0.4.40 is what produced the failure being repaired. bash scripts/check_doctrines.sh green on all 10.` | `.3 done — mdbook test book is green; the untagged-fence class is empty` (book/live-doc; no `src/`, DUT byte-identical) |
| `2026-08-11` | `.2` | `ruby -ryaml over all four workflows plus action.yml: all five parse, and action-selftest.yml yields name="Action self-test" where GitHub had been falling back to the file PATH — the signature of a workflow it has never been able to read. Root cause: line 99's run: echo "Self-test skipped clean: no downstream tools on the runner." is a PLAIN YAML scalar and a plain scalar may not contain ": "; the parser reads clean: no as a nested key and aborts at column 43. Repaired to a block scalar, the form every other multi-line step in the file already uses, with the mechanism recorded at the site. NEGATIVE-CONTROLLED BY THE DEFECT ITSELF via scripts/negative_control.sh (which refuses a zero-count substitution, so the mutation is proved landed): reverting the block scalar to the plain form makes the parser FAIL; restore verified byte-identical. Post-push oracle named in advance and deliberately not "the run went green": the workflows API must list this workflow by name: rather than by path — its on.push.paths filter means no-run and green-run are both passes, and a path-titled run is the only failure. Honest limit: this proves the document is parseable, not that the job passes. bash scripts/check_doctrines.sh green on all 10.` | `.2 done — the workflow parses; GitHub can schedule it at all` (workflow config; no `src/`, DUT byte-identical) |
| `2026-08-11` | `.1` | `Root-caused from CI's own artifacts via gh api, not from guesswork. (1) TIMEOUT: annotation on 614ad7e reads "The job has exceeded the maximum execution time of 45m0s"; per-step API timings give cargo test 2,644 s CANCELLED vs 2,464 s green on 2026-06-24, against ci.yml timeout-minutes: 45. (2) mdbook test book: reproduced LOCALLY at exit 101 with the same two FAILED doctests CI reported — book/src/agent-mcp.md lines 174 and 245 are untagged fences handed to rustdoc as Rust; a census over all 30 chapters finds exactly 2 untagged fences repo-wide. (3) action-selftest.yml has NEVER parsed: the workflows API lists it by PATH while its three siblings list by name:, which is GitHub's fallback for an unreadable file; ruby -ryaml locates it exactly — "mapping values are not allowed in this context at line 99 column 43", the unquoted plain scalar run: echo "Self-test skipped clean: no downstream tools…" whose ": " is illegal in a plain scalar. No tabs, no CR. SLOW PATH ATTRIBUTED BY MEASUREMENT: consecutive Running-line timestamps give tests/pipeline.rs 2,193.3 s = 89.0 % of the step, vs book_examples 159.2 s and lib unittests 70.1 s. Open question recorded, not smoothed: that binary reports 15 passed / 1 ignored while the file holds 134 #[test] and 0 #[ignore]. bash scripts/check_doctrines.sh green on all 10.` | `.1 done — three defects registered; the E4 backstop has been red ~7 weeks` (docs-only; no `src/`, DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.7` | `this commit` — `CI-GATE-HEALTH.7 — nothing here read a workflow with a parser` | Adds `scripts/check_workflow_parse.sh` + `scripts/control_workflow_parse.sh`, one registry line, §10's row, four fenced sites, a KM card. `scripts/` is not code under the `docs/TASK_TREE.md` boundary. No `src/` ⇒ DUT byte-identical. |
| `.4` | `f6d2e3c` — `CI-GATE-HEALTH.4 — a ceiling inside the range it bounds` | Workflow config only. No `src/` ⇒ DUT byte-identical. |
| `.3` | `74f0979` — `CI-GATE-HEALTH.3 — an untagged fence is a Rust doctest` | Book edit — a live doc of equal standing (`COMMIT.md` §9), exempt from the code boundary. No `src/` ⇒ DUT byte-identical. |
| `.2` | `0bfe6bb` — `CI-GATE-HEALTH.2 — a plain YAML scalar cannot hold a colon-space` | Workflow-config only — not code under the `docs/TASK_TREE.md` boundary, so `TASK-TREE-OWNERSHIP` exempts it; the leaf exists because `0041` makes a defect owned before it is handled. No `src/` ⇒ DUT byte-identical. |
| `.1` | `5fa5239` — `CI-GATE-HEALTH.1 — the un-bypassable layer has been red for seven weeks` | Registers the tree. Docs-only; no `src/` ⇒ DUT byte-identical. Adds one row to `docs/TASK_TREE.md`, deliberately short — see the Changelog on why that row is itself a conflict. |

## Changelog

- `2026-08-12` (`.7`): the class is gated, and the blind spot is worth naming precisely because it
  is **structural rather than careless**. Ten registered doctrines and not one of them opened
  `.github/workflows/`. That is not an oversight anybody can be blamed for: the gate that reads a
  workflow *is* CI, and CI was the thing that could not start. **A layer cannot be its own
  backstop.** `WORKFLOW-PARSE` is the cheap outside observer that was missing — it mints no policy,
  it only asserts that a file the enforcement architecture depends on can be read at all, which is
  what makes it registrable without an owner directive.
  **The §9 vacuity test caught a defect in itself, and that is the reusable part.** The probe was
  first run as `WORKFLOW-PARSE` → `WORKFLOW-PARSED-OUT`, and all four fenced sites reported
  **silent**. The instinct is to conclude the sites are vacuous. They are not: `covers_fenced_set`
  greps a **substring**, and the id is a substring of its own replacement. Re-run with a
  non-containing token, all four fire. **A vacuity probe must DELETE its subject, never RENAME it —
  a rename tests the mutation you wrote, a deletion tests the predicate.** The looseness it exposed
  is recorded at the predicate with the measurement that bounds it (11 ids, 0 substring pairs) and
  deliberately not tightened, because a word-boundary model would encode an assumption about
  surrounding punctuation whose failure mode is crying wolf on a correct document.

- `2026-08-11` (`.4`): the third repair, and the general lesson is one this repository already
  applies to documents and had not applied to time. A limit whose value sits **inside the observed
  range of the thing it limits** is not a bound, it is a coin flip — `45 min` sat between a 2,464 s
  green run and a 2,644 s cancelled one. The containment doctrine's own discipline transfers
  directly: derive the number from measurements, state the derivation beside it, and note that
  **lowering is free while raising needs a reason**. That is why `.5`'s repair is expected to bring
  this back down rather than leave 90 standing as legacy headroom.

- `2026-08-11` (`.3`): the second repair, and it is the one that shows why `.4` was deliberately
  ordered last. This failure had been **masked**: on `2026-06-24` it was the run's actual conclusion,
  and on `2026-08-08` the timeout meant the step never executed, so the visible verdict changed from
  *failure* to *cancelled* while the defect sat untouched. Raising the timeout first would have spent
  a 45-minute round trip rediscovering something a one-second local command reproduces.

- `2026-08-12` (re-audit): the owner asked whether the five findings this tree surfaced were actually
  **handled** rather than merely stated. Four of the five were not, and each is now owned:
  **(F2) a recorded fact was wrong and is withdrawn in place** — the *"15 passed vs 134 `#[test]`"*
  question was a log-pairing artefact of block-buffered `cargo` output, not a property of the binary;
  the 2,193 s attribution survives because it rests on marker ORDER, the pass count does not because
  it rested on flush TIME. **(F3) → `.7`**, because *"whether that earns a check is your call"* was
  the wrong disposal for a rule this project's own thesis says must be mechanized. **(F1) → `.8`**,
  because the E4 finding is layer-C material sitting in a layer-B file that closes with the tree.
  **(F5) → `.6`**, because *"it will be checked on the next push"* is an obligation nobody owned.
  **(F4) needed nothing and that was verified rather than assumed:** `--debt` already reports this
  row's cost mechanically — `docs/TASK_TREE.md` drift **+2,046 B**, headroom **−5,180 B** — so the
  breach is visible to an instrument and not only to prose. The general lesson is the one this tree
  keeps re-learning: **surfacing a finding is not handling it.** A finding is handled when a leaf
  owns it or a layer holds it; anything else is a sentence in a transcript.

- `2026-08-11` (`.2`): the first repair, and the reason it went undetected for seven weeks is worth
  more than the fix. The defect is a **spec-level** YAML error inside text that is idiomatic shell,
  correct English, and visually unremarkable — `run: echo "… clean: no downstream tools …"`. Nothing
  in this repository reads a workflow file with a **parser**; `check_doctrines.sh` has ten checks and
  none of them opens `.github/workflows/`. The gate that would have caught it is CI itself, and CI is
  the thing that could not start. That is a genuine blind spot rather than an oversight, and whether
  it earns a check is left to the owner rather than minted here.

- `2026-08-11` (`.1`): tree registered from a defect the owner asked about, and it turned out to be
  three. Ordered so no repair is verified by a 45-minute round trip.
  **Registering this row is itself in tension with a live declaration, and that is recorded rather
  than glossed.** `docs/TASK_TREE.md` is over its inclusive ceiling and carries a transition-debt
  record (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.5a`) whose terms say *"only records required to
  complete the containment transition may extend a rollover-debt surface; ordinary unrelated growth
  remains prohibited"* — and a CI tree is not that transition. The alternative was to hold a red
  enforcement backstop closed behind a 192,917-byte migration, which trades a stated, bounded
  overrun for an unbounded one. So the row is written **as short as a row can be**, the conflict is
  named here, and `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b` — the very next leaf on the
  frontier — removes 192,917 B from that surface, after which this row costs nothing it did not
  already owe. `0041` §(f)'s *"a defect is only handled if a task-tree owns it"* is what makes the
  row mandatory rather than optional; two doctrines genuinely collide here and the smaller,
  reversible breach was taken deliberately.
