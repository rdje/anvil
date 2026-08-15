# CLAIM-VERIFICATION-ADOPTION: adopt the fifth portable architecture — what "checked" means before a number is published

## Metadata

- Tree ID: `CLAIM-VERIFICATION-ADOPTION`
- Status: `active`
- Roadmap lane: Workflow / claim verification — the fifth portable architecture
- Created: `2026-08-15`
- Last updated: `2026-08-15`
- Owner: repo-local workflow — opened on an **owner directive** carried in the session startup
  prompt (`§17`): *"Please adopt this new policy … CLAIM_VERIFICATION.md, if not done already, if
  not already adopted."*

## Goal

Adopt `CLAIM_VERIFICATION.md` as this repository's definition of *"checked"*, to the standard the
four architectures already here were adopted to: read the standard, measure this repository against
it, decide what is mechanized and what is deliberately left as prose, and record the honest gap.

## Non-Goals

- Restating the standard. It is a portable document with its own authority; a copy here would be
  the shadow [`0033`](../decisions/0033-shadow-enumeration-classification.md) repairs by deletion.
  Point at it, never mirror it.
- Minting a twelfth doctrine reflexively. `feedback_full_factorization` applies: several of the
  standard's legs are **already** owned here (`DOCTRINE_ENFORCEMENT.md` §6.1's *earned, not ticked*
  is leg 3 in another vocabulary; `0047`'s negative-control rungs are leg 2's *make the control go
  RED*). What is genuinely unowned must be established before anything is registered.
- Retro-applying it to landed records. Layer B is not rewritten (`0038`, `0031`); a past claim is
  corrected **additively** or not at all.

## Acceptance Criteria

- The standard is read in full and its overlap with the four existing architectures is **measured**,
  not assumed — for each of its three legs, the mechanism here that already owns it, or `unowned`.
- Its §7 adoption checklist is run against this repository, and each item lands a **result**, not an
  intention.
- Whatever is mechanized is registered in `scripts/check_doctrines.sh` or explicitly declined with
  the reason, per `DOCTRINE_ENFORCEMENT.md` §5.
- The residue — every leg this repository does **not** satisfy — is stated in the standard's own
  publishing format (§4: *a claim with a named gap is usable; a claim with a hidden gap is the
  defect*), rather than discovered by the next reader.

## Task Tree

- ID: `CLAIM-VERIFICATION-ADOPTION`
  Status: `active`
  Goal: `Adopt the fifth portable architecture and record its honest residue.`
  Children: `CLAIM-VERIFICATION-ADOPTION.1`

- ID: `CLAIM-VERIFICATION-ADOPTION.1`
  Status: `active`
  Children: `CLAIM-VERIFICATION-ADOPTION.1a, CLAIM-VERIFICATION-ADOPTION.1b, CLAIM-VERIFICATION-ADOPTION.1c, CLAIM-VERIFICATION-ADOPTION.1d`
  Goal: `Measure this repository against the standard's three legs and its §7 checklist, then decide what is mechanized, what is already owned, and what is declined — with the residue named.`
  Acceptance: `THE SEED MEASUREMENT IS ALREADY TAKEN AND IT IS THIS SESSION'S OWN WORK, which is what makes this leaf a measurement rather than a reading. On 2026-08-15 three findings were surfaced to the owner and then AUDITED against the standard after the fact; the audit found one arithmetic error and two over-claims (see LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2's Verification Log, the 2026-08-15 AMENDMENT row). Scored against the three legs: FINDING 1 (the lane census) passes leg 1 (a tracked re-runnable producer, scripts/lane_frontier_census.py) and leg 2 (16 rung-R1 rows including a sweep that a constant cannot pass, and both directions of the sealed-tree trap), and is PARTIAL on leg 3 -- the producer is tracked but NOTHING WATCHES THE NUMBER, because -2.30 ruled it an instrument rather than a gate. That is a legitimate ruling and it is ALSO a named leg-3 gap; the standard requires it stated, and until now it was disclosed only as "not a gate". FINDINGS 2 AND 3 FAIL LEG 3 OUTRIGHT: the mktemp census and the corruption archaeology were ad-hoc shell, so their producers exist only in a transcript -- section 7 item 3's own breach ("anything there that produced a published number"), and TOOLBOX.md section 9 already carries the local form of that rule ("promote anything that outlives the slice"). Two published findings therefore rest on instruments a reader cannot re-run. THAT IS THE ADOPTION'S FIRST CONCRETE DEBT and it is this leaf's, not a future one's. WHAT MUST BE MEASURED, NOT ASSUMED: the overlap. DOCTRINE_ENFORCEMENT.md section 6.1's "a box is EARNED, not ticked" is leg 3 in another vocabulary; 0047's rung table is leg 2's "make the control go RED"; the derived-constant rule (section 5B) is what ENUMERATION-PARITY already does for list pairs and what --debt/--partitions do for registry numbers. So the standard may be MOSTLY OWNED HERE ALREADY -- and if so the adoption is a mapping plus a small residue, which is a RESULT and must be recorded as one rather than dressed up as a new mechanism. Test it leg by leg and report the count. THE AUDITOR'S ASYMMETRY (section 4) APPLIES TO THIS LEAF ITSELF and is the trap most likely to catch it: any re-derivation performed here that disagrees with a landed number carries the HEAVIER burden of proof, because it has been run once while the thing it contradicts has at least been read. The eleven-versus-eight Phase-family correction of 2026-08-15 was published BEFORE its competing hypothesis was tested (whether the census drops phase trees rather than ROADMAP.md over-counting families); the hypothesis was tested afterwards and the correction held -- 7 phase trees plus a Phase 5b follow-on plus a second Phase 4 tree = 9 trees over 8 families, with Phases 0-3 carrying no tree at all -- but the ORDER was wrong and that is the datum, not the conclusion. WHAT IT MAY NOT DO: it may not copy the standard into this repository (0033), may not mint a doctrine before the overlap is measured (feedback_full_factorization), may not claim adoption on a reading alone -- section 7 asks for five executed sweeps and each owes a number -- and may not quietly repair the two leg-3 breaches without recording that they were published first. VERIFY WITH: a per-leg overlap table with a named owner or `unowned` for each, the five section 7 sweeps each carrying a measured result, the two untracked producers either promoted to scripts/ or their findings explicitly re-labelled as not-durable, and check_doctrines.sh all 11 PASS (or 12, if and only if the overlap measurement shows a genuinely unowned subject).`
  Verification: `SPLIT 2026-08-15, AND THE BREADTH WAS MEASURED BEFORE THE SPLIT RATHER THAN FELT -- which is the only version of this decision that is itself a claim rather than a preference. This leaf's single VERIFY WITH clause names FOUR deliverables, and three are sweeps whose subjects were sized first. Section 7 item 3: .cache/ holds 1,986 files of which 38 are script-shaped (.py/.sh/.pl/.awk), so the sweep is a CLASSIFICATION job -- most of those 38 are sandboxes controls rebuild per run -- and not a lookup. Section 7 item 4: 27 control executables, derived from git ls-files rather than typed -- 13 tracked control_* scripts, 11 instruments declaring --self-test, 3 probe_/reverify_ scripts -- several costing 30-80 s. Section 7 item 2: UNBOUNDED as worded, and only one narrow subclass has a producer today (pinned_git_tally_census.py: 62 tracked executable-shaped files, 56 reaching git, 7 carrying a pinned magnitude >= 2), so that sweep owes a SCOPE decision before it owes a number. A leaf that cannot state its own denominator is not a slice, it is four. THE ORDER IS A DEPENDENCY AND NOT A PRIORITY, and both ends of it are load-bearing. .1a goes first because section 7 item 1s ruling is the REPORTING FORMAT the other three land in and because the overlap table decides whether a twelfth doctrine is minted at all -- a sweep run first would have nowhere agreed to publish. .1d goes last because .1bs item-3 sweep ENUMERATES .1ds own subject, so repairing the two untracked producers first would make that sweep report a population the same slice had just changed -- the observer effect 0055 and TOOLBOX.md section 10 already record in three other instruments, reached here through an ORDERING rather than through a field. THIS COMMIT MINTS NOTHING AND SCORES NOTHING: no doctrine is registered, no leg is scored, no sweep is run, and the seed measurement in the Acceptance above is left standing verbatim as the childrens input rather than being restated in four places. ONE NUMBER WAS RE-DERIVED RATHER THAN CARRIED, which is leg 1 applied to this commits own prose: MEMORY.md read 92.3 percent governance from -2.30, and lane_frontier_census.py now reports 43 workable leaves with Workflow 35 and Live-doc hygiene 5, so the figure is 93.0 percent. It DISAGREES with the landed number and the disagreement is fully accounted for rather than asserted over it (section 4s auditors asymmetry): 39 + 4 = 43 and 31 + 4 = 35, the +4 being this splits own leaves, so both readings are right at their own commit. CHECKS: bash scripts/check_doctrines.sh all 11 PASS, no twelfth; python3 scripts/frontier_integrity.py 92 trees / 59 frontier tables / 333 rows / 801 node records / 0 violations; python3 scripts/index_frontier_agreement.py 21 rows / 21 claims / 21 trees / 0 drift; python3 scripts/gen_task_index.py regenerated to 92 members / 801 node ids (797 before, +4); bash scripts/check_markdown_tables.sh 3,317 data rows / 558 tables clean; python3 scripts/lane_frontier_census.py exit 0. No Rust touched. WHAT IT DOES NOT CLAIM: nothing here says the standard is adopted -- section 7 item 1s ruling is .1as and is not anticipated by this record; and the 27-executable figure is a count at pick time, not a floor, so .1c must re-derive it rather than inherit it.`
  Commit: `CLAIM-VERIFICATION-ADOPTION.1 — sized before it was split`

### Registered at `.1` — the split, in dependency order

- ID: `CLAIM-VERIFICATION-ADOPTION.1a`
  Status: `pending`
  Goal: `Rule what "checked" means in this repository (§7 items 1 and 5), and MEASURE the three-leg overlap against the four architectures already here -- a named owner or "unowned" for each leg.`
  Acceptance: `THE OVERLAP IS THE DELIVERABLE AND IT MUST BE MEASURED, NOT ASSERTED. For each of the standard's three legs -- RE-DERIVE, FALSIFY, DURABILITY -- name the mechanism in this repository that already owns it, or record it "unowned", and name the artifact that proves the ownership rather than the intuition that suggests it. The candidates are already identified by the parent leaf and each must be TESTED rather than accepted: DOCTRINE_ENFORCEMENT.md section 6.1 ("a box is EARNED, not ticked") is leg 3 in another vocabulary; 0047's rung table plus the thirteen tracked control_* scripts are leg 2's "make the control go RED"; ENUMERATION-PARITY, --partitions, --authority and --debt re-derive declared constants and are leg 1 for the sets they hold. THE TEST FOR "OWNED" IS NOT "SOMETHING RESEMBLES IT" BUT "SOMETHING WOULD FAIL": a leg is owned only where a named check goes nonzero when the leg is breached, and where that is not true the honest answer is PARTIAL with the gap stated, which is the standard's own section 4 format. A leg may be owned for one subject and unowned for another -- ENUMERATION-PARITY holds declared list pairs and has no opinion about a number published in a task leaf's Verification field -- so the table records the SUBJECT alongside the owner, or it will over-claim by aggregation. TWO RULINGS ARE OWED HERE AND BOTH ARE ITEMS OF THE STANDARD'S OWN CHECKLIST. Item 1: adopt section 3 as this repository's definition of "checked" and section 4 as the reporting format, or decline with the reason -- and if adopted, say where it is written down, since a definition nothing points at is the rule-nothing-checks anti-pattern the parent tree was opened on. Item 5: the claim tag (section 5A). The tree's Open Questions already frames this correctly and the frame must be honoured rather than skipped: this repository publishes numbers inside task-leaf Verification fields, which COMMIT.md item 2 leaves deliberately ungated prose, so an inline grep-able tag is either a genuine addition or a second mechanism for what the Verification Log already does. feedback_full_factorization decides it, and the decision is recorded either way. IT MAY NOT mint a twelfth doctrine unless the table shows a genuinely unowned subject AND that subject passes the same test every registered doctrine passed -- a deterministic check that can fire, negative-controlled, with its honest limit stated. It may not copy the standard into this repository (0033). It may not score the three legs against a claim of its own choosing to make the table come out even: the scored population is the parent leaf's three surfaced findings plus whatever the table's own construction requires. VERIFY WITH: the per-leg table with a subject, an owner or "unowned", and the artifact that proves it, for all three legs; both rulings recorded with their reason; a decision record in docs/decisions/ carrying the adoption and its residue; and check_doctrines.sh all 11 PASS, or 12 with the new check negative-controlled.`
  Verification: `pending`
  Commit: `pending`

- ID: `CLAIM-VERIFICATION-ADOPTION.1b`
  Status: `pending`
  Goal: `Run section 7 items 2 and 3 -- the published-constant sweep and the untracked-producer sweep -- each with a tracked re-runnable producer and a measured result.`
  Acceptance: `TWO SWEEPS, AND THE FIRST OWES A SCOPE DECISION BEFORE IT OWES A NUMBER. Item 2 asks, of each published constant, whether one command re-derives it. "Published constant" is unbounded over a repository whose live docs are dense with measured figures, so the leaf must NAME the population it sweeps and say what it excludes -- an unstated denominator is exactly the defect -2.24 corrected in 0067, where a numerator was published over an empty sample. One narrow subclass already has a producer and it is the model rather than the answer: pinned_git_tally_census.py reports 62 tracked executable-shaped files, 56 reaching git, 7 carrying a pinned magnitude, and it deliberately publishes CANDIDATES rather than verdicts. The broader class -- a number in a live document that is a function of the repository -- is partly owned already (ENUMERATION-PARITY for declared list pairs, live_doc_inventory.py --partitions/--authority/--debt/--operations for the registry's declared limits), so the sweep must SUBTRACT what is owned and report the residue, or it will re-count owned ground as debt. Item 3 is bounded and is a classification job rather than a lookup: .cache/ holds 1,986 files of which 38 are script-shaped (.py/.sh/.pl/.awk), and most are throwaway sandboxes that controls rebuild per run -- control-workflow-parse, control-markdown-tables, anvil-sandbox, negative-control. The breach class is narrower than the file class and the standard says so: "anything there that produced a PUBLISHED number". So each candidate is classified against whether a landed record cites a number it produced, and the classification is the result. TWO ARE ALREADY KNOWN and are named rather than rediscovered -- the UNGATED-PRACTICE-AUDIT.11 mktemp census and the -2.31 metadata-corruption archaeology -- and finding only those two would itself be a result worth stating, since it bounds the debt. IT MAY NOT delete anything under .cache/ to make a sweep come out clean; that directory is gitignored working state and 0031 governs where it lives, not whether it is tidy. It may not publish a residue without its denominator. It may not promote the two known producers -- that is .1d's work and doing it here would make this sweep report a number it had itself just changed, the observer effect TOOLBOX.md section 10 records in three instruments. VERIFY WITH: both sweeps re-runnable from a tracked producer, each floored so an extractor that matches nothing fails loudly rather than reporting a comfortable zero, each result carrying its population, and the residue of item 2 stated with what it excludes and why. check_doctrines.sh all 11 PASS.`
  Verification: `pending`
  Commit: `pending`

- ID: `CLAIM-VERIFICATION-ADOPTION.1c`
  Status: `pending`
  Goal: `Run section 7 item 4 -- fire every control against a known-bad input and confirm it goes RED -- over the 27 control executables this repository tracks, and fix or delete any that cannot.`
  Acceptance: `THE SUBJECT IS ENUMERATED FROM THE TREE, NEVER FROM A LIST WRITTEN HERE, because a curated list is the shadow 0033 classifies and it goes stale on the next control added. Measured 2026-08-15 at pick time: 13 tracked control_* scripts, 11 instruments declaring --self-test, and 3 probe_/reverify_ scripts -- 27 executables, several costing 30-80 s, which is why this is its own leaf. THE STANDARD'S ITEM 4 IS ALREADY THIS REPOSITORY'S PRACTICE AND THE LEAF MUST NOT PRETEND OTHERWISE: every control here is written to discriminate an exit code (1 fired, 0 silent, anything else the check is broken) and most assert the unmutated tree silent first. So the expected result is mostly-green, and a mostly-green sweep is a WEAK result unless it also reports what it could not observe. What makes this leaf worth running is the class the parent tree already met twice: a control that is RED on the unmutated tree and that nothing re-runs. control_authority_declarations.sh was measured 26 passed / 2 failed at 814e182 on an unmutated tree, stale since 0069/0070 landed, and NOTHING HAD OBSERVED IT -- these controls are deliberately outside the driver. That is the finding shape to look for, and a sweep that reports only pass counts will miss it. REPORT PER EXECUTABLE, NOT IN AGGREGATE: name, rows, failures, wall-clock, and the exit code discriminated. An aggregate "all controls pass" is the ticked box section 6.1 disqualifies. TOOLBOX.md section 6 already records that a nonzero exit is not automatically "the check fired" -- control_markdown_tables.sh once reported four PASSes it had not earned because a bash syntax error exited 2 on every case -- so any executable whose failure mode is indistinguishable from its verdict is itself a finding. IT MAY NOT repair a red control by weakening the assertion that went red; the repair is to repoint the control at what moved, or to record the assertion as genuinely broken and own it in a leaf. It may not run the controls under a concurrent cargo build -- TOOLBOX.md section 6 records the target-lock contention that costs a timing figure its meaning. VERIFY WITH: every one of the enumerated executables run and reported individually with its exit code; every failure either repaired in the same slice or registered as an owned leaf with its cause named; the enumeration itself derived from git ls-files rather than typed; and check_doctrines.sh all 11 PASS.`
  Verification: `pending`
  Commit: `pending`

- ID: `CLAIM-VERIFICATION-ADOPTION.1d`
  Status: `pending`
  Goal: `Discharge the adoption's first concrete debt: the two published findings whose producers are ad-hoc shell -- promote each to a tracked instrument, or re-label the finding not-durable in the standard's own section 4 format.`
  Acceptance: `TWO FINDINGS WERE PUBLISHED ON INSTRUMENTS A READER CANNOT RE-RUN, AND THAT THEY WERE PUBLISHED FIRST IS PART OF THE RECORD. (1) UNGATED-PRACTICE-AUDIT.11 states four mktemp call sites censused "over every tracked .sh/.py rather than a curated list", plus a 568,414 B figure for the regenerated map. (2) LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.31 states that the pre-corruption file at 0d44612 holds EXACTLY TWO occurrences of a heading string and that the insertion landed on the first. Both numbers are re-derivable in principle and neither has a tracked producer, which is section 7 item 3's own breach and which TOOLBOX.md section 9 already names locally -- "promote anything that outlives the slice". THE CHOICE IS PER FINDING AND BOTH OUTCOMES ARE LEGITIMATE. Promotion is right where a later leaf will re-run the number: the mktemp census is such a case by construction, because UNGATED-PRACTICE-AUDIT.11's own VERIFY WITH clause demands "the census re-runnable and floored". Re-labelling is right where the measurement is a one-time archaeological fact about a single commit that no future leaf re-measures -- and the standard permits it explicitly: a claim with a NAMED gap is usable, a claim with a hidden gap is the defect. Whichever is chosen, the reason is recorded. THE LANDED RECORDS MAY NOT BE REWRITTEN. Both acceptances are layer-B records; 0038 and 0031 forbid rewriting a landed byte and 0056 rules that a POINTER may be repaired additively while a CLAIM may not. So a promoted producer is cited by amendment or by the leaf that runs it, never by editing the sentence that published the number. IT MAY NOT quietly repair either breach without recording that the number was published before its producer existed -- the parent leaf names that prohibition and it is the whole point of the debt being registered. It may not complete either owning leaf: UNGATED-PRACTICE-AUDIT.11 and -2.31 stay pending and keep their own acceptances, which ask for far more than a producer. It may not fabricate a floor: a census promoted out of a transcript must fail loudly when its extractor matches nothing, or it re-imports the vacuity it was promoted to remove. VERIFY WITH: each of the two findings carrying either a tracked producer whose re-run reproduces the published number, or an explicit not-durable label in section 4 format naming the missing leg; the "published first" fact recorded; no landed byte of either owning acceptance rewritten; and check_doctrines.sh all 11 PASS.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `CLAIM-VERIFICATION-ADOPTION.1a` | `pending` | **The overlap decides the shape of everything after it.** Item 1's ruling is the *format* the other three leaves report under, and the table decides whether anything is minted at all — so a sweep run before it would have no agreed reporting contract to land in. |
| 2 | `CLAIM-VERIFICATION-ADOPTION.1b` | `pending` | The two census sweeps (§7 items 2 and 3). Item 3's subject is bounded and sized — **38 script-shaped files of 1,986** under `.cache/`; item 2's is not, and owes a scope decision before it owes a number. |
| 3 | `CLAIM-VERIFICATION-ADOPTION.1c` | `pending` | Fire every control (§7 item 4) — **27 executables**, several at 30–80 s. Its real subject is not the pass count but the class this tree already met twice: a control **RED on the unmutated tree that nothing re-runs**. |
| 4 | `CLAIM-VERIFICATION-ADOPTION.1d` | `pending` | The two leg-3 breaches. Last because `.1b`'s item-3 sweep **enumerates its subject**, and repairing before measuring would make that sweep report a number it had just changed. |
| — | `CLAIM-VERIFICATION-ADOPTION.1` | `active` | **Split into `.1a` / `.1b` / `.1c` / `.1d`.** Four deliverables in one `VERIFY WITH` clause, three of them sweeps whose subjects were **sized before the split** rather than after. The seed measurement in its Acceptance stays standing as the children's input. |

## Decisions

- `2026-08-15`: **Registered as its own tree rather than a leaf of `DOCTRINE-ENFORCEMENT-ADOPTION`.**
  Each portable architecture this repository adopts has its own tree, and this standard is the
  **fifth**, sibling to the doctrine-enforcement one rather than inside it: that standard asks
  *"is this rule enforced?"*, this one asks *"is this number earned?"* — the question that comes
  first, since a gate built on an unverified measurement enforces the wrong thing precisely.
- `2026-08-15`: **`.1` split into `.1a` / `.1b` / `.1c` / `.1d` — on measured breadth, not on a size
  feeling.** *PNT Selection Rules* step 5 permits a split as a leaf's honest outcome, and the reason
  is arithmetic rather than aesthetic: `.1`'s single `VERIFY WITH` clause names **four** deliverables,
  and three of them are sweeps whose subjects were sized *before* the split — **38** script-shaped
  files of **1,986** under `.cache/` (§7 item 3), **27** control executables at 30–80 s each
  (§7 item 4), and an *unbounded* published-constant population (§7 item 2) of which only one narrow
  subclass has a producer today. A leaf that cannot state its own denominator is not a slice, it is
  four.
- `2026-08-15`: **The order is a dependency, not a priority.** `.1a` first because §7 item 1's ruling
  is the **reporting format** the other three land in, and because the overlap table decides whether
  a twelfth doctrine is minted at all — a sweep run first would have nowhere agreed to publish.
  `.1d` last because `.1b`'s item-3 sweep **enumerates `.1d`'s own subject**: repairing the two
  untracked producers first would make that sweep report a population the same slice had just
  changed, which is the observer effect [`0055`](../decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md)
  and `TOOLBOX.md` §10 already record in three other instruments.
- `2026-08-15`: **The directive was missed at ramp-up and that is recorded rather than absorbed.**
  `§17` arrived in the session startup prompt beside `§14`–`§16`, all four of which were acted on
  except this one. It is **not self-enforcing**: unlike every doctrine in
  `scripts/check_doctrines.sh`, a policy referenced only from a startup prompt has nothing watching
  it, which is how it survived a full session under a green driver. That is this repository's own
  *rule-nothing-checks* anti-pattern applied to the instructions themselves.

## Open Questions

- Does the standard's **claim tag** (§5A) belong here at all? This repository publishes numbers
  inside task-leaf `Verification:` fields, which are prose by design and deliberately ungated
  (`COMMIT.md` item 2). A grep-able inline tag may be a genuine addition or may be a second
  mechanism for what the Verification Log already does — **now owned by `.1a`**, which must measure
  before deciding.
- **Is §7 item 4 a one-time sweep or a standing obligation?** The standard words it as an adoption
  step (*"fire every control"*), but the failure it catches — `control_authority_declarations.sh`
  sitting **RED on an unmutated tree** for an unknown number of commits, found only because a
  session ran it by hand — is a *recurring* class, and every one of these 27 executables is
  deliberately **outside** `scripts/check_doctrines.sh`. `.1c` measures the class; whether anything
  should watch it is a question `.1c` may register rather than answer, since
  [`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md) prefers removing the need
  over watching harder.

## Blockers

- None. The standard is readable, the seed measurement is taken, and nothing gates this leaf.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-15` | `CLAIM-VERIFICATION-ADOPTION.1` | **Size the subjects, then split.** `find .cache -type f` and its script-shaped subset; `git ls-files` for the control enumeration and the `--self-test` declarers; `python3 scripts/pinned_git_tally_census.py`; `python3 scripts/lane_frontier_census.py`; `bash scripts/check_doctrines.sh`; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py`; `bash scripts/check_markdown_tables.sh`. | **Split on measured breadth, per *PNT Selection Rules* step 5 — four deliverables in one `VERIFY WITH` clause, three of them sweeps whose subjects were sized first.** §7 item 3: **38** script-shaped files of **1,986** under `.cache/`, so it is a classification job, not a lookup. §7 item 4: **27** control executables (13 `control_*` · 11 `--self-test` · 3 `probe_`/`reverify_`), several at 30–80 s. §7 item 2: **unbounded as worded**, with one narrow subclass covered (**7** pinned magnitudes over a **62**-file universe, **56** reaching git) — so it owes a *scope* decision before a number. **The order is a dependency:** `.1a` first because item 1's ruling is the format the rest report in, `.1d` last because `.1b` **enumerates its subject** and repairing first would report a population the same slice had changed. **Nothing is minted, scored or swept here.** **One number was re-derived rather than carried** — `MEMORY.md` read **92.3 %** governance; the census now reports **43** workable / `Workflow` **35** / `Live-doc hygiene` **5** ⇒ **93.0 %**. It disagrees with the landed figure and the disagreement is *accounted for*, not asserted over (§4's auditor's asymmetry): **39 + 4 = 43**, **31 + 4 = 35**, the **+4** being this split's own leaves. All **11** doctrines PASS, no twelfth; frontier **0 violations** over **801** node records (**797** before); index-frontier **0 drift** over **21** rows; tables **3,317** rows clean. |
| `2026-08-15` | `CLAIM-VERIFICATION-ADOPTION` | Registration only. `CLAIM_VERIFICATION.md` read in full at its source path; `git grep -i` over this repository for prior adoption; `bash scripts/check_doctrines.sh`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/frontier_integrity.py`; `python3 scripts/live_doc_inventory.py --classify`; `python3 scripts/gen_task_index.py`. | **The directive was outstanding and untracked: `git grep -i` returns ZERO tracked files mentioning claim verification**, so `§17`'s *"if not already adopted"* had never been answered. Registered so the class is owned per [`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(f). **Nothing is claimed adopted by this commit** — the tree exists, the seed measurement is written down, and `.1` owes the overlap table and the five §7 sweeps. All **11** doctrines PASS; index-frontier **0 drift**; frontier **0 violations**. **Registering the tree re-priced the registry, and that side effect is disclosed rather than absorbed:** `docs/tasks/`'s measured p90 multiplicand went **15 → 14**, so `--partitions` demanded the target follow **23,552 → 22,528 B**, the implied density **65.8 → 64.7** and the unreachability bound **137,472 → 133,632 B** — a fixpoint of three iterations, each named by the mode rather than guessed. It also took **4 rows** of `control_partition_declarations.sh` (`A`/`B`/`E`/`V1`), all reporting `negative_control.sh` **exit 9 — the mutation never landed** rather than a false verdict; repointed, and the class registered as further evidence at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.26`. **And it surfaced a control that was ALREADY RED at `814e182`:** `control_authority_declarations.sh` measured **26 passed / 2 failed** on the unmutated tree before this commit — `G2b`/`G2f` pinned `docs/decisions/` `index_entries` at **68** against a live **70**, stale since `0069`/`0070` landed. Repointed; the suite is **31/0** and **28/0**. Nothing had observed it, these controls being deliberately outside the driver. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `CLAIM-VERIFICATION-ADOPTION.1` | `CLAIM-VERIFICATION-ADOPTION.1 — sized before it was split` | **The split IS the leaf's outcome** (*PNT Selection Rules* step 5), so `.1` becomes a container and its four children take the frontier. Its Acceptance — the seed measurement — is left standing **verbatim** as their input; nothing in it is restated in a child. |
| `CLAIM-VERIFICATION-ADOPTION.1` | `CLAIM-VERIFICATION-ADOPTION.1 — the fifth architecture, registered on a missed directive` | **Registration only — `.1` stays `pending` and is NOT completed by this commit.** The subject names `.1` because `.githooks/commit-msg` requires a `<TREE>.<step>` id, and the id **resolves**: the node record lands in this same commit, so it is in the domain `gen_task_index.py` publishes at this tree state — `-2.1`'s precedent, and the shape `WORK-UNIT-ID-DOMAIN-GAP.1` exists to examine. Opened on owner directive `§17`, missed at ramp-up on `2026-08-15` and found when the owner asked whether it had been applied. |

## Changelog

- `2026-08-15`: **`.1` split into `.1a` / `.1b` / `.1c` / `.1d`** — the leaf's honest outcome under
  *PNT Selection Rules* step 5, on breadth measured before the split: **38** script-shaped files of
  **1,986** under `.cache/` (§7 item 3), **27** control executables (§7 item 4), and an unbounded
  published-constant population (§7 item 2) with **7** pinned magnitudes covered over a **62**-file
  universe. `.1`'s Acceptance is untouched and stays the children's input.
- `2026-08-15`: Created on owner directive `§17`, after `git grep -i` measured **0** tracked files
  mentioning the standard. Seeded with this session's own three findings scored against the three
  legs — **two of them fail leg 3**, their producers being ad-hoc shell rather than tracked scripts.
