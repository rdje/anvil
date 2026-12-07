# UNGATED-PRACTICE-AUDIT: a practice survives where a gate observes it — which practices here are unobserved?

## Metadata

- Tree ID: `UNGATED-PRACTICE-AUDIT`
- Status: `done`
- Roadmap lane: Workflow / gate quality
- Created: `2026-08-01`
- Last updated: `2026-12-07`
- Owner: repo-local workflow

## Goal

`NEGATIVE-CONTROL-HARNESS.1` measured one practice and found a general rule underneath it.

The practice was *"prove the mutation landed"*. The measurement: the **identical** primitive —
compare a file against a known baseline — is run **27 times across 6 trees** proving a control's
**revert** landed, and **twice** proving its **mutation** did. Same authors, same rule, same files.

The cause is not attention. A failed **revert** leaves a **dirty** tree, and three mechanisms punish
that (the pre-commit driver, `COMMIT.md` §10's `git status` review, the pivot rule). A failed
**mutation** leaves a **clean** tree, which all three read as success.

> **A practice survives where a gate observes it, and erodes where none does.**

That rule makes a **testable prediction**, and this tree exists to test it rather than to admire it:
*other* practices this project believes it follows are unobserved by any gate, and should therefore
be measurably eroding right now. The rule is either useful or it is a nice sentence; only a
measurement separates the two.

## The honest obstacle, stated up front

**This is a hypothesis, not a known defect.** No specific erosion has been measured. `.1` may find
that every unobserved practice here is in fact healthy — in which case the rule is *weaker* than
`NEGATIVE-CONTROL-HARNESS.1` implies, and saying so plainly is the deliverable. A tree that can only
confirm its own premise is not a measurement.

The second obstacle is **selection**: "practices this project believes it follows" is not a set
anyone has enumerated, and inventing one to fit the conclusion is the failure
`USER-GUIDE-CLI-TABLE-SHADOW.7` recorded as *do not manufacture a finding to justify a leaf*. `.1`
must derive the candidate set from something authoritative — `COMMIT.md`'s checklist, `TOOLBOX.md`
Part 2's boxes, the `DOCTRINE_ENFORCEMENT.md` §10 registry's complement — and state the derivation.

## Why a new tree rather than a leaf of an existing one

`feedback_full_factorization` applied, not waved through:

- `NEGATIVE-CONTROL-HARNESS` is **closed** and its subject was one practice, mechanised at `.3`.
  Re-opening it to hold a different, wider question would make its own record harder to read.
- `DOCTRINE-ENFORCEMENT-ADOPTION` owns *turning a doctrine into a check*. This tree asks the prior
  question — *which practices are not doctrines at all, and does that matter* — and its likely
  output is a **classification**, not a new check.
- `SHADOW-ENUMERATION-SWEEP` is the nearest shape (a defect **class** swept across the repo) and is
  closed; its subject was hand-maintained lists, not practices.

## Non-Goals

- **Not a mandate to gate everything.** `DOCTRINE_ENFORCEMENT.md` §9 is explicit that a gate which
  cries wolf gets deleted, and `0033` test (2) makes over-gating a defect in its own right. Several
  practices here are *correctly* ungated.
- **Not a re-statement of the rule.** It is already recorded in `DEVELOPMENT_NOTES.md` and decision
  `0047`. This tree measures whether it predicts anything.
- **No code change** in the generator sense.

## Acceptance Criteria

- `.1` **derives** its candidate set from an authoritative source rather than listing practices from
  memory, states the derivation and the denominator, and classifies each candidate as
  **gate-observed**, **unobserved-and-healthy**, or **unobserved-and-eroding** — with the evidence
  for each verdict, not an impression.
- *"The rule does not predict erosion here"* is a legitimate and fully acceptable result, and is
  stated plainly if that is what the measurement says.
- `.2` decides what, if anything, follows — for each eroding practice, whether the repair is a gate,
  a redesign that removes the need, or a recorded acceptance. Per `0047`'s precedent, *removing the
  need* outranks *watching harder*.
- `scripts/check_doctrines.sh` stays green; docs-only ⇒ DUT byte-identical.

## Task Tree

- ID: `UNGATED-PRACTICE-AUDIT`
  Status: `done`
  Goal: `Test whether "a practice survives where a gate observes it" predicts anything about THIS repo, and act only on what it predicts.`
  Children: `.0` (register the tree), `.1` (derive the candidate set and classify it), `.2` (decide what follows, per candidate), `.3` (treat the piped-exit-status candidate, found in the field), `.4` (treat the &&-cleanup half `.3` left as discipline-only — which the measurement showed is the SAME hazard, wrongly described), `.5` (a KM card's `evidence:` field can name a file that does not hold the evidence — found in the field at `.4`; amended at `.2` to also carry the `reverify:`-coverage leg), `.6` (`.2`'s treatment of the one eroding candidate — repair `COMMIT.md` item 2 to describe the host it names), `.7` (`.2`'s treatment of the `0031` scratch-path gap — make the on-volume path the one an agent reaches for first), `.8` (the twelve citations `.5`'s census found were retired underneath them), `.9` (**`.7`'s reversal trigger fired** — a second off-volume-scratch occurrence, so the treatment escalates from prose to the `.3`/`.4` harness-hook precedent), `.10` (rollover reserve), `.11` (runtime scratch), `.12` (worktree registration), `.13` (verification command coverage), `.14` (pipeline parsing)

- ID: `UNGATED-PRACTICE-AUDIT.0`
  Status: `done`
  Goal: `Register this tree: generalise NEGATIVE-CONTROL-HARNESS.1's finding -- test whether a practice survives only where a gate observes it, and act on what that predicts.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, and docs/TASK_TREE.md carries its row. Declared 2026-08-27 at WORK-UNIT-ID-DOMAIN-GAP.1b under decision 0106 (a), which reserves segment 0 for the registration event; the node records an act that already happened and changes no other node.`
  Verification: `Registered 2026-08-01. The tree is active and its candidate set is derived at .1. A second commit on this id backfilled the landed hash into the tree.`
  Commit: `UNGATED-PRACTICE-AUDIT.0 — register the generalisation from NEGATIVE-CONTROL-HARNESS.1`

- ID: `UNGATED-PRACTICE-AUDIT.1`
  Status: `done`
  Goal: `Derive the candidate set of practices from an authoritative source, state the denominator, and classify each as gate-observed, unobserved-and-healthy, or unobserved-and-eroding — on evidence.`
  Acceptance: `The derivation is stated and re-runnable, not a remembered list. Each verdict cites what was measured. "No erosion found" is a legitimate result and must be reported as such rather than reframed. Where a practice is unobserved AND healthy, say why it survives without a gate — that is the more interesting half.`
  Verification: `20 atomic obligations derived from COMMIT.md's checklist by a recorded command; classified 8 gate-observed / 1 gate-observed-but-blind / 5 unobserved-and-healthy / 1 unobserved-and-eroding / 5 not-measurable. The rule as stated FAILED its own test on the one eroding case and was refined; see Findings.`
  Commit: `0e4654fe`

- ID: `UNGATED-PRACTICE-AUDIT.2`
  Status: `done`
  Goal: `Decide what follows for each eroding practice — a gate, a redesign that removes the need, or a recorded acceptance — before building anything.`
  Acceptance: `Per candidate, with its failure mode stated. Removing the need outranks adding a gate (decision 0047's R1-over-R2 precedent). Over-gating is a defect, not thoroughness.`
  Verification: `DONE — FOUR VERDICTS, RECORDED AT 0054, AND THE FIRST ACT WAS TO RE-DERIVE .1's DENOMINATOR RATHER THAN DECIDE ABOUT A STALE MEASUREMENT. THAT RE-DERIVATION CHANGED A VERDICT. Between .1 (2026-08-02, 1dedbd8) and this leaf, THREE decisions rewrote the document .1 derived from: 0051 made MEMORY.md conditional and deleted its hash fields, 0053 DELETED CHANGES.md outright, .4 collapsed steps 7-9 into commit_slice.sh. .4 had re-run .1's two recorded commands and reported the SHAPE unchanged (12 items, 4 sub-boxes) — true, and NOT the fact that matters: FIVE of .1's twenty obligations no longer exist as stated (#6, #8, #10 deleted with CHANGES.md and the hash fields; #9 narrowed to conditional; #20 converted into a TOOL BY-PRODUCT by commit_slice.sh) and a sixth changed host. A count that holds while its members are replaced is ENUMERATION-PARITY's vacuity failure in the TIME dimension. (a) CANDIDATE 1, the one eroding obligation: REPAIR THE SPECIFICATION (R1), DO NOT GATE IT — because 0053 did not repair it, it RE-HOSTED it onto a document whose own template does not carry its labels. MEASURED: COMMIT.md item 2 names What/Why/Validation/Impact; across 86 task files those labels appear 0 / 0 / 1 / 0, and docs/tasks/TEMPLATE.md + docs/TASK_TREE.md Node Rules define Goal/Acceptance/Verification/Commit instead. The old spec described its host 32 % of the time; the new one ~0 %, on day one, by construction. Gating the four labels would mandate retro-fitting 86 layer-B files, which the workflow forbids (task files are append-only, not retro-edited) — a gate whose compliant state requires a forbidden edit is a standing failure, not a gate. Registered as .6. (b) CANDIDATE 2, obligation 9's blind gate: RECORDED ACCEPTANCE, NO FRESHNESS CHECK — and the check was BUILT BEFORE BEING DECLINED, because declining without trying is an opinion. Predicate: next_action names a leaf; if that leaf is already `done` at that commit, the pointer points at finished work. BUILT THREE TIMES, TWO WRONG: v1 (leaf id from the next_action line) reported 0 stale / 184 resolved but UNDER-RESOLVED, since next_action is routinely written RELATIVE (`.2`, `.8b`) with the tree one line up; v2 (adding the relative join) reported 3 stale + 26 dangling / 210 resolved and BOTH CLASSES WERE FALSE — the 3 `stale` are PROSE MENTIONS (`pick the next tree — NEGATIVE-CONTROL-HARNESS closed at .3`), where a first-leaf-shaped-token scan takes an id being DISCUSSED not named; the 26 `dangling` leaves DO exist, as Current Frontier rows, and v2 looked in only one of the two places a leaf is legitimately written. v3 (first BACKTICKED token after the field label; status from the `- ID:` record OR the frontier table) is the honest number: 0 STALE of 211 resolved (84.4 % of 250). CONTROL-PROVED, not trusted, with a CONSTRUCTED FIXTURE (0047 rung R1 — built from nothing, so no match step can silently no-op): a synthetic next_action naming a `done` leaf FIRES, one naming a `pending` leaf is SILENT, one naming a nonexistent leaf is UNRESOLVED (the anti-vacuity leg, without which `resolved and fresh` would also pass for a predicate that never looks the leaf up). 3/3 as declared. DECLINED on two grounds: the practice is healthy (0 in 211, and .1's REFINED rule explains why without a gate — the next action falls out of the leaf just finished, a by-product of forced work), and a gate shipped at v2 would have FAILED 29 of 250 COMPLIANT commits (11.6 %). THE TRANSFERABLE LIMIT: a doctrine check re-derives its verdict from the repository; where the subject is PROSE the derivation is lexical, and a lexical predicate cannot distinguish a document's SUBJECT from a MENTION of its subject. 0051 escaped this on a FIELD by matching the field shape; there is no field shape to escape into on a SENTENCE. (c) CANDIDATE 3, the 0031-vs-check_no_boot_volume_refs.sh gap: R1 DEFAULT PATH, DO NOT WIDEN THE CHECK. Widening is declined STRUCTURALLY, not economically — untracked scratch can be created and deleted between commits so the tree a pre-commit check inspects never contains it (the same disqualification .3 established for the piped-exit-status fault and 0047 candidate C for negative controls), and 0031 itself EXEMPTS the harness's own runtime files under a boot-volume path, so a repo-side check cannot separate agent-chosen project scratch from harness files in the same directory. MEASURED the reason the violation happened: .cache/scratch/ ALREADY exists, is ALREADY gitignored, is ALREADY on /dev/disk5s1 — and is named in exactly 2 tracked files, both decision records, inside honest-limit prose, and in 0 of 10 agent-facing surfaces (6 bootstrap pointers + SESSION_BOOTSTRAP/TOOLBOX/MEMORY/README). An agent reaching for scratch has no on-volume default in its read path and takes what the harness offers, which is a boot-volume path. Registered as .7, with the E1 ceiling stated (0047 measured that a helper cannot compel its own use) and the reversal trigger named: a SECOND occurrence moves it to the .3/.4 harness-hook precedent. (d) CANDIDATE 4, .4's finding that a recorded mechanism can be recorded WRONG: NOT GATEABLE; the treatment is the leaf's acceptance. THE MEASUREMENT THAT CHANGED THE DIAGNOSIS: the KM already has the field for `does the written form reproduce?` — reverify: — and the card CARRIED ONE THROUGHOUT. Pre-.3 it read `false | tail -1; echo $?`, which re-executes the PIPE claim; the card's OTHER claim, that `&&` remains a live way to destroy an unlanded message, had NO re-executable leg at all, and it is the one that was false. So a reverify: is a proof about ONE claim: a card asserting N claims with one leg has N-1 unverified claims, and KNOWLEDGE-MAP asserts the field is PRESENT, never that it COVERS. A `does the reverify cover every claim?` check would have to know what a card's claims ARE — semantic, gating the author's own self-description (0047 candidate C), the §9 vacuity trap by construction. The treatment that DID work costs nothing and is already demonstrated: .4's acceptance required reproducing the mechanism BEFORE trusting the wording. Class ROUTED, not logged (0041 §(f)): 22 of 80 fact cards carry evidence: with NO reverify: (27.5 %) — routed into .5's denominator rather than opening a duplicate leaf, same subject. THIS LEAF'S OWN reverify LEG CAUGHT ITS OWN ERROR BEFORE IT LANDED: scripts/reverify_0054.sh re-derives all three counted claims and reported 22, not the 23 the draft asserted from the subtraction 81-58; docs/knowledge/README.md is a file in the directory carrying no answers:, hence not a fact card. A count reached by arithmetic over two other counts is not a measurement of the set — §(e)'s own finding, arriving in §(e)'s own paragraph. Every leg of that script is COUNT-FLOORED so a silent zero-match fails loudly instead of confirming the claim. bash scripts/check_doctrines.sh green on all 10. Docs + one instrument; no src/ ⇒ DUT byte-identical.`
  Commit: `this commit`

- ID: `UNGATED-PRACTICE-AUDIT.3`
  Status: `done`
  Goal: `The piped-exit-status practice is E1-only and has now failed THREE times. Remove the need, then block the residue — do not restate the rule a fourth time.`
  Acceptance: `A candidate found in the field rather than by .1's census, so it does not preempt .2's candidate set; it APPLIES .2's recorded rule (R1 over R2) to one candidate that arrived with its own evidence. Treatment must be mechanical, not a better-worded card: the card was already correct, discoverable, and freshly read at the moment of the third failure. Both halves of the fault must be answered — the destroyed exit status AND the truncated transcript — and the mechanism must not cry wolf, since a gate that does gets deleted and takes its real coverage with it.`
  Verification: `DONE — TWO MECHANISMS, R1 FIRST. THE MEASUREMENT THAT FORCED IT: [[gated-workflow-shell-gotchas]] has documented "cmd | tail destroys cmd's exit status" since 2026-07-30, where it records the fault biting TWICE IN ONE DAY. It bit a THIRD time at LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b — identical shape (cargo test 2>&1 | tail -25), months later, MINUTES AFTER THAT CARD WAS READ while checking whether the lesson had a durable home. Three occurrences against a correct, discoverable, well-written card is not a discovery problem; it is proof that E1 cannot carry this, because it fails exactly when the author is busy, which is when heavy runs happen. R1 (scripts/ram_guard.sh, the wrapper decision 0003 already MANDATES for these runs): (a) every run now ends with `ram_guard: EXIT <n>` printed to STDOUT — tail keeps the END of a stream, so the verdict now survives the very pipe that destroys the exit code; (b) new --log FILE / --tail N captures the full transcript and prints a bounded summary, removing the reason to pipe at all. PROVED, not asserted: `ram_guard --threshold 99 -- bash -c "exit 7" 2>&1 | tail -3` prints `ram_guard: EXIT 7` while the shell reports tail's 0; unpiped status still 7 and 0 respectively (no regression); --log path prints last-3-of-6 rows + full-log path + EXIT 3; abort path still 99. R2 (the residue where ram_guard is not in play): scripts/hooks/block_status_destroying_pipe.sh, wired as a PreToolUse(Bash) hook in .claude/settings.json — it BLOCKS (exit 2) a verification command piped anywhere. WHY A HARNESS HOOK, WHICH THIS PROJECT NORMALLY CALLS A MERE NUDGE: the mistake happens in a shell invocation that leaves NO repository trace, so a pre-commit or CI check has nothing to read and is structurally disqualified — the same reasoning 0047 used to disqualify a doctrine check for "prove the sabotage landed". This is not a weaker substitute for a gate; it is the only layer that can observe the event. NARROW BY CONSTRUCTION: fires only on this project's verification heads (cargo test/check/clippy/build/fmt/insta/run, mdbook build, scripts/check_*.sh, verify_*.sh, negative_control.sh, ram_guard.sh, knowledge-map/scripts/check_*.sh). PROBED 20 CASES, 20 CORRECT: 9 block (incl. the exact .8b command) and 11 allow — git log|tail, ls|head, grep|wc, unpiped cargo test, the redirect-then-echo form, git diff --stat|tail all silent. FAIL-OPEN on empty/garbage stdin or missing jq, because a hook that breaks the session is worse than the bug. ONE FINDING FROM THE PROBE ITSELF, and it changed the design: the ram_guard exemption was initially UNCONDITIONAL, which allowed my exact original command — correct on the status half, wrong on the other, since that same tail truncated 90,956 B to 1,216 B and hid 14 of 17 `test result:` lines including the snapshot guard. A correct verdict with no transcript is still not evidence, so the exemption was narrowed to --log only. bash scripts/check_doctrines.sh green on all 10.`
  Commit: `this commit`

## Findings (`.1`, measured `2026-08-02` at `1dedbd8`)

### The derivation, and why this source

**Chosen:** `COMMIT.md` § *Non-negotiable pre-commit checklist*. Re-runnable, not remembered:

```bash
# the 12 numbered items
awk '/^## Non-negotiable pre-commit checklist$/{f=1;next} /^## /{f=0} f && /^[0-9]+\. \*\*/' COMMIT.md
# item 1's four explicit sub-boxes
awk '/^## Non-negotiable pre-commit checklist$/{f=1;next} /^## /{f=0} f && /^   - \[ \]/' COMMIT.md
```

**Denominator: 12 numbered items ⇒ 20 atomic obligations.** Items 1, 2, 3 and 11 each bundle more
than one obligation (item 1 carries four `[ ]` sub-boxes *plus* the snapshot-acceptance protocol;
item 2 carries *new entry at top* **and** *previous entry's hash backfilled*; item 3 carries *state
refreshed* **and** *previous hash recorded*; item 11 carries *trailer present* **and** *file stays
untracked*). The decomposition is stated so the denominator can be disputed rather than assumed.

**Why this source.** It is the only candidate that is normative for *every* commit — *"If any item
cannot be affirmatively answered, the commit does not proceed"* — which is exactly *"practices this
project believes it follows"*. It is also **self-ticked**, the property that makes the hypothesis
testable at all (`DOCTRINE_ENFORCEMENT.md` §6.1: a tick is a claim, not proof).

**What the other two would have given, reported rather than waved off:**

- `TOOLBOX.md` Part 2 — `awk '/^## Part 2/{f=1;next} /^---$/{if(f)f=0} f && /^- \[ \] \*\*/' TOOLBOX.md`
  yields **8 boxes**. It declares itself a *"Mirror of the `COMMIT.md` non-negotiable checklist"*, so
  using both measures one set twice (`feedback_full_factorization`). Worse for this question: every
  one of its boxes **already cites a named re-runnable oracle**, so its membership rule pre-selects
  the gate-observed subset — it would have answered the question with its own selection criterion.
- The **complement of the `DOCTRINE_ENFORCEMENT.md` §10 registry** — **not derivable, and that is a
  result rather than a shrug.** A complement needs a universe, and *"all practices this project
  follows"* is precisely the set nobody has enumerated; that is the tree's own stated obstacle.
  Inventing the universe to subtract from is the `USER-GUIDE-CLI-TABLE-SHADOW.7` failure
  *do not manufacture a finding to justify a leaf*.

### The classification (20 of 20 accounted for)

**Gate-observed — 8.** A registered mechanical check fails if the obligation is not met.

| # | Obligation | What observes it | Measured |
| --- | --- | --- | --- |
| 1–4 | `cargo check --all-targets` · `cargo test` · `cargo clippy --all-targets -- -D warnings` · `cargo fmt --all --check` | CI E4 (`.github/workflows/ci.yml` runs fmt, clippy, test) | green at `1dedbd8`: `fmt`/`check`/`clippy` exit `0`, `cargo test` **1,087 passed / 0 failed / 19 ignored across 17 targets**, exit `0`. **E4 observation lag: 159 of 811 commits unpushed** — `origin/main` is `ecda0e7`, confirmed against the remote, so the newest 159 commits have been seen by E3 only |
| 5 | snapshot-acceptance protocol (no unexplained `.snap`) | `cargo test` → `tests/snapshots.rs` | green in the same run |
| 6 | `CHANGES.md` new entry at the **top** | `CHANGES-ENTRY-PLACEMENT` (E3+E4) | driver 11/11 |
| 17 | only intended files staged | `.gitignore` — mechanical, not a doctrine | **0** of 811 commits ever staged `target/`, `.cache/`, `.claude/settings.local.json`, `.claude/worktrees/` or `book/book-out/` |
| 19 | `git_message_brief.txt` stays untracked | `.gitignore` | **0** commits in all of history tracked it |

**Gate-observed but blind — 1.** The third class the tree predicted: watched by something that
cannot see the thing.

| # | Obligation | What observes it | Measured |
| --- | --- | --- | --- |
| 9 | `MEMORY.md` current state / next-up / open questions **refreshed** | `MEMORY-ARCH` | the check asserts the **presence of four field names** (`active_work_unit`, `next_action`, `in_flight_uncommitted`, `blockers`) and the line/byte caps. It never asserts the content is *fresh*, and it does not mention `latest_commit` at all. **Presence is not refresh** — a file frozen for fifty commits passes every leg |

**Unobserved and healthy — 5.** Nothing would fail if these were dropped, and they were not dropped.

| # | Obligation | Measured | Why it survives |
| --- | --- | --- | --- |
| 8 | previous `CHANGES.md` entry's landed hash backfilled | **621 of 623 since adoption** (entry `2026-04-17-0074`); the 2 exceptions are `POINTER STUB` entries that by design carry no hash; the other 75 are one contiguous pre-adoption block at the file's oldest end | the hash is printed by the commit that just ran — the author is holding it |
| 10 | `MEMORY.md` recent-commits carries the **previous** commit's hash | over the newest 250 commits: **204 name the parent exactly**, **28 name the grandparent because the parent was a `backfill` commit** (a legitimate convention — the *previous slice*), 7 predate the hash format ⇒ **232/250 = 92.8 % compliant**. **11 genuinely stale, every one of them older than `2026-07-30`; 0 in the newest 108 commits.** Worst observed staleness: 3 consecutive commits frozen 28–30 behind (`c6a9037`/`4bd42d0`/`4564533`, `2026-06-22`) | same artifact as #8; **improving, not eroding** |
| 11 | `DEVELOPMENT_NOTES.md` when the slice adds rationale | scored by `COMMIT.md` item 4's **own** audit rule (a run of `src/`-touching commits with no `DEVELOPMENT_NOTES.md` update in that commit *or since*): **current run 0** (last touched at `4ad09a4`, `2026-08-01`), historical worst **15** | item 4 states its own detector, and it is cheap to run |
| 18 | commit message carries the co-author trailer | **756 of 811**; all 55 misses sit at history positions 29–192 (all `≤ 2026-04-30`); **619 consecutive compliant commits since** | emitted by the **authoring harness**, not by a repo gate — forced upstream of the author |
| 20 | post-commit `truncate -s 0 git_message_brief.txt` | **0 bytes now**. Historically unobservable: the file is gitignored, so no past state of it survives anywhere | see *Honest limits* — this verdict is a present-state check, not a history |

**Unobserved and eroding — 1.**

| # | Obligation | Measured |
| --- | --- | --- |
| 7 | the `CHANGES.md` entry carries **What / Why / Validation / Impact / Files touched** | **nothing reads any of the five** — verified, not assumed: `grep -lnE 'Validation\|Files touched\|\*\*Impact\|\*\*Why' scripts/*.sh knowledge-map/scripts/*.sh` matches only a **comment** in `check_enumeration_parity.sh`, and `check_diagnosis_evidence.sh` asserts `CHANGES.md` and `MEMORY.md` are **staged**, never what they contain. Label conformance over 698 entries fell from **100 % (entries 401–500) to 32 % (newest 50)**. Newest 50, per section: `Files touched.` **50/50**, `What.` **47/50**, `Validation.` **47/50**, `Why.` **32/50**, `Impact.` **25/50** |

**Not measurable from the tree — 5.** Stated rather than proxied.

| # | Obligation | Why not measurable | What *is* observed |
| --- | --- | --- | --- |
| 12–16 | `CODEBASE_ANALYSIS.md` · `ROADMAP.md` · `USER_GUIDE.md` · `README.md` · `book/src/*.md`, each **conditional** on *"if the slice changed X"* | the repo does not record whether a slice changed X, so any co-update-frequency proxy measures **frequency, not compliance**. Building one and calling it erosion is the failure this tree was told to avoid | named axes *are* gated: `ENUMERATION-PARITY` (three `USER_GUIDE.md` CLI tables, `SUMMARY.md` ↔ chapters, the downstream allow-list), `README-GROWTH` (size), `BOOK-LINK-TARGETS` (link escape), CI `mdbook build` + `mdbook test` |

### The control group (declared out-of-denominator)

The **leaf-id-in-subject** rule is gated by `.githooks/commit-msg`, which landed at `2d01e8e`
(`2026-06-05`). In the **410 commits since: 0** subjects fail its regex. Over the *same* window,
obligation #7 — same authors, same commits, same files, no gate — fell from 100 % to 32 %.

The related task-tree rule **one leaf per commit** is *ungated* and also measured clean: **0
violations in 811 commits.** (First pass reported 8; the detector was crying wolf on `MEMORY.md`,
`COMMIT.md` and friends, which match a leaf-id shape. Corrected by excluding file-extension tokens.)

### The rule did **not** survive its own test as stated — it survives refined

All five of obligation #7's sections are **equally ungated**, yet three held at 94–100 % and two
collapsed. Gate-presence therefore **cannot** be the discriminator. What discriminates is whether the
section's content is a **by-product of something the author is already forced to produce**:

| Section | Newest 50 | The by-product behind it |
| --- | --- | --- |
| `Files touched.` | 100 % | `git diff --stat`, forced by checklist item 10 |
| `What.` | 94 % | the diff itself |
| `Validation.` | 94 % | the four command runs, forced by item 1 |
| `Why.` | 64 % | **none** — recall and composition only |
| `Impact.` | 50 % | **none** — recall and composition only |

> **Refined rule: a practice survives where its output is a by-product of work the author is already
> forced to do. A gate is one way to force that — it is not the only way, and it is not the operative
> variable here.**

The refinement is strictly stronger, because it also explains the five healthy unobserved practices
(#8 and #10 fall out of the commit that just ran; #18 is emitted by the authoring harness; #19 by
`.gitignore`; #11 by item 4's own stated detector) **and** re-explains the `NEGATIVE-CONTROL-HARNESS.1`
observation that started this tree: a failed *revert* leaves a dirty tree as a by-product, a failed
*mutation* leaves nothing. The original rule predicts no difference among five equally-ungated
sections; this one predicts the observed split. This answers Open Question 3 on evidence.

### A correction to the erosion finding, from reading the entries

Six of the newest non-conforming entries were read in full rather than scored. In **all six**, the
*Why* content and *Impact* content are **present** — under bespoke headings (`**The finding.**`,
`**The claim under test.**`, `**The measurement.**`, `**Docs-only; no `src/` change** ⇒ **DUT
byte-identical**`). The substance did not erode; the **form** did. The honest statement is therefore:

> `COMMIT.md` item 2 prescribes a five-section template the repo stopped following roughly 150 entries
> ago. The practice moved on — arguably improved — and the specification did not follow, because
> nothing reads it. The concrete cost is not lost information: it is that **item 2 is now unverifiable
> by anything short of reading the prose**, so it cannot be gated as written, and an auditor scoring
> the project against its own document would record 32 %.

That is erosion of the **specification**, not of the practice — a fourth class this tree did not
predict, and the one `.2` has to decide about.

### The instrument's own control failed first — recorded, not buried

Control B (a constructed two-entry fixture — decision [`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)
rung **R1**, no match step to silently no-op) was run against the `Landed as:` detector **before** its
number was reported, and **it failed**: the detector matched the marker inside a code span and
false-negatived. Anchored to line start, the count moved **75 → 77**; both additions are `POINTER STUB`
entries that legitimately carry no hash, so the verdict is unchanged and the instrument is now sound.
Recorded because `NEGATIVE-CONTROL-HARNESS.1`'s entire subject is that this is the step that gets skipped.

### One live violation, measured in this session, out of denominator

Decision [`0031`](../decisions/0031-ssd-volume-exclusivity.md) §1 puts **"agent scratch"** inside the
storage obligation. `scripts/check_no_boot_volume_refs.sh` scopes itself to **tracked files**, with the
comment *"untracked scratch is the author's business"* — narrower than the decision it enforces. This
session wrote three scratch files to a boot-volume path before re-reading `0031`; the driver was green
throughout, because it structurally cannot see them.

Control C, run on-volume so it does not itself violate the doctrine: the same banned string in an
**untracked** file ⇒ check exits `0`; the identical file **staged** ⇒ check fails, naming it. The gap is
structural, not an accident of this session.

This is the tree's clearest single instance — a doctrine the author had **already read**, violated
within twenty minutes, invisible to all four enforcement layers, caught only by re-reading the decision
record. It is not a `COMMIT.md` checklist item, so it is reported outside the denominator; `.2` owns it.

### Honest limits of this measurement

- **Obligation 20 has no history.** `git_message_brief.txt` is gitignored, so only its present state is
  knowable. "Healthy" here means *healthy now*, and no stronger claim is available.
- **The 32 % is label conformance, not information loss** — established by reading six entries, above.
- **Five obligations are unmeasured**, not silently passed. Their predicate is not recorded anywhere.
- **The 159-commit E4 lag is a stated honest limit** (`DOCTRINE_ENFORCEMENT.md` §9), not a finding; the
  push cadence is an owner-set risk appetite recorded in [`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(d).
- **`n = 5`** for the newest bucket of `src/`-touching commits — too small to read a trend from, and it
  is not read as one.

- ID: `UNGATED-PRACTICE-AUDIT.4`
  Status: `done`
  Goal: `Treat the SECOND half of the gated-workflow-shell-gotchas card — the &&-cleanup hazard — which .3 explicitly left as discipline-only and therefore left lurking.`
  Acceptance: `.3 fixed the piped-exit-status half in tooling and wrote, in the card itself, that "the &&-cleanup half of this card is STILL discipline only — no tool guards it, and git commit -F brief && truncate -s 0 brief remains a live way to destroy an unlanded commit message." That sentence is exactly what decision 0041 §(f) now forbids: a named hazard recorded and walked past. THE HAZARD IS LIVE IN THIS SESSION'S OWN TRANSCRIPT — commits at e0a71bd and 75eb48d ran `git commit -F brief | tail -14` and then truncated the brief in a SEPARATE command, so a hook rejection would have emptied a message that had not landed. FIRST verify the mechanism empirically rather than trusting the card's wording: with `&&`, a rejected commit short-circuits and truncate does NOT run, so the recorded incident was probably `;`-separated or a piped commit whose status was lost — establish which, because the treatment differs. THEN apply 0047 R1: a small tracked helper that runs the commit and truncates ONLY on success removes the need to sequence it correctly by hand. ALSO extend .3's PreToolUse allowlist to `git commit` / `git push`, whose piped status matters MORE than a test's (losing the message is worse than losing a verdict) — and re-run scripts/hooks/probe_block_status_destroying_pipe.sh, adding both cases, since a widened allowlist is a new cry-wolf risk.`
  Verification: `DONE — AND THE CARD WAS WRONG ABOUT THE MECHANISM, WHICH CHANGED THE TREATMENT. The leaf required verifying the mechanism empirically BEFORE trusting the card's wording, and that instruction paid for itself. MEASURED in a throwaway repo whose pre-commit hook rejects (scripts/probe_commit_slice.sh Part 1, re-runnable, sandbox under .cache/ per 0031): `git commit -F b && truncate -s 0 b` leaves the brief INTACT (status 1) — && SHORT-CIRCUITS, so the form the card named as THE live hazard is the one form that is SAFE. What actually destroys an unlanded message is `;` (status 0, emptied), `commit | tail && truncate` (status 0, emptied — the pipe defeats the &&), and `commit | tail` followed by a separate truncate (status 0, emptied — the shape run live at e0a71bd and 75eb48d). ANTI-VACUITY CONTROL, row E: the same && shape with the hook ACCEPTING must EMPTY the brief, and does — without it, "preserved" would also be satisfied by a truncate that never runs and every row would pass for the wrong reason. THE STRUCTURAL CONSEQUENCE: there was never a second, independent half of this card. The piped-exit-status fault CREATES the cleanup fault — the pipe reports tail's 0, the rejected commit reads as landed, and the guard that would have saved the message runs anyway. So .3 did not leave a separate hazard untreated; it left the DOWNSTREAM CONSEQUENCE of its own hazard undescribed, and described it wrongly. TREATMENT, 0047 R1 (remove the need, not restate the rule): scripts/commit_slice.sh runs COMMIT.md steps 7-9 in ONE process — git commit -F, then clear the brief IF AND ONLY IF the commit landed, then git log -1 — so the ordering is not the author's to get right. It refuses an empty or missing brief (the DOWNSTREAM DAMAGE of the fault: once a message is destroyed the next thing that happens is a commit with no message) and ends with `commit_slice: EXIT <n>` on stdout so its own verdict survives a pipe, the ram_guard convention. It deliberately does NOT assert the brief is untracked — .gitignore owns that with a 0-of-811 record and a second mechanism for a job with a perfect record is the over-gating this tree's Non-Goals call a defect. ITS OWN CONTROL FOUND A DEFECT IN IT, recorded not buried: the first cut resolved the repo root from `dirname $0/..`, so it jumped back to ANVIL's own root and refused on a brief that was never the one under test — FOUR sandbox rows passed VACUOUSLY and only the exit-status assertion (want 1, got 2) exposed it. Repaired to `git rev-parse --show-toplevel`, which is also the portable form. R2 (the residue): git commit / git push added to .3's PreToolUse head allowlist, because a piped commit is what converts the safe form into the unsafe one, and a lost message costs more than a lost verdict — the brief is gitignored, so it is gone from everywhere. THE WIDENING IS PROVED LOAD-BEARING, not asserted: the probe gained BLOCK_HOOK, and today's 34-case probe run against `git show HEAD:` of the pre-.4 hook FAILS exactly the 5 new git rows and PASSES the other 29 unchanged — so the addition fires, and it introduced no cry-wolf regression. That baseline is 0047 rung R1: a git-derived file has no match step, so it cannot silently no-op the way a sed mutation can. Cry-wolf surface probed directly: `git log --grep | head`, `git status --short | grep`, `git show --stat | head`, `git log -1 --format | cat`, an unpiped `git --no-pager commit`, `scripts/commit_slice.sh | tail` and an `echo` of the hazardous string all ALLOW. 34/34 hook + 13/13 commit_slice. bash scripts/check_doctrines.sh green on all 10. Workflow tooling + docs; no src/ ⇒ DUT byte-identical.`
  Commit: `this commit`

- ID: `UNGATED-PRACTICE-AUDIT.5`
  Status: `done`
  Goal: `A Knowledge Map card's evidence: field can name a file that does not contain the evidence, and nothing notices. Decide whether that is gated, repaired by derivation, or accepted — and measure how many cards it affects before deciding.`
  Acceptance: `FOUND IN THE FIELD at .4, not by a census, and registered rather than walked past per 0041 §(f). [[gated-workflow-shell-gotchas]] cited "docs/tasks/COVERAGE-STEERED-GENERATION.md (both incidents on 2026-07-30)" as the evidence for BOTH halves of its claim. Measured: that file contains ZERO matches for truncate / git_message_brief / "commit message file" / emptied, and its only pipe- and exit-status hits are unrelated roll_knob verification prose. The citation was dangling. THE FAILURE MODE, stated: this is exactly why the wrong mechanism survived a week — a reader who wanted to check the && claim was sent to a file that never held it, so checking cost archaeology and nobody paid it. That is the retrieval failure knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md §0 exists to remove, inverted: the index pointed somewhere real and wrong, which is worse than pointing nowhere. SCOPE, and why this is not .4's job: .4 repaired the ONE card it touched; the question here is the CLASS. The KNOWLEDGE-MAP doctrine checks that required fields are PRESENT and that ids are unique — never that an evidence: path exists, let alone that it says what the card claims. EVIDENCE-CITATIONS is a different subject (anvil-<name> gate banks, not card front-matter). So the subject is unowned. FIRST measure the denominator — how many evidence: paths across the fact set do not resolve, and how many resolve but are silent on the card's own answers: keys — because "path exists" is cheap and mechanizable while "the file supports the claim" is the vacuous-check trap of DOCTRINE_ENFORCEMENT.md §9 and probably must NOT be gated. Per 0047, removing the need outranks watching harder; per this tree's Non-Goals, recorded acceptance is a legitimate outcome and over-gating is a defect in its own right. AMENDED AT .2 (decision 0054 §(e)) — this leaf gains a SECOND, adjacent leg rather than a new leaf being opened, because it is the same subject (what a card's front matter proves about the card): KNOWLEDGE-MAP requires at least ONE OF evidence: or reverify:, and 22 of 80 fact cards (27.5 %) carry evidence: with NO reverify: — i.e. more than a quarter of the fact set satisfies the check using ONLY the field this leaf already proved can dangle. The sharper half is that reverify: does not save a card either: [[gated-workflow-shell-gotchas]] CARRIED one throughout (`false | tail -1; echo $?`, which re-executes the PIPE claim) while its OTHER claim — the && one, the false one — had no re-executable leg at all. So measure BOTH: how many evidence: paths do not resolve or are silent on the card's own answers: keys, AND how many cards assert more claims than their reverify: re-executes. .2 already decided the second is NOT gateable (semantic; it would gate the author's self-description — 0047 candidate C); this leaf owns the denominator and whatever R1 follows from it.`
  Verification: `DONE — MEASURED AT 0055, AND THE FIRST THING THE CENSUS FOUND WAS THAT THE DENOMINATOR IT WAS HANDED WAS TAKEN OVER THE WRONG UNIVERSE. 0054 §(e) routed "22 of 80 fact cards"; the Knowledge Map's own KM_SCAN_DIRS is `docs/knowledge docs/decisions`, so a decision record IS a fact card and the set is 133. Corrected: 52 of 133 (39.1 %) rest on evidence: with no reverify:, of which 30 are decision records §(e) never looked at. THE PART WORTH KEEPING IS WHY IT SURVIVED: 0054 carries scripts/reverify_0054.sh precisely so its counts could not be trusted, and that leg REPRODUCES 22 of 80 FAITHFULLY, because it iterates docs/knowledge/*.md — the same half-universe the claim came from. A reverify leg re-runs the AUTHOR'S EXTRACTOR and therefore inherits its blind spot: it proves a count was DERIVED rather than guessed, never that it was taken over the RIGHT SET. That is strictly sharper than §(e)'s own finding (a reverify proves one claim), and it was found by re-deriving rather than by reading. LEG 1, RESOLUTION: 727 literal paths cited across 133 cards; 23 do not resolve, and 18 of those are CORRECT — 11 anvil-<name>/ gate corpora (bulk and untracked by design, EVIDENCE-CITATIONS' subject) and 7 CHANGES.md citations (ARCHIVE-RETRIEVAL's, retrievable by contract). Classification is DERIVED — the ARCHIVED class reads former_path out of docs/archive/ descriptors, the BANK class the anvil- prefix — never a hand-list, which would be the 0033 shadow. VERDICT: NO RESOLUTION DOCTRINE, on two independent grounds, both measured: a raw path-exists check fires on 22 cards of which 21 are compliant (95 % cry-wolf, and a gate that cries wolf gets deleted taking its real coverage with it), and a classified check would have to re-implement two other doctrines' vocabularies to stay quiet about their artifacts — the duplicate feedback_full_factorization forbids — after which it fires ZERO times. ONE GENUINE DEFECT FOUND AND REPAIRED ON SIGHT: docs/knowledge/gate-frequency-is-not-evidence.md cited docs/decisions/0040-memory-pointer-byte-cap.md, which does not exist; the record is 0040-overflow-destination-classification-and-the-unmeasured-axis.md, and the wrong name had propagated into the generated KNOWLEDGE_MAP.md. UNEXPLAINED 6 -> 5. THE 5 SURVIVORS ARE ONE CLASS, NOT FIVE: every one cites a check retired with CHANGES.md at 0053. With the 7 CHANGES.md citations that is twelve instances of a citation that was CORRECT WHEN WRITTEN AND WAS RETIRED UNDERNEATH IT — registered as .8 rather than fixed here, per the splitting rule. LEG 3, THE SEMANTIC HALF: BUILT AND THEN REFUTED BY ITS OWN CONTROL, which is the whole point. The predicate a competent author writes first — do any of the card's id terms appear in any cited file — flags 0 of 128, and that 0 means nothing until run on a known-bad case. Run against the PRE-.4 STATE OF THE CARD THAT WAS WRONG (git show a079309^:, i.e. 0047 rung R1 with no match step to no-op) IT PASSES: `gated` appears 5 times and `workflow` once in the miscited file, while `truncate`, `git_message_brief` and `emptied` — everything the card was actually about — appear ZERO times. The predicate scores a hit on two ordinary words and never fires. So leg 3 now PRINTS THE VACUITY VERDICT BESIDE ITS 0, permanently, because a bare 0 reads as health and means the opposite. This is DOCTRINE_ENFORCEMENT.md §9's delete-the-subject test applied to a check that was never registered, and 0054 §(c)'s lexical limit measured on the instance rather than argued. INSTRUMENTS TRACKED, NOT LEFT IN SCRATCH (the lesson 0054's own follow-up commit had to learn): scripts/measure_km_evidence.py, every leg count-floored, plus scripts/control_km_evidence.sh — a CONSTRUCTED FIXTURE (0047 R1), 5/5: a missing path lands in UNEXPLAINED, an archive former_path in ARCHIVED, a bank corpus in BANK, the fixture run exits 0, and an EMPTY fact set TRIPS THE FLOOR (the anti-vacuity leg, without which every clean reading is also satisfied by an extractor that matched nothing). THE CONTROL EARNED ITS KEEP TWICE, both recorded rather than smoothed over: its first run reported 3 spurious FAILs because its own awk matched the census's PROSE lines (`BANK and ARCHIVED are...` yielding "and" as the count) — a control that misreads its subject reports a failure that is not there — and it exposed a REAL defect in the census, a leg-2 floor asserting `0 docs/knowledge cards carry evidence:` when what it guards is the FIELD PARSER; that floor was describing the default corpus rather than the parser, so it cried wolf on a legitimate fixture and was corrected to `0 scanned cards carry evidence:`. bash scripts/check_doctrines.sh green on all 10. Docs + two instruments; no src/ ⇒ DUT byte-identical.`
  Commit: `this commit`

- ID: `UNGATED-PRACTICE-AUDIT.8`
  Status: `done`
  Goal: `Twelve KM citations were correct when written and were retired underneath them. Make each self-describing, or record why not.`
  Acceptance: `REGISTERED AT .5 FROM ITS OWN CENSUS (0055 §(b)), not from an impression, and the instance list is re-derivable rather than copied: python3 scripts/measure_km_evidence.py prints the 5 UNEXPLAINED citations, and the 7 ARCHIVED ones are the CHANGES.md rows in the same leg. THE CLASS: 7 cards cite CHANGES.md and 5 cite a check retired with it at 0053 (scripts/check_diagnosis_evidence.sh x4, scripts/check_changes_entry_placement.sh x1). None was wrong when written. A reader following any of them today reaches nothing and is told nothing — which is EXACTLY .5's founding failure mode, that an index pointing somewhere real and wrong is worse than one pointing nowhere. THE REPAIR IS THE MOVE COMMIT.md AND TOOLBOX.md ALREADY TOOK: name the retirement and the archive descriptor at the citation, so the reader learns the artifact is retrievable rather than missing. FIRST DECIDE WHETHER A DECISION RECORD'S evidence: MAY BE EDITED AT ALL, and do not assume it: MEMORY_ARCHITECTURE.md §10 says supersede, never silently rewrite, and 7 of the 12 sit in docs/decisions/. A pointer repair is arguably not a rewrite of the claim — but that argument must be made explicitly in the leaf, not assumed, and the dated-amendment shape .7 used on 0054 §(d) is the precedent if it is. THE 5 SCRIPT CITATIONS MAY NEED A DIFFERENT ANSWER FROM THE 7 CHANGES.md ONES: CHANGES.md has an archive descriptor to point at, the retired checks have none, and MANUFACTURING two descriptors just to give a citation a target would be inventing an archive to satisfy a footnote — say so and pick, do not drift into it. RE-RUN THE CENSUS AFTER THE EDIT and record the before/after, since the numbers 0055 states are the ones a reader will re-run. NOT A LICENCE TO GATE: 0055 §(b) declined a resolution doctrine on a measured 95 % cry-wolf rate and this leaf does not reopen that.`
  Verification: `DONE — THE RULING CAME FIRST AND RESTS ON A PRECEDENT RE-DERIVED FROM GIT, NOT ON AN ARGUMENT FROM TASTE. Recorded at 0056. THE RULING: a landed record's RETRIEVAL POINTER (the evidence:/reverify: front matter) may be repaired in place provided the repair is ADDITIVE and NON-SILENT; its CLAIMS — prose, numbers, dated measurements — may not, and follow MEMORY_ARCHITECTURE.md §10's supersede rule or the dated-amendment shape .7 used on 0054 §(d). FOUR GROUNDS, and the fourth is the one that settles it: §10's subject is `when a FACT changes`, and no fact changed — the world under a pointer did; 0039 non-license 1 governs what a record SAYS about the past, and 0038's citation is the sharpest test (`CHANGES.md (44,083 lines / 646 entry headings, measured at c758c6c)`, a dated measurement) which the repair leaves numerically intact; leaving a pointer dangling is itself the SILENT corruption §10 forbids, by omission; and the operation is ALREADY PRECEDENTED HERE — at 45cb334 (EVIDENCE-BANK-DURABILITY.3) the landed, status: current ADR 0030 gained two paths in evidence: and had its reverify: REPLACED, with the replacement naming its own amendment INSIDE the field. That was found by `git log -p --follow`, not remembered. THE INSTANCE LIST IS DERIVED, AND ONE PUBLISHED FIGURE IS CORRECTED: the census now prints the ARCHIVED rows as well as the UNEXPLAINED ones, so all twelve are re-derivable from the instrument rather than copied out of a record. The acceptance said `7 of the 12 sit in docs/decisions/`; measured, it is 8 INSTANCES across 7 DECISION RECORDS (0002, 0026, 0030, 0031, 0037, 0038 x2, 0045) plus 4 instances across 3 knowledge cards — 12 across 10 cards. Records and instances are not the same count and the leaf that acts on them must not conflate them. TWO SHAPES, DECIDED RATHER THAN DRIFTED INTO, exactly as the acceptance required: the 7 CHANGES.md citations point at the retention CONTRACT (docs/archive/changes-md.md) and deliberately do NOT copy its 40-character locator, a number beside the thing that owns it being one more copy of it (0033); the 5 retired-check citations carry an INLINE git locator, and NO ARCHIVE DESCRIPTOR WAS MANUFACTURED — a descriptor is a retention contract with an owner, a digest and ARCHIVE-RETRIEVAL re-proving it every commit, so writing two for a pair of 60-line checks would be inventing an archive to satisfy a footnote AND minting a permanent obligation. The reader needs a ROUTE, not a contract, and the route already exists in git. THE REPAIR IS EARNED BY AN ORACLE, NOT BY THE WORD `retired`: the census gained a fourth class, RETIRED, carved out of UNEXPLAINED only and granted ONLY when git cat-file -e <ref>:<path> succeeds — so a mistyped or copied-from-the-wrong-record locator stays UNEXPLAINED. Without that leg the class is the author writing their own exemption into the field under audit, which is 0047 candidate C and the §9 vacuity failure in its purest form. CONTROLLED WITH A CONSTRUCTED FIXTURE (0047 rung R1), 5 rows -> 9, and THE LOAD-BEARING ROWS ARE G AND H, NOT F: F alone is equally satisfied by a classifier that returns RETIRED for every unresolved path. F a resolving locator -> RETIRED; G a real-shaped locator that does not resolve -> stays UNEXPLAINED; H the bare word with no locator -> stays UNEXPLAINED; I a citation naming its descriptor -> the self-description sub-count moves 0 of 1 -> 1 of 1. The fixture uses a REAL ref:path from this repository's history rather than a stub, because the oracle under test IS git cat-file and stubbing it would bypass the extraction under test ([[test-seam-bypassing-the-extraction-under-test]] — admissible where the bypassed thing is input, refused where it is the subject). ARCHIVED GAINS A REPORTED SUB-COUNT, NOT A SECOND CLASS (how many of those citations name the descriptor that retains them): the class is correct by design either way — the READER is what was failing — and BANK/ARCHIVED/UNEXPLAINED keep exactly the meanings 0055 published so that record's numbers still reproduce. THE REPAIR INFLATED ITS OWN MEASUREMENT FIRST, AND THE NEW CLASS IS WHAT CAUGHT IT: the first cut annotated the five checks with `retired with CHANGES.md at 0053` and ARCHIVED went 7 -> 10, because a path named inside a CITATION LIST is a citation — 0054 §(c)'s subject-versus-mention limit arriving inside the instrument built to measure this very class. Fixed by removing the CAUSE not the number: the annotation now names the DECISION (0053) rather than the file, which is at least as informative and adds no token. Noticed only because the new class PRINTS ITS ROWS instead of a bare count. BEFORE -> AFTER, same instrument: 736 paths / 23 unresolved / 11 BANK + 7 ARCHIVED + 0 RETIRED + 5 UNEXPLAINED / self-describing 0 of 7  ==>  743 / 23 / 11 + 7 + 5 + 0 / 7 of 7. With 0056 itself landed: 754 / 24 / 11 + 8 + 5 + 0 / 8 of 8 — this record is a fact card whose evidence: cites CHANGES.md while describing the repair and names the descriptor in the same field, so it self-classifies CORRECTLY; stated in the record IN ADVANCE per 0055's own precedent rather than left for the next reader. 0055 CARRIES A DATED AMENDMENT, NOT A REWRITE (this leaf's own ruling applied to this leaf's own dependency): its §(b) table stays the dated measurement it was, and both the section and the reverify: string tell a re-runner that the 5 that were UNEXPLAINED are the 5 that are now RETIRED — so a changed number reads as the repair, not as a broken census. Its ground 2 (`fires 0 times once the five .8 citations are repaired`) is now literally true rather than predicted. NO GATE ADDED: 0055 §(b)'s 95 % cry-wolf verdict is not reopened, and 0056 non-license 4 says so. bash scripts/check_doctrines.sh green on all 10; bash scripts/control_km_evidence.sh 9/9; scripts/check_markdown_tables.sh clean; KNOWLEDGE_MAP.md regenerated. Docs + two instruments; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.`
  Commit: `this commit`

- ID: `UNGATED-PRACTICE-AUDIT.6`
  Status: `done`
  Goal: `Repair COMMIT.md item 2 so it describes the host it names — the one eroding candidate .1 measured, which 0053 re-hosted rather than repaired.`
  Acceptance: `DECIDED AT .2 (decision 0054 §(b)); this leaf executes and must not re-open the verdict. Rewrite item 2 to require what the owning leaf actually carries — its Verification field and Verification Log stating what changed, why, the validation actually run, and its measured effect — WITHOUT prescribing four labels (What./Why./Validation./Impact.) that appear in 0 / 0 / 1 / 0 of 86 task files and that neither docs/tasks/TEMPLATE.md nor docs/TASK_TREE.md's Node Rules define. THE REQUIREMENT MUST NOT WEAKEN: 0053 made this leaf the ONLY live-doc evidence surface, so what is repaired is the NAMING, never the obligation (0054 non-license 2). THEN RE-DERIVE .1's DENOMINATOR with its two recorded awk commands and record the result — the discipline .4 established and 0054 §(a) proved necessary, since a checklist edit that silently moves the denominator invalidates the measurement this whole tree rests on. Do NOT add a gate: 0054 §(b) records why (a gate over four labels would mandate retro-fitting 86 append-only layer-B files, and the real oracle stays the cited commands re-running, per DOCTRINE_ENFORCEMENT.md §6).`
  Verification: `DONE — THE SPECIFICATION NOW DESCRIBES ITS HOST, AND THE DENOMINATOR WAS RE-DERIVED AFTER THE EDIT RATHER THAN BEFORE IT. COMMIT.md item 2 rewritten around the fields docs/TASK_TREE.md Node Rules and docs/tasks/TEMPLATE.md actually define — the leaf's Verification: field and the tree's Verification Log row state what changed, why, the validation actually run and its measured effect; the Commit Log row carries the subject. THE OBLIGATION IS UNCHANGED AND SAYS SO IN THE ITEM (0054 non-license 2): still the ONLY live-doc evidence leg since 0053, still written in full rather than summarized, still carrying the DOCTRINE_ENFORCEMENT.md §6.1 self-tick warning. What was deleted is FOUR LABEL NAMES inherited from a file that no longer exists. The item now records WHY they are gone at the point a reader would otherwise re-add them — 0 / 0 / 1 / 0 of 86 task files, ~0 % against the old host's 32 % — which is the BOOTSTRAP-READ-CONTRACT.4 precedent (name the ruling where the collision happens) rather than leaving the repair to be re-litigated from 0054. NO GATE ADDED, per 0054 §(b). DENOMINATOR RE-DERIVED WITH .1's TWO RECORDED COMMANDS, BEFORE AND AFTER: 12 numbered items and 4 sub-boxes both times, item 2 still one obligation at .1's granularity, so the checklist still decomposes to 20 and .1's measurement is NOT silently invalidated — the discipline .4 established and 0054 §(a) proved necessary. THE EDIT WAS ALSO CHECKED FOR THE OPPOSITE FAILURE: writing the four labels into a task file would have moved 0054 §(b)'s own 0/0/1/0, so they are backticked here, never bolded, and scripts/reverify_0054.sh re-run confirms 0 / 0 / 1 / 0 unchanged across 86 files. ONE DEFECT FOUND IN THE INSTRUMENT AND REPAIRED IN PLACE: leg 1 of that script asserted `a label item 2 REQUIRES is absent from its host` — a live-requirement claim that this leaf had just made false, i.e. the exact defect .6 exists to repair, reappearing inside the instrument that measured it. Its extraction and its expected numbers are untouched (the 0/0/1/0 is a dated fact about the task files, not about item 2's wording); only the tense of its claim changed. ONE FINDING ROUTED, NOT LOGGED (0041 §(f)): leg 3 of the same script prints `-> 8` above an ok line asserting `recorded as 2`, because 0054's OWN LANDING named .cache/scratch in six more tracked files — a measurement invalidated by the act of recording it, distinct from 0054's already-stated drifting-denominator limit, which is about a window moving with HEAD. The load-bearing half is intact and was re-measured here: 0 of the 10 agent-facing surfaces name it. Amended into .7's acceptance rather than fixed here, because .7 changes that count BY DESIGN and a per-commit constant would go stale a second time. bash scripts/check_doctrines.sh green on all 10; scripts/check_markdown_tables.sh clean. Docs + one instrument comment; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.`
  Commit: `this commit`

- ID: `UNGATED-PRACTICE-AUDIT.7`
  Status: `done`
  Goal: `Make .cache/scratch/ the on-volume scratch path an agent reaches for FIRST, closing the 0031 §1 gap that check_no_boot_volume_refs.sh structurally cannot see.`
  Acceptance: `DECIDED AT .2 (decision 0054 §(d)); this leaf executes and must not re-open the verdict — widening the check to untracked files is DECLINED for a structural reason (untracked scratch can be created and deleted between commits, so the tree a pre-commit check reads never contains it; and 0031 itself exempts the harness's own runtime files under a boot-volume path, so no repo-side check can separate agent-chosen project scratch from harness files in the same directory). THE R1 MOVE: .cache/scratch/ already exists, is already gitignored, and is already on the repository volume — it is named in exactly 2 tracked files (both decision records, inside honest-limit prose) and 0 of 10 agent-facing surfaces, so an agent reaching for scratch has no on-volume default in its read path and takes what its harness offers. Name it where a session actually reads, WITHOUT restating 0031 (a second copy of a directive is the 0033 shadow 0041 §3 forbids — point at it). STATE THE CEILING RATHER THAN OVERCLAIMING: 0047 measured that a helper cannot compel its own use, so this is E1 with E1's known limit; the honest claim is that an agent that reads the bootstrap finds an on-volume default where today it finds nothing. NAME THE REVERSAL TRIGGER in the record: a SECOND occurrence moves this to the .3/.4 harness-hook precedent, which CAN observe an event that leaves no repository trace. One occurrence does not clear this tree's own over-gating bar. AMENDED AT .6 — ALSO REPAIR scripts/reverify_0054.sh LEG 3, WHICH THIS LEAF WILL OTHERWISE BREAK A SECOND TIME. That leg counts TRACKED FILES naming .cache/scratch and its ok line asserts `recorded 2026-08-08 as 2, both decision records`; re-run at .6 it prints 8, because 0054's own commit named the path in six more tracked files (KNOWLEDGE_MAP.md, docs/TASK_TREE.md, INDEX.md, the record, the task file, the script itself). THE MEASUREMENT WAS INVALIDATED BY THE ACT OF RECORDING IT — which is NOT the drifting-denominator limit 0054 already states under Honest limits, that one being a window that moves with HEAD. The leg is count-floored only, so it prints a number and an ok line that disagree and still exits 0. THE FIX IS NOT A NEW CONSTANT: this leaf raises that count again by design, so assert what the claim actually IS and what .7 actually changes — the 10 agent-facing surfaces named in 0054 §(d) (6 bootstrap pointers + SESSION_BOOTSTRAP.md / TOOLBOX.md / MEMORY.md / README.md), measured 0 of 10 at .6 and expected non-zero after this leaf. Keep the leg count-floored so a broken extractor still fails loudly.`
  Verification: `DONE — THE ON-VOLUME DEFAULT IS NOW IN THE READ PATH, AND THE COUNT IS 8 OF 10 BY RULING RATHER THAN 10 OF 10 BY FORCE. Named in all SIX bootstrap pointers (AGENTS/CLAUDE/GEMINI/.cursorrules/.windsurfrules/.github/copilot-instructions), in SESSION_BOOTSTRAP.md under its own section, and in TOOLBOX.md as Part 1 §8. The six were edited with ONE identical sentence and their BODIES RE-PROVED BYTE-IDENTICAL afterwards (all six hash f5bb5dd72d9e over the non-title lines), because DOCTRINE_ENFORCEMENT.md §8 Group C requires identical bodies and six separate edits is exactly how that silently forks. 0031 IS POINTED AT, NEVER RESTATED (0033 shadow / 0041 §3): what these surfaces add is the DEFAULT PATH; the rule stays in the decision record. THE TWO EXCLUSIONS ARE RULINGS AND ARE STATED AS SUCH: MEMORY.md is layer A, overwrite-only under a hard byte cap, and a standing operational default is precisely the layer-C content 0041/0050 moved OUT of it; README.md is a landing page under README_POLICY.md, which admits only objective / first-use / architecture / navigation changes. Driving the number to 10 would breach two doctrines to make a third look tidier. E1 CEILING AND REVERSAL TRIGGER BOTH WRITTEN INTO SESSION_BOOTSTRAP.md, not left to judgement: 0047 measured that a helper cannot compel its own use, so the honest claim is only that a session reading the bootstrap now finds an on-volume default where it found nothing — and a SECOND occurrence moves this to the .3/.4 harness-hook precedent. THE AMENDED HALF FROM .6, AND IT TOOK TWO ATTEMPTS: scripts/reverify_0054.sh leg 3 counted TRACKED FILES naming the path and recorded 2, a number 0054's OWN COMMIT falsified by naming it in six more; rebuilt to score the 10 enumerated surfaces, the FIRST CUT READ 9 BECAUSE .6 HAD WRITTEN THIS LEAF'S OWN next_action INTO MEMORY.md — layer A rotates every leaf, so the exclusions are not merely unscored but UNCOUNTABLE, and the leg now scores the 8 eligible and prints the 2 excluded with their reason. NEGATIVE-CONTROLLED THREE WAYS AGAINST THE FINAL SCRIPT, each with the mutation PROVED to have landed (scripts/negative_control.sh refuses a zero-count substitution): (A) an eligible surface loses the path -> FIRES, exit 1; (B') MEMORY.md, an EXCLUDED surface, GAINS the path -> SILENT, count still 8 of 8 — which puts the repair itself under control instead of asserting it, since inflating that count is exactly what the pre-repair leg did; (C) a listed surface that does not exist -> FLOOR fires (exit 1, two FLOOR notes), carried by a `mv` rather than a substitution, i.e. 0047 rung R1 with no match step to no-op, restored and re-verified green. B' IS THE INVERSE OF THE CONTROL FIRST ATTEMPTED, AND THE INSTRUMENT IS WHY: the first form removed the path from MEMORY.md and returned EXIT 9 — the substitution matched nothing — because this leaf's own rewrite of next_action had already removed it. That is negative_control.sh doing precisely the job 0047 built it for, on this leaf, at the moment a stale control would otherwise have read as a clean pass. 0054 §(d) carries a DATED AMENDMENT rather than being rewritten (MEMORY_ARCHITECTURE.md §10: supersede, never silently mutate) — the 0-of-10 table stays as the dated measurement it was. bash scripts/check_doctrines.sh green on all 10; scripts/check_markdown_tables.sh clean. Docs + one instrument; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.`
  Commit: `this commit`

- ID: `UNGATED-PRACTICE-AUDIT.9`
  Status: `done`
  Children: `.9a` (measure the boundary), `.9b` (direct file tools), `.9c` (literal Bash destinations), `.9d` (combined verification)
  Goal: `Apply .7's named reversal trigger: a SECOND off-volume-scratch occurrence moves the treatment from prose (E1 discovery) to the .3/.4 harness-hook precedent, which can observe an event that leaves no repository trace. THIRD OCCURRENCE RECORDED 2026-08-17 — see the dated notes below this node; FIFTH recorded 2026-08-31.`
  Acceptance: `THE VERDICT IS ALREADY TAKEN AND THIS LEAF MUST NOT RE-OPEN IT. .7 installed the on-volume default in 8 of 10 agent-facing surfaces and wrote its own reversal condition into SESSION_BOOTSTRAP.md in those words: "The reversal trigger is named rather than left to judgement: a second occurrence moves this to the harness-hook precedent of UNGATED-PRACTICE-AUDIT.3/.4, which CAN observe an event that leaves no repository trace." 0054 §(d) had DECLINED widening scripts/check_no_boot_volume_refs.sh on a structural ground that still holds — untracked scratch can be created and deleted between two commits, so the tree a pre-commit check reads never contains it — and that decline is exactly why the escalation target is a HARNESS HOOK rather than a doctrine check. THE OCCURRENCE, recorded because a trigger without its instance is unauditable: 2026-08-11, in flight during LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b1. The session had read SESSION_BOOTSTRAP.md's scratch section in the same session, then wrote a file into the per-session scratch directory the harness advertises at start-up — a boot-volume path, deliberately not quoted here — while reaching for somewhere to hold a derivation input. It was deleted within the same turn and nothing was tracked, so the tree carries no trace — WHICH IS THE POINT: no repository-side check could have seen it, and E1 discovery demonstrably did not prevent it in the one session best positioned to comply. That is now TWO instances of the identical failure (UNGATED-PRACTICE-AUDIT.1's, and this one), and 0047's measured ceiling — a helper cannot compel its own use — is the reason prose was always going to be insufficient. WHAT THIS LEAF OWES. (1) A PreToolUse hook in .claude/settings.json, on the .3/.4 pattern, that observes a WRITE whose path lies outside the repository volume and blocks it with the on-volume alternative named — the shape scripts/hooks/block_status_destroying_pipe.sh already proves works, and which must be NARROW BY CONSTRUCTION for the same reason that one is: 0031 itself exempts the harness's own runtime files under a boot-volume path, so a hook that fired on those would be deleted and take its real coverage with it. Deriving that boundary is the leaf's central design question and must be answered with a measurement, not an intuition. (2) A TRACKED CONTROL, on the precedent of scripts/hooks/probe_block_status_destroying_pipe.sh — a case table with the harness-runtime cases proved SILENT and the agent-chosen-scratch cases proved BLOCKED, plus a git show HEAD: baseline leg proving the head addition is load-bearing rather than decorative. (3) THE HONEST LIMIT STATED: a harness hook is harness-specific, so this closes the path for Claude Code and NOT for any other harness, while 0031 binds every author. That asymmetry is the residue and must be written down rather than discovered — DOCTRINE_ENFORCEMENT.md §8 Group D already says a harness hook is a bonus and never the enforcement, so this leaf may not claim the doctrine is now gated. (4) NO SECOND MECHANISM: check_no_boot_volume_refs.sh keeps its tracked-file subject unchanged (0054 §(d)), and this leaf adds nothing to scripts/check_doctrines.sh — a control's subject here is an EVENT, and there is no tree state for a pre-commit gate to read. (5) A DATUM THIS REGISTRATION EARNED, worth carrying into the design: the first draft of THIS acceptance quoted the offending absolute path verbatim, and NO-BOOT-VOLUME-REFS blocked the commit for it. That is the existing doctrine working exactly as designed on the one artifact it CAN see — the tracked description of the event — while remaining structurally blind to the event itself. The repair was to reword, never to widen ALLOW_RE, and it is recorded here because it locates the boundary precisely: the doctrine owns tracked REFERENCES, the hook must own untracked WRITES, and those are two subjects rather than one job done twice. THIRD INSTANCE, 2026-08-12, AND IT IS THE FIRST ONE AFTER .7's TREATMENT LANDED — which changes what this leaf can claim rather than merely adding a tally mark. In flight during LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10c1a, a session that had read SESSION_BOOTSTRAP.md's scratch section IN FULL AT BOOTSTRAP, and CLAUDE.md's one-line restatement of it, and had already written eight files to .cache/scratch/ correctly in the same session, reached for the per-session directory the harness advertises at start-up when it needed somewhere to hold a throwaway script — because a PreToolUse hook had just blocked a heredoc and the reflex was to move the file, not to re-derive where files go. Recognised and deleted within the same turn, with the directory listed empty afterwards; nothing was tracked, so again NO REPOSITORY TRACE. WHY IT MATTERS MORE THAN INSTANCES 1 AND 2: both of those predate or coincide with .7, so the reading available then was that discovery had not yet been installed. It has been installed since 2026-08-11, in 8 of 10 agent-facing surfaces, and the failure recurred in the session BEST placed to comply — one that could quote the rule. That is 0047's ceiling (a helper cannot compel its own use) observed on the treated state rather than inferred from the untreated one, and it retires the remaining argument for another prose pass. IT ALSO SHARPENS THE HOOK'S TRIGGER CONDITION, which .9 calls its central design question: the write was not a considered choice of location but a REACTION to an unrelated block, so a hook that fires on the write itself is the only thing in the loop at the moment the mistake is made. Nothing here reopens the verdict; it is evidence for the leaf as already scoped.`
  Verification: `The repository Claude Code settings route Write, Edit, and Bash to the shared filesystem-device comparison. The protocol case table verifies the handled destinations, including a new file under a nonexistent directory and a nested working directory. The live fixture verified all three on-volume tool routes in Claude Code 2.1.335. The scope is Claude Code tool calls and the supported literal Bash syntax. Harness-managed session files have their own lifecycle.`
  Commit: `UNGATED-PRACTICE-AUDIT.9d — verify the scratch destination routes`

> **THIRD OCCURRENCE, recorded `2026-08-17` by the session that committed it.** Running a
> loop of `live_doc_inventory.py` modes, the transcript redirected each mode's output into
> the boot-volume temp directory the harness offers — an absolute path of the shape
> `NO-BOOT-VOLUME-REFS` forbids, against
> [`0031`](../decisions/0031-ssd-volume-exclusivity.md) §1 and this repository's own
> on-volume default. **Repaired in the next command** (removed, absence re-proved) and
> every later redirect in that session went to `.cache/scratch/`. **The path itself is not
> quoted here and that is not squeamishness:** writing it into a tracked file is the very
> thing `NO-BOOT-VOLUME-REFS` fails the commit on, and it did — the first draft of this
> note turned the driver red, which is the one layer that *can* see a boot-volume path once
> it reaches the tree, and a reminder that the gap `.9` addresses is exactly the half that
> never does. **It is recorded rather than quietly fixed because the count is this
> leaf's whole premise:** `.7` set the reversal trigger at a *second* occurrence, `-2.7a`
> recorded that second one, and this is the third — so the trigger has now fired twice and
> the prose default has failed three times, which is a stronger case for the hook than the
> one `.9` was registered on.
>
> **The instance is also evidence about the shape of the failure, not only its count.**
> The first two were an author reaching for scratch and taking what the harness offered.
> This one was a **redirect inside a shell one-liner** — no file was "created" in the
> author's mind at all, and `NO-BOOT-VOLUME-REFS` cannot see it because the path never
> enters a tracked file. A hook on the tool call is the only layer that observes it, which
> is exactly what `.9` proposes; a reminder in a bootstrap file is what already failed.
> This note adds a case to `.9` and does not decide it.

> **FOURTH OCCURRENCE, recorded `2026-08-19` by the session that measured it — and it is the
> HARNESS half, which until now had no instance.** `.9`'s own design question is *"where
> agent-chosen scratch ends and the harness's own runtime files begin"*, and the three
> occurrences behind it are all the first kind: an author reaching for scratch, or a redirect
> inside a one-liner. This one is the second kind and no author is involved at all.
>
> **THE MEASUREMENT.** This repository's `.git/worktrees/` registers **two** live worktrees whose
> checkouts do not sit on the repository volume: each `gitdir` pointer resolves into a *second,
> older clone* of this repository that lives on the **boot volume**, under that clone's own
> `.claude/worktrees/` directory. `df` puts the repository on one filesystem and both checkouts
> on another — the boot volume — and `du` puts **5.7 MB** and **4.9 MB**, **10.6 MB** of
> checked-out project data, there. Neither was created by anything in `docs/tasks/`,
> `scripts/`, or `src/`: both are harness session worktrees, named after harness sessions.
> Found incidentally, by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3a` running
> `git worktree list` after using two *on-volume* throwaway worktrees to bracket a control's
> red window. **Nothing looks for this**, which is the point.
>
> **IT IS A THIRD BLIND SPOT, NOT A REPEAT OF THE FIRST TWO.** `.9` already carries two:
> untracked scratch leaves no tree for a pre-commit check to read, and a shell redirect never
> enters a tracked file at all. This one is different again — the boot-volume string lives in
> `.git/worktrees/<name>/gitdir`, which is **git metadata rather than a tracked object**, so
> `NO-BOOT-VOLUME-REFS` cannot reach it by construction and neither could any widening of it
> that stayed inside `git ls-files`. `0054` §(d)'s structural decline therefore holds a third
> time, and for a third distinct reason.
>
> **WHAT IT IS NOT.** It is not ANVIL writing off-volume. `VOLUME-DATA-LOCALITY` is `done` and
> its claim — the program writes nothing off the repository volume, resolved at runtime by
> `src/paths.rs` — is untouched and was re-checked here. What moved is the actor: the harness,
> which that tree never claimed to cover.
>
> **RECORDED RATHER THAN REPAIRED, AND THE SAFETY IS MEASURED RATHER THAN ASSUMED.** Both
> checkouts are clean (`git status --porcelain` empty in each). One
> (`claude/distracted-sutherland-0ac170`) is an ancestor of `main` with **0** commits `main`
> does not have; the other's branch, `claude/silly-tu-db6046`, carries **56** commits `main`
> does not — a fact about the **branch**, whose refs and objects live in the repository's own
> store on the repository volume, and which removing a *checkout* does not touch. That
> distinction is stated so a later reader does not read *"clean"* as *"nothing to lose"*.
> Whether a harness session worktree is project data under
> [`0031`](../decisions/0031-ssd-volume-exclusivity.md) §1 at all — and therefore whether §13's
> copy/verify/use/delete protocol applies to it — is exactly `.9`'s question, and this note
> adds a case to it rather than deciding it.
>
> ---
>
> **CORRECTION, `2026-08-19`, ADDITIVE PER [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)
> — THE NOTE ABOVE IS WITHDRAWN AS A FINDING, AND THE MISTAKE IS MINE.** Everything above is
> left standing unrewritten because a landed layer-B claim is corrected beside, never in place
> — the treatment `.12`'s own Verification applied to `a3c22ad` one day earlier, for the same
> class of error.
>
> **IT WAS NOT NEW. `UNGATED-PRACTICE-AUDIT.12` MEASURED IT ON `2026-08-18` AND RULED ON IT,
> in this same file, about fifty lines below.** Its Acceptance carries the same two
> registrations with strictly more evidence than the note above: `st_dev` and inode proving the
> two `.claude/worktrees` directories are different objects rather than a symlinked view (the
> check I did not run), both HEADs resolving in **this** repository's object database, and the
> observation that `git worktree prune` does **not** remove them because their paths still
> exist. Its Verification records the ruling: **DECLINE a check** — the population is one,
> transient and already scheduled for removal, so a predicate over `git worktree list
> --porcelain` would fire once on a condition being resolved and never again — and one `git
> worktree prune` clears both once the clone is gone, proved there by a constructed rung-R1
> register/delete/prune control.
>
> **AND THE PATH IS EXCLUDED FROM EVERY AUDIT BY OWNER DIRECTIVE.**
> [`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(c), owner-set,
> verbatim: *"`~/Documents/github` is owner-owned. It holds the pre-move checkouts. No agent
> deletes or migrates it; the owner removes it themselves. It is excluded from every audit."*
> With the owner's `2026-08-18` statement that the boot-volume repository will be deleted, this
> is **completed-migration residue with a scheduled deletion** — `0031` being executed rather
> than violated. Surfacing it as news is the failure `0041` §(e) names, and `.12` names it
> first, against itself.
>
> **THREE CLAIMS IN THE NOTE ABOVE ARE THEREFORE FALSE AND ARE WITHDRAWN BY NAME:** that the
> harness half *"had no measured instance until now"* (`.12` is the instance); that it is
> *"`.9`'s question"* (it is `.12`'s, and `.12` answered it); and that it is a **fourth
> occurrence** of `.7`'s reversal-trigger class at all — it is not an occurrence of that class,
> so **`.9`'s premise count is unchanged at THREE** and nothing about that leaf moves.
>
> **HOW IT HAPPENED, because the cause is cheaper to fix than the symptom:** the session ran
> `scripts/task_tree_digest.py UNGATED-PRACTICE-AUDIT`, saw `` `.12` `` reported `done` in the
> frontier digest, and did not open it. A digest names the node; only the node carries what it
> decided. **Read the closed node before recording a finding in the tree that closed it.**
>
> **WHAT SURVIVES: an independent reproduction, and explicitly not a finding.** The figures
> above (two registrations, 5.7 MB + 4.9 MB, `/dev/disk5s1` against `/dev/disk3s1s1`, both
> checkouts clean, `claude/silly-tu-db6046` carrying 56 commits `main` does not) were taken
> without reference to `.12` and agree with it, which is worth exactly as much as a second
> derivation is worth and no more. Nothing here re-opens `.12`, and nothing was deleted.

> **FIFTH OCCURRENCE, recorded `2026-08-31` by the session that committed it.** Staging a
> `DEVELOPMENT_NOTES.md` entry for `UNGATED-PRACTICE-AUDIT.13`, the session wrote the draft
> into the per-session scratch directory the harness advertises at start-up — a boot-volume
> path, deliberately not quoted here for the reason the third occurrence's note gives — and
> then appended it. **Repaired in the next command by `0031`'s own sequence**: copied to
> `.cache/scratch/`, `cmp` verified byte-identical, the off-volume original removed, and a
> residue census run showing the directory empty. Every later scratch file in that session
> went on-volume.
>
> **It is the count that matters and the count is now five, against a trigger set at two.**
> `.7` named the reversal at a *second*; `-2.7a`, the third and fourth notes above, and this
> make five, in sessions that had all read the on-volume default. That is `0047`'s measured
> ceiling — *a helper cannot compel its own use* — restated by a fifth data point rather than
> by an argument.
>
> **And the shape is a third one, which is what this case adds.** The first two were an
> author reaching for scratch; the third was a **redirect inside a one-liner**; this one was
> a **tool call that names a path directly** — the harness's own file-writing tool, pointed
> at the directory the harness itself advertises in the session prompt. So the population
> spans three different mechanisms, and only the last of them is even *addressable* by a
> path-shaped predicate over a command string: a `PreToolUse` hook on this shape must read
> the tool's **arguments**, not a shell line, which is a design input `.9` did not have.
> This note adds a case and a constraint to `.9`; it does not decide it.
>
> **CORRECTED `2026-08-31` ON AN OWNER CHALLENGE, ADDITIVELY AND WITH NO LANDED BYTE
> REWRITTEN ([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)).**
> The session first explained this occurrence to the owner as a *constraint*: the writing
> tool requires an ABSOLUTE path, and the only absolute scratch root in context was the one
> the harness advertises. **The owner refused that account in one sentence — any absolute
> path here is under the repository volume — and the file mtimes settle it.** The same tool
> had been handed an absolute `/Volumes/SSD/…` path **four times in the preceding eleven
> minutes**, the last of them **52 seconds earlier**: `scripts/claim_shape_census.py`
> (13:18:21), `docs/toolbox/claim-shape-census.md` (13:20:01),
> `scripts/hooks/probe_block_status_destroying_pipe.sh` (13:26:54) and
> `docs/toolbox/hooks-block-status-destroying-pipe.md` (13:28:59), against the off-volume
> write at **13:29:51**. There was no missing option and no constraint.
>
> **THE CORRECTED CAUSE IS A CATEGORY CUE, AND IT IS A DIFFERENT DESIGN INPUT FOR `.9`
> THAN THE ONE ABOVE.** The routing was done on the KIND of file rather than on the
> VOLUME rule: a *repository file* cued the repository root, which the session had just
> typed four times, while a *scratch file* cued the harness block — whose text is phrased
> as precisely that, the destination for temporary files. Both paths were absolute, both
> were present, and the rule that separates them is about the volume, which is the one
> axis the cue does not carry.
>
> **WHY THIS MATTERS TO THE HOOK'S DESIGN RATHER THAN ONLY TO THE COUNT.** The reading a
> designer would otherwise take from the note above is *the agent lacked the on-volume
> path*, which suggests a remedy in discovery — name the path in one more surface. That
> remedy is already at 8 of 10 surfaces and is what failed. The measured cause is that E1
> prose loses to a **category association** at the moment of routing, in a session that had
> the correct path in hand and had used it a minute earlier. Only a check at the point of
> the write can see that, which is `.9`'s proposal — but the argument for it is now
> stronger and different, and the weaker version is left standing above rather than
> replaced.
>
> **AND THE SHAPE OF THE WRONG EXPLANATION IS ITSELF THE RECORD'S BUSINESS.** It located
> the cause in a constraint rather than in a choice, it was consistent with every fact the
> session had in hand, and it was never tested against the facts the session could have
> got in one command. That is the third instance in one session of a claim that fitted the
> available evidence and had not been asked of the obtainable evidence — the other two
> being a toolchain argument at `CI-GATE-HEALTH.25` and a census figure at
> `CLAIM-SHAPE-SHADOW-RUN.1`, both also caught by the owner. An explanation that exonerates
> its author is a claim, and it takes the same re-derivation as a number.

- ID: `UNGATED-PRACTICE-AUDIT.10`
  Status: `done`
  Children: `.10a` (measure and decide), `.10b` (implement the capacity comparison), `.10c` (verify the commit entry points)
  Goal: `A size threshold whose whole purpose is to fire while the remedy is still affordable is REPORTED and not gated — and it has already been crossed past the point where the remedy fits.`
  Acceptance: `THE INSTANCE IS MEASURED, NOT SUSPECTED, AND IT IS LIVE AT REGISTRATION. scripts/task_part_pressure_probe.py reads docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md at 0.0 transactions -- 374 B of headroom against a 23,136 B quantum, under the frozen 585,728 B per-part ceiling that 0036 (c) and .17 forbid raising. 0062 (a) set the rollover trigger at 1 transaction rather than 0 for exactly one reason, in its own words: the rollover is ITSELF a write to the part it seals, measured at 1,735 B on its first execution at .16b3a. There are 374 B, so the remedy no longer fits inside the bound -- in the tree that wrote the rule. THE CLASS, WHICH IS THIS TREE'S SUBJECT RATHER THAN THE CONTAINMENT TREE'S: 0062's trigger is enforced by a probe, and live_doc_inventory.py --debt states the limit in its own output -- OVER-CEILING is REPORTED here, never failed: this mode's exit code is declaration health, not repository compliance. So the one threshold designed to fire EARLY can be crossed with every gate green, which is DOCTRINE_ENFORCEMENT.md section 11's rule-nothing-checks anti-pattern applied to a number whose entire value is its earliness. It is the same shape as LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3d one level up, and the two should be settled together or explicitly not. WHAT THIS LEAF OWNS: the GATE question -- whether crossing a declared rollover trigger should fail a commit, where such a check belongs under feedback_full_factorization (the .26 precedent put frontier integrity inside MEMORY-ARCH rather than minting a doctrine), and how it avoids the deadlock that a gate firing on an already-over part would create, since the sealing commit must be allowed through or the remedy is unreachable by construction. THAT DEADLOCK IS THE DESIGN PROBLEM, not an edge case: a naive `fail when a part is past its trigger` blocks the very commit that repairs it. WHAT IT DOES NOT OWN: the disposal of the live instance. Sealing docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md, landing a preparatory commit outside the part, or re-deriving the ceiling under a new authority are containment decisions with an owner-facing cost, .17 forbids the third as a repair, and this leaf may not pre-empt them -- it is registered so the CLASS is owned per 0041, while the instance stays visible in MEMORY.md blockers and DEVELOPMENT_NOTES.md. WHAT IT MAY NOT DO: it may not resolve the instance by raising or re-deriving any ceiling, and it may not treat a probe that prints the right number as evidence the threshold is enforced -- that conflation is what this leaf exists to name. SETTLED 2026-08-13 BY 0065, which answers this acceptance's own "should be settled together or explicitly not": EXPLICITLY NOT one leaf, but ONE HOST. This leg goes inside MEMORY-ARCH on the .26 precedent and MAY NOT MINT A TWELFTH DOCTRINE; it runs AFTER LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3, whose by-product is the per-part change harness this leg attaches to, so what remains genuinely this leaf's is the two things -2.3 cannot answer: whether crossing the threshold should FAIL, and the exemption that lets the repairing commit through — which the doctrine already writes as "ordinary appends stop unless the same change performs the declared rollover", the deadlock being that sentence's second clause left unimplemented.`
  Verification: `Completed through .10a–.10c. MEMORY-ARCH checks the declared rollover reserve at commit and at a clean tip. A same-change reciprocal seal reaches the independent link and containment checks. The already sealed predecessor was preserved.`
  Commit: `UNGATED-PRACTICE-AUDIT.10c — verify both rollover comparison routes`

- ID: `UNGATED-PRACTICE-AUDIT.10a`
  Status: `done`
  Goal: `Recheck actual rollover pressure and specify a comparison that admits the rollover transaction.`
  Acceptance: `Measure the current task collection with its own pressure probe. Identify the former live case and its status. Name the comparison basis, scope, and evidence required for a same-change rollover.`
  Verification: `At 4be067c3, task_part_pressure_probe.py --json reports 118 parts, five sealed parts, and zero rollover-required parts. The former live predecessor is now sealed at 585471 B with 257 B below the unchanged 585728 B ceiling. The smallest measured forward capacity is 152295 B over a 17061 B quantum, about 8.93 transactions. The existing part_change_gate.py runs under MEMORY-ARCH and supplies the index and tip pairs. Its current assertion checks date-field growth. Use its same comparison basis and the before-revision per-part quantum for the new assertion.`
  Commit: `UNGATED-PRACTICE-AUDIT.10a — define the rollover capacity comparison`

- ID: `UNGATED-PRACTICE-AUDIT.10b`
  Status: `done`
  Goal: `Check proposed growth against the declared rollover threshold under MEMORY-ARCH.`
  Acceptance: `Reuse part_change_gate.py's comparison and the task pressure probe's policy. For a growing existing unsealed part with a measured quantum, require rollover when its proposed remaining capacity is below the declared transaction threshold. Derive the quantum at the before revision so the same candidate is judged consistently in the index and at the tip. Allow a valid reciprocal predecessor and successor transition in the same change. The normal ceiling, seal, and adoption checks continue to apply. Exercise just above, exactly at, and below the threshold with a small constructed control.`
  Verification: `MEMORY-ARCH now runs the rollover comparison in part_change_gate.py next to the date-field check. The comparison reads the earlier registry and computes the declared per-part update quantum from the earlier revision. It uses the same continuation-field parser as the task index. Focused controls passed 25/25, including 17 B, 16 B and 15 B of proposed headroom for a 16 B quantum, a valid same-change reciprocal successor, missing and unrelated successors, and a reduction. The task-index controls passed 26/26, including reciprocal links.`
  Commit: `UNGATED-PRACTICE-AUDIT.10b — preserve task-part rollover capacity`

- ID: `UNGATED-PRACTICE-AUDIT.10c`
  Status: `done`
  Goal: `Verify the capacity assertion through the commit and clean-tip entry points.`
  Acceptance: `Check equivalent staged and landed comparisons, and confirm the same-change rollover reaches the existing seal checks. Record focused controls and the actual repository verdict. Leave the historical sealed part byte-identical.`
  Verification: `The staged comparison immediately before 73407860 and its clean tip both examined one changed part in 118 and returned 0 date growth and 0 rollover violations. Four constructed controls through check() exercise the automatic staged and tip routes. Both use the before revision for the registry and history, decline growth with 8 B against a 16 B quantum, and admit a reciprocal seal with the same remaining capacity. The part-change self-test passed 29/29 and the task-index control passed 26/26, including reciprocal links. git rev-parse returned the same object for the sealed historical predecessor at 73407860 and its parent. The initial .10b commit check required shorter text in the MEMORY-ARCH doctrine. The retry passed with 23,406 B and 269 lines under the existing limits.`
  Commit: `UNGATED-PRACTICE-AUDIT.10c — verify both rollover comparison routes`

- ID: `UNGATED-PRACTICE-AUDIT.11`
  Status: `done`
  Children: `.11a` (documentation checks), `.11b` (Action staging), `.11c` (regression check)
  Goal: `TWO REGISTERED DOCTRINE CHECKS WRITE TO THE BOOT VOLUME ON EVERY COMMIT AND IN CI, under a green NO-BOOT-VOLUME-REFS -- the doctrine driver breaching 0031 while running the check that owns it.`
  Acceptance: `MEASURED 2026-08-15, NOT SUSPECTED, and found while reading knowledge-map/ for LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b. Bare mktemp resolves $TMPDIR, which on this host is the OS per-user temp directory $TMPDIR names, on /dev/disk3s1s1 -- THE BOOT VOLUME -- while the repository is on /dev/disk5s1. Confirmed with df against both. THE SITES, censused over every tracked .sh/.py rather than a curated list: knowledge-map/scripts/check_knowledge_map.sh line 29 (`ids_file="$(mktemp)"; tmpmap="$(mktemp)"`) and scripts/check_evidence_citations.sh line 97 (`g_tmp="$(mktemp)"`) are BOTH registered in scripts/check_doctrines.sh, so they run in the pre-commit hook (E3) and in CI (E4) -- every commit, no exceptions; scripts/control_memory_sections.sh line 29 (`LOG="$(mktemp)"`) is the MEMORY-ARCH control; scripts/anvil_hunt_action.sh line 62 (`workdir="$(mktemp -d)"`) is the SHIPPED GitHub Action -- action.yml line 117 invokes it under `using: composite`, VERIFIED rather than assumed. STATE THAT ONE PRECISELY, because the obvious phrasing over-claims: it writes to the OS TEMP DIR RATHER THAN A REPO-DERIVED PATH, which is the CLAUDE.md section 13 breach -- that policy forbids defaulting to the OS temp locations, a user-home cache, or any other off-volume location, and its own wording is PARAPHRASED here rather than quoted because quoting it trips NO-BOOT-VOLUME-REFS -- in every consumer's CI. Whether $TMPDIR is a physically DIFFERENT VOLUME on someone else's runner is unknowable from this clone and is usually false on a GitHub-hosted one, so the claim is the POLICY one and not a physics one. The distinction matters for the repair: the fix is a repo-derived path either way, but the severity argument may not lean on a volume boundary nobody here can observe. THE WORST OF THEM IS THE FIRST: check_knowledge_map.sh regenerates the ENTIRE 568,414 B map onto the boot volume to diff it. TWO SITES ARE ALREADY COMPLIANT AND THEY ARE THE REPAIR PATTERN, not a design question: scripts/collection_bound_operation_probe.py passes `dir=os.path.join(ROOT, ".cache")` to NamedTemporaryFile, and scripts/negative_control.sh templates its mktemp under $BACKUP_DIR. So the fix is `mktemp -p`/`--tmpdir`-equivalent under .cache/ -- and note the PORTABILITY trap the bundle imposes: knowledge-map/ is a project-agnostic bundle written for POSIX sh + BSD/GNU awk, BSD mktemp has no -p, so the portable form is `mktemp "$ROOT/.cache/km.XXXXXX"` with the directory created first, and the bundle's own docs must not acquire a GNU dependency. WHY THIS IS THIS TREE'S SUBJECT AND NOT A NEW ONE: it is 0031 practice that no gate can see, which is this tree's whole question -- but it is a DIFFERENT subject from .9's. .9 owns AGENT-CHOSEN scratch, an untracked event with no repository trace, escalated to a harness hook. This is TRACKED SOURCE calling a command that resolves off-volume at RUNTIME, so it leaves a permanent trace in a file a pre-commit check already reads -- which means unlike .9 it IS gateable, and 0054 (d)'s structural decline does NOT apply. WHY THE EXISTING GATE IS GREEN AND WHY THAT IS NOT ITS FAULT: check_no_boot_volume_refs.sh matches literal absolute-path SHAPES in tracked files, and `mktemp` is a command whose target exists only at runtime -- so the doctrine is doing exactly what it was scoped to do while the breach walks past it. This is the DOCTRINE_ENFORCEMENT.md section 9 vacuity pattern reached through the SUBJECT rather than through the predicate. WHAT IT OWES: (1) repair all four sites on the compliant precedent, portable form for the bundle; (2) decide whether check_no_boot_volume_refs.sh gains a leg for `mktemp` WITHOUT an on-volume target -- and if so, prove it does not cry wolf on the two already-compliant call sites, which is the whole test; (3) a control that FIRES on a bare mktemp and stays SILENT on both compliant forms; (4) state the honest limit -- a lexical leg catches `mktemp`, not every off-volume write a script could make, and TMPDIR is an environment fact the repository cannot read. A DATUM THIS REGISTRATION EARNED THREE TIMES IN ONE SESSION, and the count is the point rather than the anecdote: the third firing came from QUOTING CLAUDE.md section 13's own wording verbatim, because a policy that forbids a path shape necessarily NAMES that shape -- so the gate blocked a faithful citation of the rule it enforces. The repair was to paraphrase; the DESIGN CONSEQUENCE is that a leg over tracked CALLS must not inherit this property, or every future acceptance describing the defect trips it. A DATUM THIS REGISTRATION EARNED FOR THE SECOND TIME, and the recurrence is the point: the first draft of THIS acceptance quoted the offending absolute path verbatim and NO-BOOT-VOLUME-REFS blocked the commit for it -- exactly as .9's registration records happening to .9. The gate fires on the tracked DESCRIPTION of the breach while staying structurally blind to the breach itself, now twice in the same tree on two different subjects. The repair was to reword, never to widen ALLOW_RE, and that asymmetry LOCATES THE BOUNDARY this leaf has to respect: the doctrine owns tracked absolute-path REFERENCES, and what is missing is a leg over a tracked CALL that resolves off-volume at runtime -- two subjects, not one job done twice. IT MAY NOT widen check_no_boot_volume_refs.sh's ALLOW_RE to make anything pass, may not touch .9's subject, and may not claim 0031 is now fully gated. VERIFY WITH: the census re-runnable and floored, all four sites repaired and PROVED on-volume by re-running each script and observing where it writes, check_doctrines all 11 PASS, and the KNOWLEDGE-MAP derive-and-diff still green -- it is one of the repaired sites.`
  Verification: `Completed through .11a–.11c. The knowledge-map and memory checks use private checkout-local directories. The evidence check streams its digest. The Action stages releases inside the workspace. The staged-shell regression check covers both previously observed implicit forms and runs under NO-BOOT-VOLUME-REFS.`
  Commit: `UNGATED-PRACTICE-AUDIT.11c — check implicit shell scratch paths`

- ID: `UNGATED-PRACTICE-AUDIT.11a`
  Status: `done`
  Goal: `Keep the knowledge-map, evidence and memory-control operations inside the checkout with independent run state.`
  Acceptance: `Verify the current call sites. Preserve the evidence digest while removing its temporary file. Give the memory control a private checkout-local directory. Reproduce the knowledge-map race where a second run removes the first run's shared workspace, then give each run its own checkout-local directory. Check existing focused controls and both overlapping runs.`
  Verification: `At 6038427b, the knowledge-map check used a checkout-local but shared .cache/km-verify directory. A generator pause let a second check finish before the first resumed. Baseline exits were 1 and 0, with the first reporting a missing ids file. The candidate uses separate .cache/scratch/km-verify.* directories. With the same overlap both real runs passed, reading 341 shards and 241 fact IDs, and both directories were removed. The tracked control_knowledge_map_shards.sh adds this interleaving and passed 16/16. control_memory_sections.sh passed 25/25 with one private checkout-local directory. check_evidence_citations.sh streamed the digest and accepted the existing 72 pinned entries and 7 records. Bash syntax checks passed.`
  Commit: `UNGATED-PRACTICE-AUDIT.11a — isolate documentation check scratch`

- ID: `UNGATED-PRACTICE-AUDIT.11b`
  Status: `done`
  Goal: `Put Action release staging in the workflow checkout and clean it when the run ends.`
  Acceptance: `Preserve the provided-binary and release-download paths. Resolve the scratch parent from the GitHub workspace or checkout root. Ignore generated output at the default bundle path in ANVIL's checkout. Verify release staging, cleanup, and the supplied-binary branch using local substitutes for the release archive and executable.`
  Verification: `A local curl substitute recorded the archive destination and copied a fixture package with a minimal executable. The baseline at 08026d04 used an explicitly set alternate checkout-local TMPDIR and left the package there. Five candidate cases passed: a workspace path containing spaces, an absolute invocation from another directory with no workspace environment, zip extraction, a download failure that retained exit 22 and cleaned the stage, and an explicit binary that did not call curl. All four successful candidate routes checked the report and step outputs. The archive formats were exercised on this Mac with local fixtures. git check-ignore resolves the default generated report to the new ignore rule. Bash syntax passed.`
  Commit: `UNGATED-PRACTICE-AUDIT.11b — keep Action staging in the checkout`

- ID: `UNGATED-PRACTICE-AUDIT.11c`
  Status: `done`
  Goal: `Check against accidental reintroduction of shell temporary creation without an explicit destination.`
  Acceptance: `Decide a bounded check based on the actual current census. Verify the supported bare forms and representative checkout-local forms. State the syntax boundary and record any remaining candidates independently of confirmed violations.`
  Verification: `All 13 current shell mktemp invocations have explicit templates. The broad diagnostic still lists 27 candidates and zero in a registered check. That diagnostic class includes resolved variables and test strings. NO-BOOT-VOLUME-REFS now checks indexed .sh files for the exact single-line default substitutions and their whitespace variants. Explicit templates, ordinary quoted literals, escapes and comments pass. The focused self-test passed 23/23, and the real index is clean. For the index entry-point control, a local Git shim returned the old Action blob at 08026d04 for git show :scripts/anvil_hunt_action.sh while leaving the worktree and index unchanged. The script and doctrine both returned 1 and reported the original line 62. A failed Git search returned 2 in the script. The check is lexical and keeps computed, multiline and other destination forms outside its claim.`
  Commit: `UNGATED-PRACTICE-AUDIT.11c — check implicit shell scratch paths`

### Registered `2026-08-18` — the repository's own `.git` points at another clone's checkouts, off-volume

- ID: `UNGATED-PRACTICE-AUDIT.12`
  Status: `done`
  Goal: `This repository's .git/worktrees/ registers TWO worktrees whose paths are on the BOOT VOLUME and whose admin directories belong to a DIFFERENT clone of anvil — so `git worktree list` here reports two checkouts this repository does not administer, and no gate can see it because .git is untracked by construction.`
  Acceptance: `MEASURED 2026-08-18, NOT SUSPECTED, and found while cleaning up a worktree LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.44 had created for a re-derivation. THE FACTS, EACH FROM A NAMED COMMAND. (1) git worktree list from /Volumes/SSD/Documents/github/anvil reports three entries: this repository at main, plus .claude/worktrees/distracted-sutherland-0ac170 and .claude/worktrees/silly-tu-db6046 under /Users/richarddje/Documents/github/anvil/. (2) THOSE ARE ON A DIFFERENT VOLUME: df reports /dev/disk5s1 mounted at /Volumes/SSD for the repository and /dev/disk3s1s1 mounted at / for the worktree paths, and a stat of both .claude/worktrees directories gives st_dev 16777240 vs 16777232 with different inodes, so they are DIFFERENT OBJECTS and not a symlinked view of one — the check worth running first, because the obvious reading is that the user home is redirected onto the SSD and it is not. (3) THE REGISTRATION IS CROSSED, WHICH IS THE ACTUAL DEFECT AND IS SHARPER THAN THE LOCALITY BREACH: .git/worktrees/<name>/gitdir in THIS repository points at /Users/.../.claude/worktrees/<name>/.git, while that file reads `gitdir: /Users/richarddje/Documents/github/anvil/.git/worktrees/<name>` — the BOOT-VOLUME clone's admin directory. So the two repositories disagree about who administers those checkouts, and a git worktree operation run from here could act on a checkout another clone owns. (4) A SECOND FULL CLONE EXISTS: /Users/richarddje/Documents/github/anvil has its own .git and git -C ... rev-parse --show-toplevel returns itself. (5) NOTHING IS AT RISK OF LOSS TODAY and that is measured rather than assumed: both checkouts are CLEAN (git status --porcelain returns 0 lines in each), and both HEADs resolve in THIS repository's object database (git cat-file -t on 8836522 and 2945bdb both return `commit`), so no unique object lives only off-volume. 11 MB of checked-out files do. (6) git worktree prune DOES NOT REMOVE THEM, run and observed: prune drops registrations whose path is gone, and these paths exist. WHY NO GATE SEES IT: NO-BOOT-VOLUME-REFS scans TRACKED files for absolute boot-volume paths, and .git/ is untracked by construction — it cannot be tracked — so this is the tree's own class rather than a miss by that check. IT MAY NOT delete either worktree, either registration, or the second clone: those are outward-facing and destructive, the second clone may be deliberate, and 0031's copy/verify/use/delete sequence is the owner's to authorize. WHAT THIS LEAF OWES: a ruling on whether a stale cross-clone worktree registration should be detectable at all, and if so by what — a check over `git worktree list --porcelain` is available and would be the first registered check to read git PLUMBING rather than the tree, so weigh it against DOCTRINE_ENFORCEMENT.md section 4(4)'s reads-the-repository-and-git contract before minting one. VERIFY AT THE RESULT: the ruling recorded with its rejected alternatives; if a check lands, PROVED by constructing a stale registration and watching it fire, and by proving it stays silent on a legitimate same-volume worktree (0047); and bash scripts/check_doctrines.sh all PASS.`
  Verification: `DONE 2026-08-18 — ANSWERED BY THE OWNER, AND THE RULING IS TO DECLINE A CHECK. FIRST, A CORRECTION THAT WEAKENS THIS LEAF AND IT IS MINE: HALF OF IT WAS ALREADY SETTLED IN LAYER C AND I DID NOT FIND IT. decisions/0041 (c) records, owner-set: `~/Documents/github is owner-owned. It holds the pre-move checkouts. No agent deletes or migrates it; the owner removes it themselves. It is EXCLUDED FROM EVERY AUDIT.` So the existence of a second clone under that path was not a finding at all -- it was a recorded, owner-owned, audit-excluded fact, and surfacing it as news is the failure 0041 (e) names. The registration commit a3c22ad states it as new; that landed text is not rewritten (0056) and this correction sits beside it. WHAT SURVIVES IS THE NARROWER HALF, and it survives because 0041 (c) excludes a DIRECTORY and not this repository's own .git: the crossed worktree registrations live in /Volumes/SSD/.../anvil/.git/worktrees/, on the repository volume, inside the audited tree, and they point OUT into the owner-owned one. That half was genuinely unobserved and is what the ruling below disposes of. THE DELEGATION IS ALSO NOT NEW: the owner's `you should decide by yourself ... keep it sota and signoff` restates 0041 (b) verbatim in substance, so no layer-C record is added for it -- a second copy of a standing directive is what 0033 classifies and 0041 section 3 forbids. The `in a few days` schedule is deliberately NOT recorded in layer C either: it is transient and 0041 (c) already says the owner removes it themselves. OWNER DIRECTIVE, 2026-08-18, verbatim: `all my git project were moved from the boot volume to the SSD volume. in a few days I will delete the git repository currently on the boot volume`. So the second clone is not an unknown and not a policy breach in progress -- it is COMPLETED MIGRATION RESIDUE with a scheduled deletion, which is 0031 being executed rather than violated. That answers the leaf's factual half outright and collapses its open half, so the ruling is a DECLINE and it is measured rather than asserted. (1) PRUNE IS SUFFICIENT AND THAT IS A CONSTRUCTED CONTROL, NOT AN EXPECTATION: a throwaway on-volume worktree was registered, its directory deleted, and `git worktree prune` removed the registration -- while leaving BOTH boot-volume registrations untouched, because their paths still exist. So after the owner deletes that clone, one `git worktree prune` here clears both, and nothing else is owed. (2) THE ENTRIES ARE INERT FOR EVERY GATED PATH, measured: `grep -rl 'git worktree'` over scripts/, .githooks/ and .github/ returns ZERO files, so no registered check, no pre-commit hook and no CI step can act on them. (3) A CHECK IS DECLINED ON THE MEASUREMENT, which is 0075's and -3.42's shape rather than a shrug. A predicate over `git worktree list --porcelain` is available and would be the first registered check to read git PLUMBING about paths OUTSIDE the repository; its population is ONE, TRANSIENT and already owner-scheduled for removal, so it would fire once on a condition being resolved and never again. 0047's discipline cuts against it: a check that can only fire on a disappearing condition manufactures coverage rather than earning it. (4) THE HONEST RESIDUE, STATED RATHER THAN LEFT: until someone runs prune, `git worktree list` in this repository keeps reporting two entries it does not administer. That is cosmetic, it touches nothing gated, and adding hook machinery for a transient would be the over-engineering this tree exists to avoid. A future session that sees two phantom worktrees should run `git worktree prune` and expect them to vanish -- which is exactly what the control above proves. CHECKS: a rung-R1 constructed worktree register/delete/prune control on the repository volume; `git worktree list` before and after; `grep -rl 'git worktree'` over the three gated directories; `bash scripts/check_doctrines.sh` all 12 PASS. NOTHING WAS DELETED BY THIS LEAF -- not a worktree, not a registration, not the clone.`
  Commit: `UNGATED-PRACTICE-AUDIT.12 — the clone is migration residue, and prune is the whole treatment`

- ID: `UNGATED-PRACTICE-AUDIT.13`
  Status: `done`
  Goal: `The PreToolUse pipe guard's head list was fixed at .4 and the repository kept minting verdict-carrying scripts, so the guard became bypassable by WRAPPING the very head it blocks.`
  Acceptance: `MEASURED 2026-08-31, NOT SUSPECTED, and demonstrated live rather than reasoned about. Of the nine tracked scripts/*.sh that print the <name>: EXIT verdict line, exactly ONE (ram_guard.sh) was a head. The consequence is not cosmetic: scripts/hygiene.sh --with-tests runs cargo +<pin> test at line 243, so the hook BLOCKED the bare cargo invocation and ALLOWED the wrapper around it. Fix the head set, keep the two exemptions NAMED rather than implied, and add the join that had no subject -- a derivation over the verdict-line convention -- so the next carrier cannot land unguarded. Prove the widening load-bearing against the git-derived baseline the probe already supports.`
  Verification: `DONE 2026-08-31, found by committing a stray piped scripts/commit_slice.sh and then asking why the guard had not fired. THE MEASUREMENT CAME FIRST AND IT CORRECTED THE FINDING TWICE. The first framing was that commit_slice.sh should be a head; the probe already asserts it as a MUST-ALLOW row, so .4 RULED it and the ruling still holds -- the message-destruction fault is structurally impossible through that script (it clears the brief itself, only on a landed commit), its EXIT line carries the status, and its transcript is the doctrine driver, which is cheap and idempotent. That exemption is NOT reversed here and is now asserted as a row so reversing it would be a visible act. THE REAL DEFECT IS THE ONE .4 COULD NOT HAVE SEEN: four verdict carriers were minted after it -- hygiene.sh, book_gate.sh, ci_verdict.sh, pin_freshness.sh -- and none was a head. Derived by extracting VERIFY_HEAD from the hook itself and testing every invocation COMMIT.md mandates by name against it: 5 of 5 NOT HEAD. THE SHARP CASE: hygiene.sh --with-tests runs cargo test, so the guard was bypassable by wrapping, and that was demonstrated live before the fix (cargo test piped BLOCK, the wrapper piped allow). THE REPAIR ADDS FAMILIES WHERE A FAMILY IS RIGHT: control_* and measure_* are added as prefixes rather than members, because in this repository those two prefixes name negative controls and measurement instruments whose entire output IS the evidence, and a family cannot fall out of date the way .4's member list did. THE PART THAT MAKES IT DURABLE IS THE DERIVATION ROW: the probe now greps every scripts/*.sh for the verdict-line convention and requires each to be a head or one of two NAMED exemptions, with a floor at 6 carriers so a broken grep is loud rather than comfortable. That join had no subject, which is exactly why four carriers landed unguarded. NEGATIVE CONTROL, rung R1 and git-derived so it has no match step: BLOCK_HOOK pointed at git show HEAD:<hook> turns the 14 new BLOCK rows RED and leaves every MUST-ALLOW row green, so the widening is load-bearing AND introduces no cry-wolf. Probe 34 -> 56 rows, 0 failed. NO src/ CHANGE.`
  Commit: `this UNGATED-PRACTICE-AUDIT.13 commit`

- ID: `UNGATED-PRACTICE-AUDIT.14`
  Status: `done`
  Children: `.14a` (shell quoting and operators), `.14b` (here-document bodies), `.14c` (logging option recognition)
  Goal: `Stop the pipe hook reading a vertical bar inside a quoted pattern as a shell pipe.`
  Acceptance: `Measured 2026-11-06: scripts/hooks/block_status_destroying_pipe.sh blocked a command whose only vertical bar was inside the single-quoted perl pattern passed to scripts/negative_control.sh probe, and inside a heredoc body. Its message says what to do when this happens, and writing the file another way worked, so it cost time and hid nothing. Teach it quoted strings and heredocs if that can be done without missing a real pipe, proved by a case table with both shapes, or record why it stays strict.`
  Verification: `Completed through .14a–.14c. The hook recognizes actual shell pipes and surrounding commands, preserves literal here-document bodies, and applies its log exception to the wrapper option. All 86 current controls pass.`
  Commit: `UNGATED-PRACTICE-AUDIT.14c — verify the wrapper's log option`

- ID: `UNGATED-PRACTICE-AUDIT.14a`
  Status: `done`
  Goal: `Distinguish shell operators from quoted or escaped arguments in the existing pipeline check.`
  Acceptance: `Use the shared quote scanner. Keep the existing command-head contract and positive controls. Admit a literal quoted or escaped pipe, checked output redirection, and comments. Recognize actual pipelines after quoted separators and combined-stream pipelines. Check each segment after an earlier logged pipeline. Record the original tool-input outcomes and the focused controls.`
  Verification: `Baseline at 6b5bf8d4 rejected quoted alternation and missed a real pipe after a quoted separator, a combined-stream pipe, and a checked pipeline after a logged one. The candidate uses the shared quote and comment scanner before separating command segments. The existing head list and logged exception remain. All 66 controls pass; the 56 previous rows still pass and nine of ten new rows distinguish the historical hook. The reported literal here-document still needs .14b. The probe sends JSON metadata to the hook and does not execute the command strings.`
  Commit: `UNGATED-PRACTICE-AUDIT.14a — distinguish shell pipes from literal text`

- ID: `UNGATED-PRACTICE-AUDIT.14b`
  Status: `done`
  Goal: `Recognize complete here-document bodies without affecting pipelines outside them.`
  Acceptance: `Exercise the reported literal body and verify commands on the opener and after the terminator. Keep ambiguous input behavior documented. Scope the accepted delimiter syntax explicitly.`
  Verification: `The pipeline helper skips complete here-documents with simple identifier delimiters, with or without quotes, and supports tab stripping and consecutive bodies. For an unquoted delimiter the body is skipped only in the absence of expansion or continuation markers. Unsupported or incomplete forms retain line-based checks. The expanded hook probe passed 78/78. The 700e3011 baseline passed 73/78 and rejected the five new supported body cases. Both versions blocked the real pipe on an opener, the real pipe after a terminator, the here-string and arithmetic cases, the incomplete body, an expanding body, and a real pipeline after an opener-shaped multiline literal.`
  Commit: `UNGATED-PRACTICE-AUDIT.14b — recognize literal here-document bodies`

- ID: `UNGATED-PRACTICE-AUDIT.14c`
  Status: `done`
  Goal: `Apply the logged-pipeline exception only when ram_guard receives a log file option.`
  Acceptance: `Use ram_guard.sh's public argument contract. Verify a real --log FILE before the command delimiter, its absence when --log is passed after the delimiter, and rejection of unsupported or missing option values.`
  Verification: `The pipeline helper now examines only its first command. The RAM wrapper's exception requires the ordinary two-token --log FILE option before the -- COMMAND boundary. It accepts a quoted flag and filename and declines empty or redirected paths, unsupported equals syntax, a flag consumed as another option value, and flag-shaped text in the wrapped command or next pipeline stage. The hook passed 86/86 probes, including all 78 previous cases. The d4115b53 baseline failed all eight new rows with the same JSON inputs. The probe does not run the commands.`
  Commit: `UNGATED-PRACTICE-AUDIT.14c — verify the wrapper's log option`

- ID: `UNGATED-PRACTICE-AUDIT.9a`
  Status: `done`
  Goal: `Measure the volume boundary and split the work by Claude Code tool input.`
  Acceptance: `Use the existing project settings and documented hook events. Compare filesystem devices without creating anything outside the project. Separate direct file inputs from Bash command strings and identify which events belong to the agent.`
  Verification: `Read .claude/settings.json and the Claude Code hooks reference. The existing matcher handles Bash for pipe status. PreToolUse runs on requested tool calls and supplies an absolute tool_input.file_path for Write and Edit, or a command string for Bash. A read-only filesystem stat showed the checkout and .cache/scratch share st_dev and the runtime scratch directory named by TMPDIR differs. Use actual destination device identity, including the nearest existing parent for new files. Cover Write and Edit first, then explicit literal Bash output destinations. Harness runtime files created outside tool calls remain outside this check.`
  Commit: `UNGATED-PRACTICE-AUDIT.9a — scope the scratch destination hook`

- ID: `UNGATED-PRACTICE-AUDIT.9b`
  Status: `done`
  Goal: `Check the volume of explicit Write and Edit destinations.`
  Acceptance: `Register a repository-local handler for Claude Code Write and Edit. Return 2 with the repository scratch alternative when a destination resolves on another device. Verify actual on-volume and different-device paths using JSON input only. Read and runtime event cases remain silent, and the fixture does not write outside the checkout. Compare candidate settings against the Git baseline.`
  Verification: `python3 scripts/hooks/probe_tool_write_volume.py passed all six protocol cases with the current runtime scratch as the alternate device. The test read the baseline settings at 73341f88 and confirmed that neither Write nor Edit had a handler there. The candidate invokes the same handler for both. The two different-device requests exit 2 with the scratch destination. The two same-device requests, Read, and a runtime event exit 0 silently. Git porcelain stayed unchanged around the probe. No external files were written.`
  Commit: `UNGATED-PRACTICE-AUDIT.9b — check direct file destinations`

- ID: `UNGATED-PRACTICE-AUDIT.9c`
  Status: `done`
  Goal: `Apply the same volume check to static Bash output destinations.`
  Acceptance: `Recognize the literal file destinations in the shell redirect cases that motivated .9. Distinguish redirect syntax from quoted text, input-only redirects, standard stream duplication and ordinary output sinks. Keep handling limited to destinations the hook can resolve without evaluating the command. Verify a small table of allow and block cases through the real handler.`
  Verification: `Bash now routes to the same device check. The shell reader reuses the repository's quote scanner and accepts literal absolute destinations in single-line output redirections. It leaves input redirects, quoted text, comments, here-documents, test comparisons, descriptor duplication, and the ordinary sink alone. It does not evaluate shell text. The focused probe passed 17 cases, with unchanged Git porcelain around the run. The separate pipe-hook probe passed all 56 cases.`
  Commit: `UNGATED-PRACTICE-AUDIT.9c — check literal shell output destinations`

- ID: `UNGATED-PRACTICE-AUDIT.9d`
  Status: `done`
  Goal: `Verify the combined Claude Code routes and close the scratch destination task.`
  Acceptance: `Run the tracked case table against the actual settings and callback. Compare with the pre-change Git settings and verify the checkout stays clean. Distinguish validated hook protocol cases from observations in a running Claude Code session. Record the supported scope in the book and close the parent.`
  Verification: `The tracked probe now executes every matching configured callback with the documented JSON input. All 18 cases passed on the two actual filesystem devices. Baseline settings at 73341f88 allowed six cases the candidate declines. The independent original pipe check still passes all 56 cases. python3 -B scripts/hooks/probe_tool_write_volume.py --live ran Claude Code 2.1.335 with a loopback response fixture, isolated settings, and checkout-local scratch storage. Claude Code recorded exit 0 from this callback for Write, Edit, and Bash. Both resulting local files contained the expected bytes. The live run writes only on the checkout device. Git porcelain stayed unchanged around both probes.`
  Commit: `UNGATED-PRACTICE-AUDIT.9d — verify the scratch destination routes`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `UNGATED-PRACTICE-AUDIT.13` | `done` | **The pipe guard was bypassable by WRAPPING the head it blocks, and the wrapper is a command `COMMIT.md` mandates.** Of the **9** tracked `scripts/*.sh` carrying the `<name>: EXIT` verdict line, **1** was a head; `scripts/hygiene.sh --with-tests` runs `cargo test`, so the bare form blocked and the wrapper did not. `.4`'s `commit_slice.sh` exemption is **re-asserted, not reversed** — that ruling still holds. The durable half is the **derivation row**: every carrier must be a head or a named exemption, floored, so the next one cannot land unguarded. Probe **34 → 56**, baseline-controlled RED on all 14 new rows. |
| — | `UNGATED-PRACTICE-AUDIT.12` | `done` | **Half of it was already settled at [`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(c) — `~/Documents/github` is owner-owned and *excluded from every audit* — and I did not find it.** What survives is the crossed registration inside **this** repo's `.git`, on the SSD side. A check is **declined on the measurement** — population **one**, transient, and **0** tracked scripts call `git worktree`, so the entries are inert for every gated path. A constructed control proves `prune` clears a registration once its directory is gone, so one `prune` after the owner's deletion is the whole treatment. |
| — | ~~**none — the tree was `done`**~~ | superseded by `.9` | Closed `2026-08-08`; **re-opened `2026-08-11`** on `.7`'s own trigger. The closure sentence below stays as written — it was true of leaves `.1`–`.8`, and `.7` deliberately left a condition under which more work becomes owed. Every registered leaf (`.1`–`.8`) is complete and the tree's original question is answered: **the rule does not hold as stated and survives refined** (`.1`), all four candidates are decided (`.2` ⇒ [`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md)), and every treatment is executed (`.3`, `.4`, `.6`, `.7`, `.8`) with the routed class measured (`.5` ⇒ [`0055`](../decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md)). Two *Open Questions* stay open **by design** — they are standing questions for whichever future leaf meets their trigger, not unfinished work here, and `NEGATIVE-CONTROL-HARNESS` closed the same way. Next work is chosen by `docs/TASK_TREE.md`'s §PNT Selection Rules — the **first `active` row**, not a queue written here (`0051`). |
| — | `UNGATED-PRACTICE-AUDIT.8` | `done` | **The twelve citations retired underneath them are self-describing, and the ruling came before the edit.** [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md): a landed record's **pointer** may be repaired in place, additively and non-silently; its **claims** may not — resting on a precedent **re-derived from git**, `0030`'s own `evidence:`/`reverify:` having been amended in place at `45cb334` with the amendment named inside the field. Two shapes: the 7 `CHANGES.md` citations point at the retention **contract** without copying its locator; the 5 retired checks get an **inline locator** and **no descriptor was manufactured**. The class is **earned by an oracle** (`git cat-file -e`), controlled 9/9, and **rows G and H are the load-bearing ones**. `UNEXPLAINED` **5 → 0**; ARCHIVED self-describing **0 of 7 → 7 of 7**. The repair **inflated its own measurement first** (`ARCHIVED` 7 → 10) and the fix removed the cause, not the number. |
| — | `UNGATED-PRACTICE-AUDIT.5` | `done` | **Measured at [`0055`](../decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md), and the denominator it was handed was taken over the wrong universe.** `0054` §(e)'s **22 of 80** is **52 of 133** — the Knowledge Map scans `docs/decisions` too — and that record's own `reverify:` leg reproduced the error faithfully, because **a leg re-runs the author's extractor and inherits its blind spot**. Leg 1: **23 of 727** cited paths unresolved, **18 of them correct by design**; a resolution gate declined at a measured **95 %** cry-wolf. Leg 3's semantic predicate was built and **refuted by its own control** — it *passes* the known-wrong card. One genuine miss repaired; the other 12 registered as `.8`. |
| — | `UNGATED-PRACTICE-AUDIT.7` | `done` | **The on-volume scratch default is in the read path — `0 of 10` became `8 of 10`, and the two exclusions are rulings.** All six bootstrap pointers (bodies re-proved byte-identical), `SESSION_BOOTSTRAP.md`, `TOOLBOX.md` §8; `MEMORY.md` and `README.md` excluded because layer A and the landing page are governed by doctrines a standing operational default would breach. `0031` is **pointed at, never restated**. The E1 ceiling and the reversal trigger (**a second occurrence**) are written into the bootstrap, not left to judgement. `reverify_0054.sh` leg 3 rebuilt and controlled **three ways** — the second attempt read `9` because layer A quoted the leaf's own `next_action`, and the silent control then had to be **inverted** for the same reason (`negative_control.sh` exit `9`, its stale-control catch, firing inside the leaf that wrote it). |
| — | `UNGATED-PRACTICE-AUDIT.6` | `done` | **The tree's one eroding candidate is treated — by repairing the specification, not by watching it.** `COMMIT.md` item 2 now names the fields its host defines (`Verification:` + the Verification Log + the Commit Log) instead of `CHANGES.md`'s four inherited headings, and records *why* they are gone where a reader would otherwise re-add them. **The obligation is untouched** (`0054` non-license 2). `.1`'s denominator re-derived before **and** after: **12 items / 4 sub-boxes / 20 obligations**, unchanged. The instrument's own leg 1 was asserting a live requirement this leaf had just made false, and was repaired in place. |
| — | `UNGATED-PRACTICE-AUDIT.4` | `done` | **Treated, and the card it was opened to act on turned out to be WRONG.** `&&` is the *safe* form; `;`, an unconditional next command, and a **piped** commit are what destroy an unlanded message — so the `&&` half was never independent, it is the piped half's consequence. `scripts/commit_slice.sh` (R1) + the `git commit`/`git push` heads (R2). 13/13 + 34/34, baseline-controlled. |
| — | `UNGATED-PRACTICE-AUDIT.3` | `done` | **Treated, not recorded again.** Third occurrence of the `cmd \| tail` fault forced R1: `ram_guard` now prints `EXIT <n>` last and gained `--log`; a `PreToolUse` hook blocks the residue. 20/20 probes correct. |
| — | `UNGATED-PRACTICE-AUDIT.2` | `done` | **Four verdicts, recorded at [`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md): one repair (`.6`), one recorded acceptance, one repair-plus-accepted-residue (`.7`), one routed to `.5`.** Its first act was to **re-derive `.1`'s denominator** — five of twenty obligations no longer exist as stated while the count held — and that changed a verdict. The freshness gate was **built three times before being declined**: v1 `0`, v2 `3 + 26` (both classes false), v3 `0 of 211`, control-proved. |
| — | `UNGATED-PRACTICE-AUDIT.1` | `done` | Measured `2026-08-02`. The rule failed as stated and was refined; see Findings. |

## Decisions

- `2026-12-07` (`.10a`): A normal append must leave the declared rollover reserve.
  Judge its proposed size against the before revision's policy and update quantum.
  A reduction can proceed, and an append that closes the predecessor and establishes
  its reciprocal successor in one change uses the rollover route. The existing checks
  still judge the ceiling and the validity of that transition. The report remains a
  way to inspect all parts, including untouched parts with no proposed update.
- `2026-12-07` (`.9a`): Use filesystem device identity for the destination.
  The hook examines requests that Claude makes through tools. It has no role
  in creating the harness's session files. Direct file operations and shell
  redirects share the volume decision and have different input formats.
  [Claude Code hooks reference](https://code.claude.com/docs/en/hooks#pretooluse-input)

  To recheck the device boundary from the checkout root, run the following.
  The second line of output depends on the invoking harness and host.

  ```bash
  python3 - <<'PY'
  import os
  from pathlib import Path

  checkout = Path.cwd()
  device = checkout.stat().st_dev
  runtime = os.environ.get('TMPDIR')
  print('checkout and scratch share device:', device == (checkout / '.cache/scratch').stat().st_dev)
  print('runtime scratch device differs:', bool(runtime) and device != Path(runtime).stat().st_dev)
  PY
  ```

- `2026-08-01` (registration): **Registered rather than left as prose.** The rule is recorded in
  `DEVELOPMENT_NOTES.md` and decision `0047`, but a *prediction* recorded only as narrative is never
  tested — and the standing directive is that a finding is handled only when a tree owns it.
  Registered at a clean tree boundary, immediately after `NEGATIVE-CONTROL-HARNESS` closed, per the
  pivot rule.
- `2026-08-01` (registration): **Framed as a hypothesis under test, not a defect to repair.** No
  erosion has been measured. Framing it as a known problem would pre-load `.1` toward finding one,
  which is exactly how a confident wrong answer gets manufactured.
- `2026-08-02` (`.1`): **`COMMIT.md`'s checklist chosen as the denominator over `TOOLBOX.md` Part 2.**
  Part 2 declares itself a mirror of the same set, so using both measures one thing twice; and every
  Part-2 box already cites a named oracle, so its membership rule pre-selects the gate-observed half.
  A source whose selection criterion *is* the variable under test cannot measure that variable.
- `2026-08-02` (`.1`): **The `§10`-complement source is reported as not derivable rather than
  approximated.** A complement needs a universe; the universe here is the unenumerated set the tree
  was opened about. Approximating it would have manufactured the denominator.
- `2026-08-02` (`.1`): **Five obligations are reported unmeasured rather than proxied.** Their
  predicate (*"if the slice changed X"*) is not recorded anywhere in the repo, so a co-update-rate
  proxy would measure frequency and be reported as compliance. An unmeasured cell is honest; a
  confident wrong one is the failure mode this tree exists to avoid.
- `2026-08-08` (`.2`): **The denominator is re-derived before it is decided about, not assumed.**
  `.1` measured at `1dedbd8`; `0051`, `0053` and `.4` then rewrote the document it derived from.
  The *count* survived (12 items, 4 sub-boxes) and the *membership* did not — five of twenty
  obligations no longer exist as stated. A stable count over a replaced set is
  `ENUMERATION-PARITY`'s vacuity failure in the time dimension, and treating `.4`'s
  shape-unchanged report as reassurance would have decided candidate 1 on a dead file.
- `2026-08-08` (`.2`): **Candidate 1 is a specification repair (R1), not a gate** —
  [`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) §(b). `0053`
  re-hosted the requirement rather than repairing it, onto a document whose template does not define
  its labels (**0 / 0 / 1 / 0** of 86). A gate here would mandate retro-fitting 86 append-only
  layer-B files, i.e. a gate whose compliant state requires an edit the workflow forbids.
- `2026-08-08` (`.2`): **Candidate 2 is a recorded acceptance, and the gate was BUILT before being
  declined.** Three successive predicates: `0` / `3 + 26` / `0 of 211`. Declining without trying is
  an opinion; two of three attempts produced a confident wrong answer, and the v2 shape would have
  failed **29 of 250 compliant commits**. The general limit — **a lexical predicate cannot
  distinguish a document's subject from a mention of its subject** — is why three of this leaf's
  four verdicts decline a mechanism.
- `2026-08-08` (`.2`): **Candidate 3 declines widening `check_no_boot_volume_refs.sh` on structural
  grounds, not cost.** Untracked scratch leaves no tree for a pre-commit check to read, and `0031`
  exempts the harness's own boot-volume runtime files — so the check could only be wrong in one of
  two directions. The R1 move is a **default path**, and the reversal trigger (a second occurrence)
  is named rather than left to judgement.
- `2026-08-08` (`.2`): **Candidate 4 is routed into `.5` rather than given its own leaf.** Same
  subject — what a card's front matter proves about the card. Recorded because the tempting shape, a
  *"the reverify must cover every claim"* check, is semantic and would gate the author's own
  self-description (`0047` candidate C).
- `2026-08-08` (`.7`): **`8 of 10` is the correct answer, not a shortfall.** `MEMORY.md` and
  `README.md` are excluded because layer A is overwrite-only under a hard byte cap (`0041`/`0050`
  moved standing directives *out* of it) and the landing page is capped by `README-GROWTH` under a
  policy that admits only objective / first-use / architecture / navigation changes. A count driven
  to 10 would breach two doctrines to make a third look tidier, and a leaf that did it would be
  optimising the measurement instead of the outcome.
- `2026-08-08` (`.7`): **The six bootstrap pointers were edited as one sentence and re-proved
  byte-identical after.** `DOCTRINE_ENFORCEMENT.md` §8 Group C requires identical bodies, and six
  separate hand-edits is precisely how that forks silently. The parity hash is the control, run after
  the edits rather than assumed from care.
- `2026-08-08` (`.7`): **An excluded surface must be UNCOUNTABLE, not merely unscored.** The rebuilt
  leg 3's first cut scored all ten and read `9` — `MEMORY.md` matched because `.6` had written this
  leaf's own `next_action` into it. Layer A's content rotates every leaf, so any count over it
  flickers with whatever work is in flight. The lesson generalises past this leg: *a measurement must
  not include a surface whose content is a description of the measurement's own task.*
- `2026-08-08` (`.6`): **A specification is repaired by naming its host's fields, not by inventing labels for it.** Item 2's replacement text uses `Verification:` / Verification Log / Commit Log — the names `docs/TASK_TREE.md`'s *Node Rules* and `docs/tasks/TEMPLATE.md` already define — so conformance is the default state of every task file rather than a retro-fit of 86 of them.
- `2026-08-08` (`.6`): **The repair records its own reason inside item 2, at the point of collision.** A reader comparing `COMMIT.md` against `0053` would otherwise see four labels deleted and no argument, and re-adding them is the cheap move. The item therefore carries the measurement (**0 / 0 / 1 / 0** of 86; ~0 % against the old host's 32 %) and the explicit statement that *what is required did not change — only where it is written*. Same shape as `BOOTSTRAP-READ-CONTRACT.4` one commit earlier, and adopted for the same reason: a ruling that lives only in a decision record is re-litigated by whoever hits the surface without it.
- `2026-08-08` (`.6`): **The four labels are written backticked in this file, never bolded, and that is load-bearing.** `0054` §(b)'s number is derived by `grep -lE '\*\*<label>[.:]' docs/tasks/*.md`, so a task file that *quotes* the labels in bold would move the very measurement this leaf's verdict rests on. Recorded because it is the `.2` lesson (*a lexical predicate cannot tell a subject from a mention of it*) arriving as a constraint on how this leaf writes itself up.
- `2026-08-08` (`.8`): **A pointer is not a claim, and the permission was earned from a precedent rather than argued.**
  [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) §(a). `MEMORY_ARCHITECTURE.md`
  §10 forbids rewriting a *fact that changed*; no fact changed here, the world under a **pointer** did.
  `0039` non-license 1 governs what a record **says** about the past, and `0038`'s dated measurement
  survives the repair numerically intact. Decisive: at `45cb334` a landed, `status: current` ADR
  (`0030`) already had its `evidence:` extended and its `reverify:` **replaced**, with the amendment
  named *inside the field* — found with `git log -p --follow`, not recalled.
- `2026-08-08` (`.8`): **No archive descriptor was manufactured for the retired checks.** A descriptor
  is a retention **contract** — an owner, a digest, and `ARCHIVE-RETRIEVAL` re-proving it every
  commit. Minting two for a pair of 60-line checks would be inventing an archive to satisfy a
  footnote *and* creating a permanent obligation. The reader needs a **route**, and git already is
  one. The `CHANGES.md` half points at the contract instead, and deliberately does **not** copy its
  locator (`0033`: a number beside the thing that owns it is one more copy of it).
- `2026-08-08` (`.8`): **The `RETIRED` class is granted by `git cat-file -e`, never by the word.** A
  class an author can confer on their own citation by asserting it is the self-authorizing check
  `0047` candidate C refuses and `DOCTRINE_ENFORCEMENT.md` §9 calls vacuous. Rows **G** (a
  real-shaped locator that does not resolve) and **H** (the bare word) are therefore the
  load-bearing controls; **F alone is satisfied by a classifier that says `RETIRED` to everything.**
- `2026-08-08` (`.8`): **The first cut inflated its own measurement, and the cause was removed rather
  than the number.** Annotating with *"retired **with `CHANGES.md`**"* took `ARCHIVED` 7 → 10: a path
  named inside a **citation list** *is* a citation, which is `0054` §(c)'s subject-versus-mention
  limit landing inside the instrument built to measure this class. Rewording to name the **decision**
  is at least as informative and adds no token. The alternative — leaving three citations
  non-self-describing and explaining the shortfall in prose — would have been optimising the
  explanation instead of the artifact, the failure `.7` named.
- `2026-08-08` (`.8`, tree): **Closed with two Open Questions deliberately open.** They are standing
  questions with named triggers (*is this tree under-gating?*; *what stops the next re-host moving a
  requirement's text without its form?*), not unfinished work — the shape `NEGATIVE-CONTROL-HARNESS`
  closed in. Leaving the tree `active` with an empty frontier would be the stale pointer this tree
  spent eight leaves measuring.
- `2026-08-02` (`.1`): **The rule is refined rather than confirmed.** Its literal form predicts no
  difference among five equally-ungated sections, and the measurement found a 50-point spread. The
  refinement (*by-product of forced work*, not *gate*) is adopted because it explains the spread, the
  five healthy unobserved practices, and the original `27`-to-`2` observation — and it demotes
  gating from *the* mechanism to *one* mechanism, which is what `0047`'s R1-over-R2 already implies.

## Open Questions

- **What is the authoritative source for "practices this project believes it follows"?**
  **Answered at `.1`:** `COMMIT.md`'s non-negotiable checklist, for the reasons in *Decisions*; the
  other two candidates are reported (8 boxes; not derivable).
- **Is "observed by a gate" binary?** **Answered at `.1`: no — measured.** Obligation 9 is watched by
  `MEMORY-ARCH`, which asserts four field *names* are present and never that their content is fresh.
  The predicted third class exists and has exactly one member in this denominator.
- **Does the rule survive its own test?** **Answered at `.1`: not as stated.** The discriminator is
  whether the output is a **by-product of forced work**, not whether a gate watches. See Findings.
- **New — does a stale specification count as erosion, and who repairs it?**
  **Answered at `.2` ([`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) §(b)): yes, and the repair is to rewrite the spec — but the premise moved first.**
  `0053` deleted the file the spec governed and **re-hosted** the requirement onto `COMMIT.md`
  item 2, so the question is no longer *"rewrite it so it can be gated"* — item 2's new host makes
  it measurably **worse** (**0 / 0 / 1 / 0** of 86 task files, against 32 % in the old host), and it
  **cannot** then be gated, because the content it requires is prose. `.6` repairs the naming; the
  oracle stays the cited commands re-running.
  **Executed at `.6` (`2026-08-08`), and the answer survived contact with the edit:** item 2 now names
  `Verification:` / Verification Log / Commit Log, the obligation is unchanged and says so in the item
  itself, no gate was added, and `.1`'s denominator re-derived either side of the edit reads **12
  items / 4 sub-boxes / 20 obligations** both times. **The residue is a new question, and it is left
  open rather than declared closed:** *what stops the next re-host from moving a requirement's text
  without its form?* Nothing mechanical does — a requirement's text moves in one edit while its form
  has to be moved deliberately, and the only thing that caught this one was `0054` §(a)'s discipline of
  re-deriving a denominator before deciding about it.
- **New (`.2`) — three of four verdicts decline a mechanism. Is this tree under-gating?**
  Stated as a question rather than defended, because it is the honest risk. Each verdict names its
  evidence and its reversal condition (`0054` honest limits), and the tree's Non-Goals make
  over-gating a defect in its own right — but *"we measured and declined"* is exactly what a project
  that is quietly eroding would also say. The distinguishing artifact is that the declined gate for
  candidate 2 was **built and controlled**, so the decline rests on its measured cry-wolf rate
  rather than on an estimate. Left open deliberately: the next leaf that finds a candidate
  `.1` would have called eroding should re-read this question first.
- **New (`.4`) — if a recorded rule can itself be wrong, what does "the practice is written down" buy?**
  This tree's refined rule is about whether a practice *survives*. `.4` found a third state neither
  the original nor the refined rule anticipated: the practice was written down, discoverable, freshly
  read — and **describing the wrong mechanism**, for over a week, teaching readers to avoid the one
  form that is safe. Nothing could have caught it except running it, which is what `.4` was told to
  do first. The transferable form: *a recorded mechanism is a claim, and `DOCTRINE_ENFORCEMENT.md`
  §6.1 already says a claim is not proof — but §6.1 is aimed at checklists, and nobody had aimed it
  at the Knowledge Map.* `.2` should decide whether that generalizes or stays an anecdote; the
  narrower retrieval half is `.5`.
- **New — should `check_no_boot_volume_refs.sh`'s tracked-only scope be widened, or `0031`'s wording
  narrowed?** They currently disagree about untracked agent scratch, and `.1` violated the decision
  under a green gate. Widening a gate to watch untracked files is expensive and noisy; the `0047`
  R1 move would be to remove the need — e.g. make the on-volume scratch path the one an agent
  reaches for first. `.2` decides; this leaf only measured it.
  **Answered at `.2` ([`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) §(d))
  and executed at `.7` (`2026-08-08`): neither.** The check's scope is **not** widened — untracked
  scratch can be created and deleted between commits, so the tree a pre-commit check reads never
  contains it, and `0031` itself exempts the harness's own boot-volume runtime files — and `0031`'s
  wording is **not** narrowed, because the obligation was never the problem. The gap was that
  `.cache/scratch/` appeared in **0 of 10** agent-facing surfaces; `.7` put it in **8**, with the two
  exclusions ruled rather than missed. **The residual risk is stated, not closed:** this is E1, and
  `0047` measured that discovery cannot compel its own use — a second occurrence moves it to the
  harness-hook precedent.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-07` | `.9a` | Read repository settings and the published hook protocol. Compare checkout, scratch, and runtime devices without writing fixtures. | The checkout and project scratch share a device. Runtime scratch differs on this host. Direct file and Bash inputs have separate implementation leaves. |
| `2026-12-07` | `.9b` | Run `python3 scripts/hooks/probe_tool_write_volume.py`, with `--other-device` if the calling `TMPDIR` is project-local. Verify settings against `73341f88` and compare Git porcelain. | Six cases passed, both write paths routed through the same handler, and Git porcelain was unchanged. |
| `2026-12-07` | `.9c` | Run `python3 scripts/hooks/probe_tool_write_volume.py` and `bash scripts/hooks/probe_block_status_destroying_pipe.sh`. | Direct and shell destination cases 17/17 and existing pipe cases 56/56. Git porcelain stayed unchanged. |
| `2026-12-07` | `.9d` | Run `python3 -B scripts/hooks/probe_tool_write_volume.py` and repeat with `--live`. Read the baseline settings and compare Git porcelain. | Protocol 18/18 with six changed outcomes, live Claude Code 2.1.335 routes 3/3, and expected bytes in both local files. |
| `2026-12-07` | `.10a` | `python3 scripts/task_part_pressure_probe.py --json` and read the declared policy and comparison path. | The original predecessor is sealed, no current part requires an immediate rollover, and `.10b` has the shared comparison design. |
| `2026-12-07` | `.10b` | `python3 scripts/part_change_gate.py --self-test` and `python3 scripts/control_task_index.py`. | 25 part-change cases and 26 task-index cases passed. The new comparison and the index use the same continuation-field parser. |
| `2026-12-07` | `.10c` | `python3 scripts/part_change_gate.py --basis tip`, `python3 scripts/part_change_gate.py --self-test`, and `python3 scripts/control_task_index.py`. | Clean tip and staged results agree. 29 part-change and 26 task-index cases passed. The historical sealed part has the same Git object in both revisions. |
| `2026-12-07` | `.11a` | `bash scripts/control_knowledge_map_shards.sh`, `bash scripts/control_memory_sections.sh`, and `bash scripts/check_evidence_citations.sh`. | Knowledge-map and memory checks passed 16/16 and 25/25. The two live overlapping map checks both passed and removed their distinct scratch directories. The streamed evidence digest matches the pin. |
| `2026-12-07` | `.11b` | Run the Action with a local curl substitute, tar and zip fixtures, and a supplied executable. | Five candidate cases passed, including failure cleanup. The old Action used the alternate TMPDIR and kept the download there. The default generated bundle directory is ignored. |
| `2026-12-07` | `.11c` | `python3 -B scripts/offvolume_scratch_census.py --self-test`, `--check-shell` and `bash scripts/check_no_boot_volume_refs.sh`. | 23 controls passed. The real index passes. Substituting the old Action blob gives exit 1 through both entry points. Simulated Git search failure returns 2 from the scanner. |
| `2026-12-07` | `.14a` | `bash scripts/hooks/probe_block_status_destroying_pipe.sh` on the candidate and the hook from `6b5bf8d4`. | Candidate 66/66, baseline 57/66. Quoted and escaped text passes, while genuine verification pipelines still block. |
| `2026-12-07` | `.14b` | `bash scripts/hooks/probe_block_status_destroying_pipe.sh` on the candidate and the hook and helper from `700e3011`. | Candidate 78/78, baseline 73/78. The five literal body cases now pass. Pipelines on the opener and after the terminator still block. |
| `2026-12-07` | `.14c` | `bash scripts/hooks/probe_block_status_destroying_pipe.sh` on the candidate and the hook and helper from `d4115b53`. | Candidate 86/86, baseline 78/86. The log exception now requires a valid wrapper option. This closes the tree. |
| `2026-08-31` | `.13` | `THE DERIVATION IS RUN, NOT READ: VERIFY_HEAD is EXTRACTED from scripts/hooks/block_status_destroying_pipe.sh and every invocation COMMIT.md mandates by name is tested against it, so the head set is measured from the hook rather than from a reading of it. bash scripts/hooks/probe_block_status_destroying_pipe.sh. NEGATIVE CONTROL: BLOCK_HOOK=$(git show HEAD:scripts/hooks/block_status_destroying_pipe.sh) re-run of the same probe — rung R1, git-derived, no match step to no-op (0047). bash scripts/check_doctrines.sh. No src/ change.` | `.13 done — 5 of 5 mandated verdict scripts were NOT heads, and the guard was bypassable by wrapping.` **Before:** of the **9** tracked `scripts/*.sh` printing the `<name>: EXIT` verdict line, **1** was a head. `cargo test \| tail` **BLOCK** while `scripts/hygiene.sh --with-tests \| tail` — which runs `cargo +<pin> test` at line 243 — **allow**. **After:** both BLOCK; `scripts/hygiene.sh` unpiped, `--print-toolchain`, and the redirect-then-read form all still **allow**. `.4`'s `commit_slice.sh` exemption is **re-asserted as a row**, not reversed: its ruling still holds and the row makes reversing it visible. **The join that had no subject is now a probe section** — every carrier is a head or one of two named exemptions, floored at 6 so a broken grep is loud. Probe **34 → 56 rows, 0 failed**; against the `HEAD` baseline **14 FAIL, 42 PASS**, the 14 being exactly the new BLOCK rows and no MUST-ALLOW row moving — load-bearing, and no cry-wolf introduced. |
| `2026-08-08` | `.8` | `THE RULING BEFORE THE EDIT, AND ITS PRECEDENT RE-DERIVED RATHER THAN RECALLED: git log -p --follow -- docs/decisions/0030-durable-closure-evidence-citations.md shows that at 45cb334 a LANDED, status: current ADR had its evidence: extended by two paths and its reverify: REPLACED, the replacement naming its own 2026-07-30 amendment inside the field. So the operation this leaf needed was already practised here. Ruling recorded at 0056: a landed record's RETRIEVAL POINTER may be repaired in place if the repair is ADDITIVE and NON-SILENT; its CLAIMS may not. INSTANCE LIST DERIVED, NOT COPIED: the census now prints ARCHIVED rows beside UNEXPLAINED ones, giving all twelve from one command — and it corrected the figure the acceptance was written from, 7 of 12 in docs/decisions being 8 INSTANCES across 7 RECORDS (0002, 0026, 0030, 0031, 0037, 0038 x2, 0045); 12 instances across 10 cards. TWO SHAPES: 7 CHANGES.md citations -> the retention contract docs/archive/changes-md.md, its 40-char locator deliberately NOT copied (0033); 5 retired-check citations -> an inline git locator, with NO descriptor manufactured, since a descriptor is a contract with an ARCHIVE-RETRIEVAL obligation attached and not a footnote's convenience. THE CLASS IS EARNED BY AN ORACLE: RETIRED requires git cat-file -e <ref>:<path> to SUCCEED, so a mistyped locator or a bare claim stays UNEXPLAINED — without which the class is the author writing their own exemption (0047 candidate C). CONTROL 5 rows -> 9, constructed fixture (0047 R1), using a REAL ref:path from history because the oracle under test IS git cat-file and stubbing it would bypass the extraction under test: F resolving locator -> RETIRED; G+H non-resolving locator and bare word -> stay UNEXPLAINED (the load-bearing pair — F alone passes for a classifier that returns RETIRED for everything); I a named descriptor moves the self-description sub-count 0 of 1 -> 1 of 1. All four class counts asserted over four fixture cards, so no card can be silently unclassified. CENSUS BEFORE -> AFTER: 736 paths / 23 unresolved / 11 BANK + 7 ARCHIVED + 0 RETIRED + 5 UNEXPLAINED / self-describing 0 of 7  ==>  743 / 23 / 11 + 7 + 5 + 0 / 7 of 7; with 0056 itself landed 754 / 24 / 11 + 8 + 5 + 0 / 8 of 8, stated in the record IN ADVANCE per 0055's precedent. SELF-INFLICTED DEFECT FOUND BY THE NEW CLASS AND RECORDED: the first annotation wording named CHANGES.md inside a citation list and took ARCHIVED 7 -> 10; the cause was removed (name the DECISION, not the file), not the number. 0055 CARRIES A DATED AMENDMENT IN BOTH ITS §(b) AND ITS reverify: — this leaf's own ruling applied to this leaf's own dependency — so a re-runner reads the class change as the repair rather than as a broken census, and its ground 2 is now literally true. NO GATE: 0055 §(b)'s 95 % cry-wolf verdict untouched (0056 non-license 4). bash scripts/check_doctrines.sh 10/10 PASS; bash scripts/control_km_evidence.sh 9/9; python3 scripts/measure_km_evidence.py EXIT 0; scripts/check_markdown_tables.sh clean; KNOWLEDGE_MAP.md regenerated. Docs + two instruments; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.` | `.8 done — twelve pointers repaired under a ruling that a pointer is not a claim, and the RETIRED class is earned by a locator that resolves` (docs + instruments; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.5` | `CENSUS: scripts/measure_km_evidence.py over the fact set KNOWLEDGE-MAP actually governs — 133 cards (80 docs/knowledge + 53 docs/decisions), not the 80 that 0054 §(e) called "the fact set". LEG 2 CORRECTED: 52 of 133 (39.1 %) carry evidence: with no reverify:, against §(e)'s routed 22 of 80; the docs/knowledge-only slice is printed BESIDE the full one so the old number reproduces and its partiality is visible rather than asserted. WHY THE ERROR SURVIVED, WHICH IS THE FINDING: 0054's reverify leg re-runs the author's own extractor over docs/knowledge/*.md, so it reproduced 22 of 80 faithfully — A REVERIFY LEG INHERITS THE BLIND SPOT OF THE EXTRACTOR IT RE-RUNS, proving a count was derived, never that it was taken over the right set. LEG 1: 727 literal paths cited, 23 unresolved across 21 cards, CLASSIFIED BY DERIVATION not by hand-list — 11 BANK (anvil-<name>/ corpora, EVIDENCE-CITATIONS' subject), 7 ARCHIVED (former_path read out of docs/archive/ descriptors, ARCHIVE-RETRIEVAL's), 5 UNEXPLAINED. Resolution doctrine DECLINED on two measured grounds: raw path-exists fires on 22 cards of which 21 are compliant (95 % cry-wolf), and a classified one would re-implement two doctrines' vocabularies then fire zero times. ONE GENUINE DEFECT REPAIRED ON SIGHT: gate-frequency-is-not-evidence.md cited docs/decisions/0040-memory-pointer-byte-cap.md, a record that does not exist (the real one is 0040-overflow-destination-...), and the wrong name had propagated into the generated KNOWLEDGE_MAP.md; UNEXPLAINED 6 -> 5. LEG 3 BUILT AND REFUTED BY ITS OWN CONTROL: the naive id-term predicate flags 0 of 128, and run against the pre-.4 state of the card known to be wrong (git show a079309^:, 0047 rung R1 — a baseline has no match step) it PASSES — gated=5, workflow=1 in the miscited file, while truncate/git_message_brief/emptied = 0. The vacuity verdict is now printed beside the 0 permanently. CONTROL: scripts/control_km_evidence.sh, constructed fixture, 5/5 — missing path -> UNEXPLAINED, archive former_path -> ARCHIVED, bank corpus -> BANK, fixture exits 0, and an EMPTY fact set TRIPS THE FLOOR (anti-vacuity). THE CONTROL FOUND TWO DEFECTS BEFORE THIS LANDED, both recorded: its own awk matched the census's PROSE lines and reported 3 FAILs that were not there, and — a real one — the census's leg-2 floor asserted "0 docs/knowledge cards carry evidence:", a property of the DEFAULT CORPUS rather than of the field parser it guards, so it cried wolf on a legitimate fixture; corrected to "0 scanned cards". bash scripts/check_doctrines.sh 10/10 PASS; scripts/check_markdown_tables.sh clean; KNOWLEDGE_MAP.md regenerated. Docs + two instruments; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.` | `.5 done — the routed denominator was measured over the wrong universe (52 of 133, not 22 of 80); a resolution gate declined at 95 % cry-wolf and the semantic one refuted by its own control` (docs + instruments; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.7` | `THE DEFAULT IS NOW IN THE READ PATH: .cache/scratch/ named in 8 of the 10 agent-facing surfaces 0054 §(d) enumerates — all six bootstrap pointers, SESSION_BOOTSTRAP.md (re-injected by the PostCompact hook, so it survives compaction) and TOOLBOX.md Part 1 §8 — with 0031 POINTED AT rather than restated, per 0033/0041 §3. GROUP-C PARITY RE-PROVED AFTER THE EDIT, NOT ASSUMED: the six pointer bodies all hash f5bb5dd72d9e over their non-title lines, because DOCTRINE_ENFORCEMENT.md §8 requires identical bodies and six hand-edits is how that forks. MEMORY.md and README.md EXCLUDED BY RULING: layer A is overwrite-only under a hard byte cap and holds no standing directives by 0041/0050; README.md is capped by README-GROWTH under a policy admitting only objective / first-use / architecture / navigation changes. E1 CEILING (0047: a helper cannot compel its own use) and the REVERSAL TRIGGER (a second occurrence ⇒ the .3/.4 harness-hook precedent) are both written into SESSION_BOOTSTRAP.md. LEG 3 OF scripts/reverify_0054.sh REBUILT, TWO ATTEMPTS: it had counted TRACKED FILES and recorded 2, which 0054's OWN COMMIT falsified by naming the path in six more files; the first rebuild scored all ten surfaces and read 9, because .6 had written this leaf's own next_action into MEMORY.md — so the two exclusions are UNCOUNTABLE, not merely unscored, and the leg now scores 8 eligible and prints 2 excluded with their reason. NEGATIVE-CONTROLLED THREE WAYS AGAINST THE FINAL SCRIPT, mutation-landing proved each time by scripts/negative_control.sh (which refuses a zero-count substitution): A an eligible surface loses the path ⇒ FIRES (exit 1); B' MEMORY.md — an EXCLUDED surface — GAINS the path ⇒ SILENT, still 8 of 8, which puts the repair under control rather than asserting it, inflating that count being exactly what the pre-repair leg did; C a listed surface absent ⇒ FLOOR fires (exit 1, two FLOOR notes), carried by a mv — 0047 rung R1, no match step to no-op — then restored and re-run green. THE INSTRUMENT EARNED ITS KEEP INSIDE THIS LEAF: the first form of B removed the path from MEMORY.md and returned EXIT 9, the substitution having matched nothing because this leaf's own next_action rewrite had already removed it — a stale control that would otherwise have read as a clean pass. 0054 §(d) carries a DATED AMENDMENT, not a rewrite (MEMORY_ARCHITECTURE.md §10). bash scripts/check_doctrines.sh 10/10 PASS; scripts/check_markdown_tables.sh clean; bash scripts/reverify_0054.sh EXIT 0. Docs + one instrument; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.` | `.7 done — the on-volume default is where a session reads, 0 of 10 becomes 8 of 10, and the two exclusions are rulings with their doctrines named` (docs + instrument; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.6` | `DENOMINATOR RE-DERIVED BOTH SIDES OF THE EDIT, WHICH IS THE LEAF'S OWN ACCEPTANCE AND NOT A FORMALITY: .1's two recorded awk commands read 12 numbered items + 4 sub-boxes BEFORE the rewrite and 12 + 4 AFTER, and item 2 still decomposes to ONE obligation at .1's granularity, so the checklist still yields 20 and .1's classification is not silently invalidated. THE REWRITE: COMMIT.md item 2 now names the fields docs/TASK_TREE.md Node Rules and docs/tasks/TEMPLATE.md define — the leaf's Verification: field and the tree's Verification Log row stating what changed, why, the validation actually run and its measured effect, plus the Commit Log row for the subject — in place of CHANGES.md's four inherited headings. OBLIGATION UNCHANGED AND STATED AS SUCH IN THE ITEM (0054 non-license 2): only live-doc evidence leg since 0053, written in full not summarized, DOCTRINE_ENFORCEMENT.md §6.1 self-tick warning retained, no gate added. THE ITEM CARRIES ITS OWN REASON so the deletion is not re-litigated from a decision record a reader may not open — the BOOTSTRAP-READ-CONTRACT.4 precedent at HEAD. 0054 §(b)'s MEASUREMENT RE-RUN AND UNMOVED: scripts/reverify_0054.sh reports 0 / 0 / 1 / 0 across 86 task files, preserved deliberately by writing the labels backticked rather than bolded in this file, since its extractor matches the bold form. INSTRUMENT DEFECT FOUND AND REPAIRED IN PLACE: that script's leg 1 asserted a label item 2 REQUIRES is absent from its host — a live-requirement claim this leaf had just falsified, i.e. .6's own defect class inside the instrument that measured it; extraction and expected numbers untouched, tense corrected. FINDING ROUTED NOT LOGGED (0041 §(f)): leg 3 prints 8 above an ok line recording 2, because 0054's own commit named .cache/scratch in six more tracked files — a measurement invalidated by the act of recording it, which is NOT the drifting-window limit 0054 already states. Load-bearing half re-measured and intact: 0 of the 10 agent-facing surfaces. Amended into .7, which moves that count by design. bash scripts/check_doctrines.sh 10/10 PASS; scripts/check_markdown_tables.sh clean; bash scripts/reverify_0054.sh EXIT 0. Docs + one instrument comment; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.` | `.6 done — the specification describes its host, the obligation is unchanged, and the denominator it rests on was re-derived either side of the edit at 12 / 4 / 20` (docs + instrument comment; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.2` | `THE FIRST ACT WAS TO RE-DERIVE .1's DENOMINATOR, AND IT CHANGED A VERDICT. .1's two recorded awk commands re-run: 12 numbered items + 4 sub-boxes, SHAPE UNCHANGED — and that is not the fact that matters, because FIVE of .1's twenty obligations no longer exist as stated (#6/#8/#10 deleted with CHANGES.md and the hash fields at 0051/0053; #9 narrowed to conditional; #20 converted into a TOOL BY-PRODUCT at .4) and a sixth changed host. CANDIDATE 1 (the one eroding obligation) — measured with scripts/reverify_0054.sh: COMMIT.md item 2 names What./Why./Validation./Impact.; across 86 task files those appear 0 / 0 / 1 / 0, and docs/tasks/TEMPLATE.md + docs/TASK_TREE.md Node Rules define Goal/Acceptance/Verification/Commit instead — so 0053 RE-HOSTED the erosion rather than repairing it, and made it worse by construction (32 % in the old host, ~0 % in the new). Verdict R1 spec repair, registered .6. CANDIDATE 2 (obligation 9's blind gate) — the check was BUILT THREE TIMES BEFORE BEING DECLINED: v1 0 stale/184 resolved (under-resolved: next_action is written RELATIVE); v2 3 stale + 26 dangling/210 (BOTH CLASSES FALSE — the stale ones are PROSE MENTIONS of other leaves, the dangling ones exist as Current Frontier rows); v3 0 STALE of 211 resolved (84.4 % of 250). CONTROL: a CONSTRUCTED FIXTURE (0047 rung R1 — no match step, so it cannot silently no-op) — done leaf FIRES, pending leaf SILENT, nonexistent leaf UNRESOLVED (anti-vacuity leg). 3/3 as declared, so the zero is real and not an inert predicate. Verdict recorded acceptance: 0 in 211, and a v2-shaped gate would have failed 29 of 250 COMPLIANT commits. CANDIDATE 3 (the 0031 scope gap) — measured: .cache/scratch/ exists, is gitignored, is on /dev/disk5s1, and is named in 2 tracked files (both decision records) and 0 of 10 agent-facing surfaces. Verdict R1 default path, registered .7; widening declined structurally. CANDIDATE 4 (a recorded mechanism can be wrong) — measured from git history: the card CARRIED a reverify: throughout (pre-.3: `false \| tail -1; echo $?`) which re-executed the claim that was TRUE, while the false && claim had NO leg; 22 of 80 fact cards carry evidence: with no reverify: at all. Verdict not gateable (semantic), routed into .5's denominator. SELF-CHECK THAT FIRED: scripts/reverify_0054.sh reported 22, not the 23 the draft asserted by the subtraction 81-58 — docs/knowledge/README.md is a file in the directory but carries no answers:, so it is not a fact card; corrected in the record rather than quietly, and every leg of the script is count-floored so a zero-match fails loudly. bash scripts/check_doctrines.sh 10/10 PASS; scripts/check_markdown_tables.sh clean. Docs + one instrument; no src/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.` | `.2 done — four verdicts recorded at 0054; the eroding candidate was RE-HOSTED, not repaired, and the freshness gate was built and controlled before being declined` (docs + instrument; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.4` | `THE MEASUREMENT CAME FIRST AND OVERTURNED THE PREMISE. scripts/probe_commit_slice.sh Part 1, against a throwaway repo whose pre-commit hook rejects: A `commit && truncate` -> status 1, brief INTACT (&& short-circuits — the form the card called THE hazard is the SAFE one); B `commit ; truncate` -> 0, EMPTIED; C `commit \| tail && truncate` -> 0, EMPTIED (the pipe defeats the &&); D `commit \| tail` then a separate truncate -> 0, EMPTIED (the shape run live at e0a71bd / 75eb48d); E the anti-vacuity control, A with the hook ACCEPTING -> emptied as it must be, without which "preserved" would also pass for a truncate that never runs. CONCLUSION: the card described one fault as two. R1 = scripts/commit_slice.sh (COMMIT.md steps 7-9 in one process; clears the brief only on success; refuses an empty/missing brief; ends with `commit_slice: EXIT <n>` so its own verdict survives a pipe; deliberately does NOT re-assert the .gitignore-owned untracked invariant). ITS CONTROL CAUGHT A DEFECT IN IT: the `dirname $0/..` root resolution made FOUR sandbox rows pass VACUOUSLY by refusing on ANVIL's own brief; only the exit-status assertion (want 1, got 2) exposed it; repaired to git rev-parse --show-toplevel. R2 = git commit / git push added to the PreToolUse head allowlist. BASELINE CONTROL (0047 R1, no match step to no-op): the same 34-case probe run via BLOCK_HOOK against `git show HEAD:` of the pre-.4 hook FAILS exactly the 5 new git rows and PASSES the other 29 unchanged. Probes: commit_slice 13/13, hook 34/34 incl. 7 new cry-wolf ALLOW rows (git log \| head, git status \| grep, git show \| head, git log --format \| cat, unpiped git commit, commit_slice \| tail, echo of the hazardous string). bash scripts/check_doctrines.sh 10/10; scripts/check_markdown_tables.sh clean. COMMIT.md's own recorded denominator re-derived and UNCHANGED after the workflow edit (12 numbered items, 4 sub-boxes) so .1's measurement is not silently invalidated.` | `.4 done — the hazard was ONE fault, not two, and the card named the wrong separator; treated in tooling` (workflow tooling + docs; no `src/`, DUT byte-identical) |
| `2026-08-08` | `.3` | `THE MEASUREMENT THAT FORCED TOOLING: the gated-workflow-shell-gotchas card has documented this since 2026-07-30, where it records the fault biting TWICE in one day. It bit a THIRD time at LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b — same shape, months later, minutes after that card was read. Three occurrences against a correct, discoverable card is proof that E1 discovery cannot carry it. R1 (scripts/ram_guard.sh, the wrapper 0003 already mandates): every run now ends with a ram_guard EXIT line on stdout — tail keeps the END of a stream, so the verdict survives the pipe that destroys the exit code — plus --log FILE / --tail N for a full transcript and a bounded summary. PROVED: threshold 99 wrapping an exit-7 command, piped to tail, prints EXIT 7 while the shell reports 0; unpiped statuses 7 and 0 unchanged; --log prints last-3-of-6 rows, the log path, and EXIT 3; abort path still 99. R2 (the residue where ram_guard is absent): scripts/hooks/block_status_destroying_pipe.sh wired as PreToolUse(Bash) in .claude/settings.json, exit 2 to BLOCK. The harness layer is justified rather than assumed — the mistake leaves NO repository trace, so a pre-commit or CI check has nothing to read and is structurally disqualified, the same reasoning 0047 used for prove-the-sabotage-landed. TWO DEFECTS FOUND BY ITS OWN CONTROLS, BOTH REPAIRED. (a) The ram_guard exemption began UNCONDITIONAL and so allowed the exact .8b command — right on the status half, wrong on the other, since that tail also cut 90,956 B to 1,216 B and hid 14 of 17 result lines including the snapshot guard; a correct verdict with no transcript is not evidence, so the exemption was narrowed to --log only. (b) The first predicate asked two INDEPENDENT questions of the whole command string (any pipe? any verification head?) and therefore CRIED WOLF IN PRODUCTION WITHIN MINUTES, on a heredoc whose body was a markdown table row supplying pipes while a correctly-redirected checker elsewhere supplied the head; repaired by segmenting on `;` `&&` `\|\|` and newlines so the head must START a segment and the pipe must be IN that same segment. Heredoc stripping deliberately NOT added — a tag-matching state machine is more fragile than what it protects, and a hook must never break a session; the residual limit is stated in the script. CONTROL TRACKED AND RE-RUNNABLE: scripts/hooks/probe_block_status_destroying_pipe.sh, 22 cases, 22 correct — 10 block including the exact .8b command, 10 allow including git-log-tail / ls-head / grep-wc / unpiped cargo test / redirect-then-echo, 1 the cry-wolf regression, plus fail-open on empty and garbage stdin. bash scripts/check_doctrines.sh green on all 10.` | `.3 done — treated in tooling, not recorded again` (workflow tooling + docs; no `src/`, DUT byte-identical) |
| `2026-08-01` | `.0` | `registered from NEGATIVE-CONTROL-HARNESS.1's measured finding — 27 recorded verifications that a control's REVERT landed against 2 that its MUTATION did, with the asymmetry explained by which side a gate watches. Ownership search run, not assumed: NEGATIVE-CONTROL-HARNESS is closed and held one practice; DOCTRINE-ENFORCEMENT-ADOPTION owns turning a doctrine into a check, not deciding whether a practice needs one; SHADOW-ENUMERATION-SWEEP is closed and held hand-maintained lists.` | `registered` (docs-only; DUT byte-identical) |
| `2026-08-02` | `.1` | `Denominator DERIVED by recorded command from COMMIT.md's checklist: 12 items ⇒ 20 atomic obligations; both alternative sources reported (TOOLBOX Part 2 = 8 boxes, pre-selected toward gate-observed; the §10 complement = not derivable). Classified 8 gate-observed / 1 gate-observed-but-blind / 5 unobserved-and-healthy / 1 unobserved-and-eroding / 5 not-measurable. Evidence: 811 commits, 698 CHANGES.md entries, 250-commit MEMORY.md hash trace. Control group (leaf-id-in-subject, gated at 2d01e8e): 0 failures in 410 commits. Instrument control B FAILED first and was fixed (75 → 77, verdict unchanged). Control C proved the boot-volume check is tracked-only by construction. scripts/check_doctrines.sh 11/11; cargo fmt/check/clippy exit 0; cargo test green.` | `measured — the rule does NOT hold as stated and is refined; one eroding candidate found, and it is a stale SPECIFICATION rather than a lapsed practice` (docs-only; DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.9a` | `UNGATED-PRACTICE-AUDIT.9a — scope the scratch destination hook` | Measure device identity and register direct, shell, and combined verification slices. |
| `.9b` | `UNGATED-PRACTICE-AUDIT.9b — check direct file destinations` | Add one Write and Edit callback with a tracked settings and protocol probe. |
| `.9c` | `UNGATED-PRACTICE-AUDIT.9c — check literal shell output destinations` | Inspect absolute destinations in recognized single-line Bash redirects. |
| `.9d` | `UNGATED-PRACTICE-AUDIT.9d — verify the scratch destination routes` | Verify configured and live callbacks and close `.9`. |
| `.10a` | `UNGATED-PRACTICE-AUDIT.10a — define the rollover capacity comparison` | Recheck current capacity and register implementation and route verification. |
| `.10b` | `UNGATED-PRACTICE-AUDIT.10b — preserve task-part rollover capacity` | Check growing parts against the earlier registry and history. |
| `.10c` | `UNGATED-PRACTICE-AUDIT.10c — verify both rollover comparison routes` | Exercise both comparison routes and close `.10`. |
| `.11a` | `UNGATED-PRACTICE-AUDIT.11a — isolate documentation check scratch` | Stream the evidence digest and give each memory and knowledge-map check a private working directory. |
| `.11b` | `UNGATED-PRACTICE-AUDIT.11b — keep Action staging in the checkout` | Stage release archives in the workspace and remove the private directory on exit. |
| `.11c` | `UNGATED-PRACTICE-AUDIT.11c — check implicit shell scratch paths` | Check indexed shell files for the two implicit forms and close `.11`. |
| `.14a` | `UNGATED-PRACTICE-AUDIT.14a — distinguish shell pipes from literal text` | Split command segments using quote-aware operators and preserve the verification-head contract. |
| `.14b` | `UNGATED-PRACTICE-AUDIT.14b — recognize literal here-document bodies` | Distinguish supported complete bodies from their surrounding commands. |
| `.14c` | `UNGATED-PRACTICE-AUDIT.14c — verify the wrapper's log option` | Check the first stage's actual log option and close the tree. |
| `.13` | `UNGATED-PRACTICE-AUDIT.13 — the guard was bypassable by wrapping the head it blocks` | Workflow tooling + docs; no `src/` ⇒ DUT byte-identical. Widens the `PreToolUse` head set to the verdict scripts minted since `.4`, names both exemptions, and adds the derivation row that has no subject today. |
| `.0` (registration) | `ef6413c` — `UNGATED-PRACTICE-AUDIT.0 — register the generalisation from NEGATIVE-CONTROL-HARNESS.1` | Docs-only; no work leaf executed yet. `.0` is this repo's registration-commit convention, required because `.githooks/commit-msg` rejects a subject naming no leaf. |
| `.1` | `0e4654f` — `UNGATED-PRACTICE-AUDIT.1 — 20 obligations classified; the rule holds only refined` | Docs-only ⇒ DUT byte-identical. |
| `.4` | `UNGATED-PRACTICE-AUDIT.4 — && is safe; the piped commit is the fault` | Workflow tooling + docs; no `src/` ⇒ DUT byte-identical. Adds `scripts/commit_slice.sh` + `scripts/probe_commit_slice.sh`; widens the `PreToolUse` head allowlist; corrects `[[gated-workflow-shell-gotchas]]`; rewrites `COMMIT.md` steps 7–9 as one command. Registers `.5`. |
| `.2` | `UNGATED-PRACTICE-AUDIT.2 — the eroding candidate was re-hosted` | Docs + one instrument; no `src/` ⇒ DUT byte-identical. Adds [`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) + `scripts/reverify_0054.sh`. Registers `.6` and `.7`; amends `.5` with the `reverify:`-coverage leg. |
| `.5` | `UNGATED-PRACTICE-AUDIT.5 — the reverify leg reproduced its own blind spot` | Docs + two instruments; no `src/` ⇒ DUT byte-identical. Adds [`0055`](../decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md), `scripts/measure_km_evidence.py` and `scripts/control_km_evidence.sh`. Corrects `0054` §(e)'s denominator (**52 of 133**), repairs the one genuine dangling citation in `docs/knowledge/gate-frequency-is-not-evidence.md`, and registers `.8`. |
| `.7` | `UNGATED-PRACTICE-AUDIT.7 — the on-volume scratch default enters the read path` | Docs + one instrument; no `src/` ⇒ DUT byte-identical. Names `.cache/scratch/` in the six bootstrap pointers (bodies re-proved byte-identical), `SESSION_BOOTSTRAP.md` and `TOOLBOX.md` §8; excludes `MEMORY.md` / `README.md` by ruling. Rebuilds `scripts/reverify_0054.sh` leg 3 and controls it three ways. Amends [`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) §(d) with a dated note rather than rewriting its measurement. |
| `.6` | `UNGATED-PRACTICE-AUDIT.6 — item 2 now describes the host it names` | Docs + one instrument comment; no `src/` ⇒ DUT byte-identical. Rewrites `COMMIT.md` item 2 around `Verification:` / Verification Log / Commit Log and records the deletion's reason in the item; corrects `scripts/reverify_0054.sh` leg 1, which was asserting a live requirement this leaf had just repaired. Amends `.7` with leg 3's self-invalidated count. `.1`'s denominator re-derived before and after: **12 / 4 / 20**, unchanged. |
| `.8` | `UNGATED-PRACTICE-AUDIT.8 — a pointer is not a claim` | Docs + two instruments; no `src/` ⇒ DUT byte-identical. Adds [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md); repairs twelve citations across ten cards; gives `scripts/measure_km_evidence.py` the `RETIRED` class + the ARCHIVED self-description sub-count and `scripts/control_km_evidence.sh` rows F/G/H/I (5 → 9); amends [`0055`](../decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) §(b) and its `reverify:` with a dated note; `TOOLBOX.md` §8 and a `DEVELOPMENT_NOTES.md` entry (*a path named inside a citation list is a citation*). **Closes the tree.** |
| `.2` (follow-up) | `UNGATED-PRACTICE-AUDIT.2 — make §(c)'s census re-runnable, not merely reported` | Second commit for the same leaf, and the reason is the leaf's **own** finding turned on itself: `0054` §(e) says a `reverify:` proves **one** claim and the rest go unverified — yet §(c)'s three-predicate census, the record's **central** empirical claim, existed only as prose while all three *counted* claims had legs. Promotes the census and its control out of `.cache/scratch/` to `scripts/measure_pointer_staleness.sh` + `scripts/control_pointer_staleness.sh`, cites them from §(c), and adds both to the record's `reverify:`. The census header **keeps v1 and v2** — the two predicates that got it wrong — because the disagreement *is* the finding. Also records the honest limit that the resolved denominator **moves with `HEAD`** (211 → 212 one commit later) while `STALE = 0` is the stable claim, so a re-run that prints a different denominator reads as drift rather than as a broken proof. |

## Changelog

- `2026-08-31` (`.13` **the guard was bypassable by wrapping the head it blocks**): `.4` fixed
  the `PreToolUse` hook's script head list on `2026-08-08`; the repository then minted four
  more verdict-carrying scripts and none became a head. Measured by **extracting** the
  hook's own `VERIFY_HEAD` and testing every invocation `COMMIT.md` mandates by name against
  it: **5 of 5 NOT HEAD**. The sharp case is `scripts/hygiene.sh --with-tests`, which runs
  `cargo +<pin> test` — so the guard blocked the bare command and allowed the wrapper.
  **`.4`'s `commit_slice.sh` exemption is re-asserted, not reversed**: that ruling still
  holds, and it is now a probe row so reversing it would be a visible act. The durable half
  is the **derivation** — every script carrying the `<name>: EXIT` convention must be a head
  or a named exemption, floored — because `.4`'s member list could not fall out of date
  against anything, which is precisely why four carriers landed unguarded. **The general
  form: an allowlist of members ages; the population it was drawn from does not.** Found by
  a stray piped invocation, not by reading the hook.

- `2026-08-18` (`.12` **closed — and half of it should never have been raised**): [`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(c) already records `~/Documents/github` as owner-owned, holding the pre-move checkouts, and **excluded from every audit** — so surfacing the second clone as a finding is the failure §(e) names, and the correction is recorded rather than quietly dropped. The narrower half is real and is on the SSD side: this repository's own `.git/worktrees/` points OUT into that owner-owned tree. The owner answered the factual half — *"all my git project were moved from the boot volume to the SSD volume. in a few days I will delete the git repository currently on the boot volume"* — so the second clone is **completed migration residue with a scheduled deletion**, i.e. `0031` being executed rather than breached. The open half collapses with it and **no check is registered**: the population is one and transient, **0** tracked files under `scripts/`, `.githooks/` or `.github/` call `git worktree`, and a rung-R1 constructed control (register a throwaway on-volume worktree, delete its directory, prune) shows `git worktree prune` removes exactly the dangling registration and leaves the two live-path ones alone. One `prune` after the owner's deletion is the whole treatment. Declined on the numbers, `0075`'s shape.

- `2026-08-18` (`.12`, **registration only — nothing repaired**): **this repository's own `.git/worktrees/` registers two checkouts on the BOOT VOLUME, administered by a DIFFERENT clone of anvil.** Found while cleaning up a worktree `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.44` had created for a re-derivation. Measured rather than suspected, and the obvious innocent reading was checked FIRST and refuted: the two `.claude/worktrees` directories have different `st_dev` and different inodes, so the user home is **not** a redirected view of the SSD. The sharper half is not the locality breach but the **crossed registration** — this repo's `gitdir` files point at the boot-volume checkouts, whose own `.git` files point back at the *other* clone's admin directory, so two repositories disagree about who administers them. Nothing is at risk today: both checkouts are clean and both HEADs resolve in **this** object database. `git worktree prune` does not remove them, because the paths exist. No gate can see any of it — `NO-BOOT-VOLUME-REFS` scans **tracked** files and `.git/` is untracked by construction, which makes this the tree's own class rather than that check's miss.

- `2026-08-15` (`.11`, **registration only — nothing repaired**): **the doctrine driver itself
  breaches `0031`, on every commit, under a green `NO-BOOT-VOLUME-REFS`.** Bare `mktemp` resolves
  `$TMPDIR` to a boot-volume path — deliberately not quoted — on `/dev/disk3s1s1` while the repository is on `/dev/disk5s1`
  (confirmed with `df` against both). Four tracked sites, censused over every tracked `.sh`/`.py`:
  `check_knowledge_map.sh` (which regenerates the whole **568,414 B** map there to diff it) and
  `check_evidence_citations.sh` are **both registered doctrines**, so they run at E3 *and* E4;
  `control_memory_sections.sh` is the `MEMORY-ARCH` control; `anvil_hunt_action.sh` is the
  **shipped GitHub Action**, so it writes off-volume in every consumer's CI too. The existing gate
  is green **and not at fault** — it matches literal path shapes in tracked files, and `mktemp`
  resolves at runtime. **A different subject from `.9`**: that one owns untracked agent scratch
  with no repository trace; this is tracked source, so it *is* gateable and `0054` §(d) does not
  apply. Two call sites here are already compliant and are the repair pattern. Found while reading
  `knowledge-map/` for `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b`.
- `2026-08-11` (`.9`, **registration only — nothing implemented**): **the tree is re-opened because
  `.7`'s own reversal trigger fired, and it fired on the session best placed to comply.** `.7`
  installed the on-volume scratch default in 8 of 10 agent-facing surfaces and wrote the condition
  for its own escalation into `SESSION_BOOTSTRAP.md`: *a **second** occurrence moves this to the
  harness-hook precedent of `.3`/`.4`.* On `2026-08-11`, mid-way through
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b1`, a session that had **read that section in the same
  session** wrote a file into the harness-offered temp directory anyway. It was deleted within the
  turn and nothing was tracked.
  **The absence of a trace is the finding, not a mitigation.** No repository-side check could have
  observed it — which is exactly the structural ground `0054` §(d) used to *decline* widening
  `check_no_boot_volume_refs.sh`, and exactly why the escalation target is a harness hook rather
  than a doctrine check. Two instances now share one shape: `.1`'s, and this one. `0047`'s measured
  ceiling — **a helper cannot compel its own use** — is why prose was always going to be
  insufficient, and `.7` said so at the time rather than in hindsight.
  **Registered rather than patched in flight**, on `NEGATIVE-CONTROL-MODE-FIDELITY.0`'s precedent:
  the observing slice committed clean first, because the pivot rule forbids switching trees with a
  dirty worktree. `.9` carries the design question that decides whether the hook is usable at all —
  **where the boundary between agent-chosen scratch and the harness's own runtime files lies**,
  since `0031` exempts the latter and a hook that fired on them would be deleted and take its real
  coverage with it.

- `2026-08-08`: `.8` done, **and the tree closes** — *twelve citations that were correct when written
  and were retired underneath them are now self-describing, under a ruling made before the first
  character was edited.* Full record:
  [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md).
  **The ruling:** a landed record's **retrieval pointer** may be repaired in place when the repair is
  **additive and non-silent**; its **claims, numbers and dated measurements** may not. Two rules
  appeared to forbid it outright — `MEMORY_ARCHITECTURE.md` §10 (*supersede, never silently rewrite*)
  and `0039` non-license 1 (*landed decision records stay raw*) — and both were answered rather than
  waved past: §10's subject is *a fact that changed*, and **no fact changed**; what changed is the
  world under a pointer. **The permission rests on a precedent re-derived from git, not on an
  argument**: at `45cb334` the landed, `status: current` [`0030`](../decisions/0030-durable-closure-evidence-citations.md)
  had its `evidence:` extended and its `reverify:` **replaced**, with the amendment named *inside the
  field*.
  **Two shapes, because the halves have different retention stories.** The 7 `CHANGES.md` citations
  point at the retention **contract** and deliberately do **not** copy its locator; the 5 retired
  checks carry an **inline git locator**, and **no archive descriptor was manufactured** — a
  descriptor is a contract with an `ARCHIVE-RETRIEVAL` obligation attached, not a footnote's
  convenience.
  **The repaired citation is earned by an oracle.** `RETIRED` is granted only when
  `git cat-file -e <ref>:<path>` succeeds, so a mistyped locator and the bare word *"retired"* both
  stay `UNEXPLAINED`. Controlled with a constructed fixture, **5 rows → 9** — and **G and H are the
  load-bearing ones, not F**, since F alone is satisfied by a classifier that says `RETIRED` to every
  unresolved path. `UNEXPLAINED` **5 → 0**; ARCHIVED self-describing **0 of 7 → 7 of 7**.
  **The repair inflated its own measurement first.** Annotating with *"retired **with `CHANGES.md`**"*
  took `ARCHIVED` **7 → 10**, because a path named inside a **citation list** *is* a citation — `0054`
  §(c)'s subject-versus-mention limit arriving inside the instrument built to measure this very class.
  The cause was removed rather than the number, and it was only visible because the new class **prints
  its rows** instead of a bare count. `0055` carries a **dated amendment** in both its §(b) and its
  `reverify:`, so a re-runner reads the changed class as the repair rather than as a broken census —
  this leaf's own ruling applied to this leaf's own dependency.
  **The tree closes here.** All eight registered leaves are done; the rule under test **did not hold
  as stated and survives refined**; four candidates were decided at
  [`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md), of which
  **three declined a mechanism on measured evidence** — and that risk is left standing as an Open
  Question rather than defended.
- `2026-08-08`: `.5` done — **the denominator this leaf was handed had been measured over the wrong
  universe, and the record's own `reverify:` leg reproduced the error faithfully.** `0054` §(e) routed
  *"22 of 80 fact cards"*; the Knowledge Map's `KM_SCAN_DIRS` is `docs/knowledge docs/decisions`, so a
  decision record **is** a fact card and the set is **133**. Corrected: **52 of 133 (39.1 %)**.
  `scripts/reverify_0054.sh` reproduced `22 of 80` exactly — because it iterates the same half-universe
  the claim came from. **A `reverify:` leg re-runs the author's extractor and inherits its blind spot:
  it proves a count was derived, never that it was taken over the right set.**
  **Leg 1 — resolution: 23 of 727 cited paths do not resolve, and 18 of them are correct.** 11 are
  `anvil-<name>/` gate corpora (`EVIDENCE-CITATIONS`' subject, untracked by design) and 7 are
  `CHANGES.md` (`ARCHIVE-RETRIEVAL`'s, retrievable by contract) — classified by **derivation** from
  `docs/archive/` `former_path` fields, never a hand-list. **A resolution doctrine is declined** on two
  measured grounds: raw path-exists fires on **22 cards of which 21 are compliant (95 % cry-wolf)**, and
  a classified one would re-implement two doctrines' vocabularies and then fire **zero** times. **One
  genuine defect repaired on sight** — a card cited `0040-memory-pointer-byte-cap.md`, a record that
  does not exist, and the wrong name had reached the generated map.
  **Leg 3 — the semantic half was BUILT and then REFUTED BY ITS OWN CONTROL.** The naive predicate
  flags `0 of 128`; run against the pre-`.4` state of the card known to be wrong it **passes** —
  `gated` (×5) and `workflow` (×1) appear in the miscited file while `truncate`, `git_message_brief`
  and `emptied` appear **0** times. The vacuity verdict is now printed beside that `0` permanently,
  because a bare `0` reads as health and means the opposite.
  **The control found two defects before this landed**, both recorded rather than smoothed over: its
  own `awk` matched the census's *prose* lines and reported three failures that were not there, and the
  census's leg-2 floor was asserting a property of the **default corpus** rather than of the field
  parser it guards, so it cried wolf on a legitimate fixture. **`.8` registers** the twelve citations
  retired underneath them. Full record: [`0055`](../decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md).
- `2026-08-08`: `.7` done — **the on-volume scratch default now exists where a session actually
  reads, and the count is `8 of 10` on purpose.** `.cache/scratch/` is named in all six bootstrap
  pointers, in `SESSION_BOOTSTRAP.md` (which the `PostCompact` hook re-injects, so it survives
  compaction) and in `TOOLBOX.md` §8 beside the instruments that produce the files. `0031` is
  **pointed at, never restated** — what these surfaces add is the *path*, not a second copy of the
  directive. **`MEMORY.md` and `README.md` are excluded by ruling:** layer A is overwrite-only under a
  hard byte cap and `0041`/`0050` moved standing directives out of it, and the landing page is capped
  under `README_POLICY.md`. Driving the number to 10 would breach two doctrines to make a third look
  tidier. The **E1 ceiling** (`0047`: discovery cannot compel its own use) and the **reversal
  trigger** (*a second occurrence* ⇒ the `.3`/`.4` harness-hook precedent) are written into the
  bootstrap rather than left to judgement.
  **Two things this leaf had to get wrong first.** `.6` routed it `scripts/reverify_0054.sh` leg 3,
  which recorded **2** tracked files and printed **8**, because `0054`'s own commit named the path six
  more times. The rebuild scored the ten enumerated surfaces — and read **9**, because `.6` had
  written *this leaf's own `next_action`* into `MEMORY.md`. Layer A rotates every leaf, so the
  exclusions are not merely unscored but **uncountable**; the leg now scores the 8 eligible and prints
  the 2 excluded with their reason. **Controlled three ways against the final script, each with the mutation proved
  to have landed:** an eligible surface losing the path **fires**; `MEMORY.md` — an *excluded*
  surface — **gaining** it is **silent** and the count stays `8 of 8`, which is the repair under
  control rather than asserted; and a listed surface that does not exist trips the **floor**, carried
  by a `mv`, i.e. `0047` rung R1 with no match step to no-op. That second control had to be
  **inverted**, and the instrument is why: removing the path from `MEMORY.md` returned **exit 9** —
  matched nothing — because this leaf's own `next_action` rewrite had already removed it. A stale
  control that would otherwise have read as a clean pass, caught inside the leaf that wrote it.
  `0054` §(d) gains a **dated amendment**; its `0 of 10` table stays as the dated measurement it was.
- `2026-08-08`: `.6` done — **the tree's one eroding candidate is treated, and the treatment is a
  rewrite of the specification rather than anything watching it.** `COMMIT.md` item 2 now asks the
  owning leaf for what its own template defines — the `Verification:` field, the Verification Log row,
  the Commit Log row — instead of the four headings (`What.` / `Why.` / `Validation.` / `Impact.`)
  that `0053` carried over from the file it deleted and that appear in **0 / 0 / 1 / 0** of 86 task
  files. **The obligation is untouched and the item says so** (`0054` non-license 2): still the only
  live-doc evidence leg, still written in full, still carrying the §6.1 self-tick warning, still
  ungated because its content is prose. The item also **carries its own reason**, so the next reader
  comparing it against `0053` finds the ruling rather than an unexplained deletion — the
  `BOOTSTRAP-READ-CONTRACT.4` shape adopted one commit later for the same cause.
  **`.1`'s denominator was re-derived on both sides of the edit** — `12` numbered items, `4`
  sub-boxes, item 2 still one obligation ⇒ **20**, unchanged — because a checklist edit that silently
  moves the denominator invalidates the measurement this whole tree rests on (`0054` §(a)).
  **Two things the leaf found in its own instrument.** `scripts/reverify_0054.sh` leg 1 asserted *"a
  label item 2 **requires** is absent from its host"* — a live-requirement claim this leaf had just
  made false, which is `.6`'s defect class reappearing inside the tool that measured it; repaired in
  place, extraction and expected numbers untouched. Leg 3 prints `-> 8` above an `ok` line recording
  **2**, because **`0054`'s own commit** named `.cache/scratch` in six more tracked files: *a
  measurement invalidated by the act of recording it*, which is a different animal from the drifting
  window `0054` already declares. Its load-bearing half — **0 of 10** agent-facing surfaces — was
  re-measured and is intact, and the repair is **routed into `.7`** (`0041` §(f)) because `.7` moves
  that count deliberately and a fresh constant would go stale a second time.
- `2026-08-08`: `.2` done — **four verdicts, recorded at
  [`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md), and the
  premise of the first one had moved under it.** The leaf's first act was to **re-derive `.1`'s
  denominator** rather than decide about a six-day-old measurement: `0051`, `0053` and `.4` had all
  rewritten `COMMIT.md` in between. `.4` had already re-run `.1`'s commands and reported the shape
  unchanged — **true, and the wrong reassurance**: the *count* held (12 items, 4 sub-boxes) while
  **five of twenty obligations ceased to exist** and a sixth changed host. *A stable count over a
  replaced set* is `ENUMERATION-PARITY`'s vacuity failure in the time dimension.
  **(1) The one eroding candidate was RE-HOSTED, not repaired.** `0053` deleted `CHANGES.md` and
  moved its five-section requirement to `COMMIT.md` item 2 — whose four labels appear in
  **0 / 0 / 1 / 0** of 86 task files, and which neither `docs/tasks/TEMPLATE.md` nor the *Node
  Rules* define. The specification erosion `.1` diagnosed at 32 % is now ~0 %, **by construction,
  on day one**. Verdict: repair the spec (`.6`); a gate would mandate retro-fitting 86 append-only
  files.
  **(2) The freshness gate was BUILT before it was declined**, because declining without trying is
  an opinion. Three predicates: `0 / 184` → `3 stale + 26 dangling / 210` → `0 / 211`. The middle
  one was wrong **in both directions at once** — its "stale" hits are prose *mentions* of other
  leaves, its "dangling" leaves exist as *Current Frontier* rows — and it is what a competent author
  writes on the second attempt. Control-proved with a constructed fixture (`0047` R1): fires on a
  `done` leaf, silent on `pending`, unresolved on a nonexistent one. **Verdict: recorded
  acceptance** — 0 stale in 211, and a v2-shaped gate would have failed **29 of 250 compliant
  commits**. The transferable limit: **a lexical predicate cannot tell a document's subject from a
  mention of its subject**; `0051` escaped that on a *field* by matching field shape, and a
  *sentence* offers nothing to escape into.
  **(3) The `0031` scratch gap gets a default path, not a wider gate** (`.7`) — declined
  structurally, since untracked scratch leaves no tree to read and `0031` exempts the harness's own
  boot-volume files. Measured cause of `.1`'s violation: `.cache/scratch/` is named in **0 of 10**
  agent-facing surfaces.
  **(4) `.4`'s "a recorded mechanism can be wrong" is not gateable** — the card **carried** a
  `reverify:` all along; it re-executed the claim that was *true*. A `reverify:` proves **one**
  claim, and `KNOWLEDGE-MAP` asserts presence, never coverage. Routed into `.5` with its denominator
  (**22 of 80** cards rest on `evidence:` alone). **This leaf's own `reverify:` leg caught this
  record asserting 23** — a subtraction, not a derivation — before it landed.
- `2026-08-08`: `.4` done — **and it refuted the card it was opened to act on.** `.3` had written
  that the `&&`-cleanup half was *"still discipline only"*; `.4` was told to verify the mechanism
  before trusting that wording, and the sandbox measurement
  (`scripts/probe_commit_slice.sh` Part 1, re-runnable) found **`&&` is the safe form** — a
  rejected commit short-circuits and the cleanup never runs. What destroys an unlanded message is
  `;`, an unconditional next command, or a **piped** commit, because the pipe reports `tail`'s `0`
  and the rejected commit reads as landed. **There was never a second, independent half:** the
  piped-exit-status fault *creates* the cleanup fault. Treated per `0047` R1 with
  `scripts/commit_slice.sh` (commit + clear-only-on-success + read-back in one process), whose own
  control caught it passing **four rows vacuously** before it shipped; R2 added `git commit` /
  `git push` to `.3`'s `PreToolUse` head allowlist, **baseline-controlled** against
  `git show HEAD:` of the pre-`.4` hook (5 new rows fail there, 29 unchanged). `COMMIT.md` steps
  7–9 collapse into the one command, so the workflow no longer *prescribes* the shape that fails.
  A second finding was found in the field and **registered rather than logged** (`0041` §(f)):
  the card's `evidence:` field cited a task file containing neither incident — now `.5`.
- `2026-08-02`: `.1` measured. Denominator derived by recorded command from `COMMIT.md`'s
  non-negotiable checklist — **12 items ⇒ 20 atomic obligations** — with both rejected sources
  reported (`TOOLBOX.md` Part 2 gives **8** boxes but pre-selects the gate-observed half; the §10
  complement is **not derivable** and that is the result). Classified **8** gate-observed, **1**
  gate-observed-but-blind, **5** unobserved-and-healthy, **1** unobserved-and-eroding, **5**
  not-measurable-and-reported-as-such. **The rule does not hold as stated.** Its one eroding
  candidate — `CHANGES.md`'s five-section template, **100 % → 32 %** — has all five sections equally
  ungated, yet three held at 94–100 % and two collapsed, so gate-presence cannot be the
  discriminator. What discriminates is whether the content is a **by-product of work the author is
  already forced to do**; the refined rule additionally explains all five healthy unobserved
  practices and the original **27-to-2** observation. Reading six of the non-conforming entries
  corrected the finding further: the *substance* is present under bespoke headings, so what eroded
  is the **specification**, not the practice — a fourth class the tree did not predict. The gated
  control group (leaf-id-in-subject, gated at `2d01e8e`) measured **0 failures in 410 commits** over
  the same window. The leaf's own `Landed as:` detector **failed its R1 control** before its number
  was reported and was fixed (**75 → 77**, verdict unchanged). One live out-of-denominator violation
  was measured in-session: decision `0031` §1 covers **agent scratch**, but
  `check_no_boot_volume_refs.sh` is **tracked-only by construction** (proved by control C), so three
  boot-volume scratch files were written under a fully green driver by an author who had read the
  decision twenty minutes earlier.
- `2026-08-01`: Created. `NEGATIVE-CONTROL-HARNESS.1` measured one practice and found a general rule
  underneath it — **a practice survives where a gate observes it, and erodes where none does** —
  evidenced by a **27-to-2** split between proving a control's *revert* landed and proving its
  *mutation* did, explained entirely by which of the two leaves a dirty tree behind. The rule makes a
  testable prediction about *other* practices here, and a prediction recorded only as narrative is
  never tested. Registered as a hypothesis under test rather than as a defect: **no erosion has been
  measured**, and *"the rule does not predict anything here"* is an acceptable and fully reportable
  outcome.
