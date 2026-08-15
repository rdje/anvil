# CLAIM-PROSE-UNMEASURED: the adoption declined a gate on a population that excluded where its own defects landed

## Metadata

- Tree ID: `CLAIM-PROSE-UNMEASURED`
- Status: `done`
- Roadmap lane: Workflow / claim verification — the enforcement residue
- Created: `2026-08-16`
- Last updated: `2026-08-16`
- Owner: repo-local workflow — opened on an **owner challenge**, verbatim: *"What's the point in
  having a rule/policy if no one is interested in applying or respecting them."*

## Goal

Close, or honestly declare unclosable, the gap between `CLAIM_VERIFICATION.md` being **adopted**
and being **applied**: the standard governs every published number, and **nothing mechanically
reads the surface where this repository's own violations of it have actually landed.**

## The finding, mechanically

`CLAIM-VERIFICATION-ADOPTION.1a` declined a twelfth doctrine, and the argument was a measurement:
a narrow gate fires on **4 of 479 (0.8 %)** published claims and is blind to the **267 (55.7 %)**
naming no producer, while a wide gate cries wolf on those same 267. That reasoning is sound **for
the population it measured** — the `Verification:` field of every node in `docs/tasks/`, which is
what `scripts/claim_leg_census.py` reads.

**Every violation the adoption then committed landed somewhere else.** Within one session, after
the standard was adopted:

| # | The claim | Where it landed | How it was caught |
| --- | --- | --- | --- |
| 1 | *"wrong for the **eight days** nobody could check it"* — an interval with **no source in the working set**; the falsification leg (`.16b3` → corruption = **one** day) was run only after challenge | `0073` prose, `INDEX.md`, two task-leaf fields, **and a commit subject** | owner challenge |
| 2 | *"**all four** … none for the reason it was written to fail"* — false for one member, which exited at its **PRE guard**, i.e. exactly the reason that row exists | `0072` prose + the report to the owner | owner challenge |
| 3 | a correction whose evidence was a transcript in **`.cache/`** — §7 item 3's breach class, in a correction written after `.1f` disposed of four instances of it | `0072` prose | owner challenge |

**Three violations, zero caught by a mechanism.** All three were caught because a human asked
*"do you stand by that?"* — which is precisely the *"trust me"* compliance
`DOCTRINE_ENFORCEMENT.md` §1 exists to abolish, and precisely what `MEMORY_ARCHITECTURE.md` §12
names as the last anti-pattern: **a rule nothing checks is a rule nothing follows.**

**The ruling's flaw is one this repository already has a name for.** `.1a` chose a population,
measured it honestly, and ruled on it — while the defect's home was a surface that population
structurally excludes. That is *a number taken from a surface other than the one being reported*
([`0071`](../decisions/0071-a-provenance-tag-is-a-self-tick.md) §(d)), the defect the same record
names, **applied to the ruling that names it.**

## First measurement — floored, and the floor caught a broken extractor first

Subject: **duration and interval claims in layer-C prose**, the narrowest class all three
violations belong to and the one no census here reads.

- **The first run reported `0`.** `git grep -E` is POSIX ERE, where `\b` is not a word boundary,
  so the pattern matched nothing and returned a comfortable zero — the third instance this
  session of *a zero from an extractor that never ran* (`.1b`'s `0 of 464`; `.1f`'s greedy capture
  reading 4). It was caught by asserting the **known member** first.
- **Floored and re-measured with PCRE** (`2026-08-16`): **17 occurrences across 9 of 74** decision
  records. `git grep -ohP '(one|two|…|ten|[0-9]+)[ -](hour|day|week|month|year)s?' -- 'docs/decisions/0*.md'`
- **That population is small and tractable — nothing like the 55.7 % the decline rested on.** It
  is also **not uniformly bad**: `0057`'s *"seven weeks"* is a real interval re-derivable from
  git, so a blanket gate would cry wolf on a correct claim. The discriminator is the open
  question below, not an assumption.

## Non-Goals

- **Not a re-litigation of `.1a`'s decline.** That ruling stands *for its population*; this tree
  is about the population it did not reach. Nothing here re-statuses a closed leaf.
- **Not a licence to mint a doctrine reflexively.** `feedback_full_factorization` and
  [`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)'s *prefer removing the
  need over watching harder* both apply, and *"declined again, on a number"* is a legitimate
  outcome — provided the number is this population's, not another's.
- **Not a rewrite of any landed claim.** `0038`/`0031`/`0056`: corrections stay additive.

## Acceptance Criteria

- The population is measured by a **tracked, floored** producer — not by an ad-hoc grep, which
  has now failed once in this very tree.
- A discriminator is **tested** against it: which duration claims are re-derivable and which are
  not, with both directions demonstrated, so *cry-wolf* is a measurement rather than a worry.
- A ruling is recorded either way, in the standard's own §4 format, and **registered in
  `scripts/check_doctrines.sh` or explicitly declined with the number that decided it.**
- If declined, the residue is stated where a reader meets it — the honest form of *"this rule is
  not enforced"* is a written, owned statement, not silence.

## Task Tree

- ID: `CLAIM-PROSE-UNMEASURED`
  Status: `done`
  Goal: `Close or honestly declare unclosable the gap between the standard being adopted and being applied.`
  Children: `CLAIM-PROSE-UNMEASURED.0, CLAIM-PROSE-UNMEASURED.1`

- ID: `CLAIM-PROSE-UNMEASURED.0`
  Status: `done`
  Goal: `Register the finding with its three measured instances and the first population count, while the evidence is still in hand.`
  Acceptance: `Registration classifies and gates nothing. It must record the three violations with WHERE each landed and HOW each was caught, name the flaw in .1a's decline without re-statusing it, and carry a population number that survived a floor — per 0041 (f), the finding is written down by the session that has the evidence.`
  Verification: `DONE 2026-08-16. THREE VIOLATIONS OF THE ADOPTED STANDARD, ALL WITHIN ONE SESSION AND ALL IN LAYER-C PROSE, none caught by any mechanism -- each caught by the owner asking whether the claim was stood behind, which is the "trust me" compliance DOCTRINE_ENFORCEMENT.md section 1 exists to abolish. THE FIRST POPULATION MEASUREMENT FAILED AND WAS CAUGHT BY ITS OWN FLOOR: git grep -E is POSIX ERE where \\b is not a word boundary, so the pattern matched nothing and reported 0 -- the third zero-from-a-dead-extractor this session, after .1b's 0 of 464 and .1f's greedy capture reading 4. Asserting the KNOWN MEMBER first (0073 must contain a hit) tripped it; re-run with PCRE the population is 17 occurrences across 9 of 74 decision records. That is small and tractable and is NOT the 55.7 percent .1a's decline rested on, which is the whole point of this registration: the decline was correct for the Verification-field population and was never tested against this one. IT IS ALSO NOT UNIFORMLY BAD -- 0057's "seven weeks" is re-derivable from git -- so a blanket gate cries wolf and the discriminator is .1's question, deliberately not answered here. CHECKS: git grep -cP over the known member (floor, 7 hits) BEFORE the population count; git grep -ohP for the population; bash scripts/check_doctrines.sh all 11 PASS; python3 scripts/frontier_integrity.py 0 violations; python3 scripts/index_frontier_agreement.py 0 drift; python3 scripts/gen_task_index.py regenerated. WHAT IT DOES NOT CLAIM: the 17 is one predicate's reading of one narrow class, not the population of "numbers in prose", which is unbounded and is exactly why .1 owes a scope ruling before it owes a verdict; no claim is made that any of the 17 besides this session's own is wrong; and nothing here is gated -- registering a gap is not closing it.`
  Commit: `CLAIM-PROSE-UNMEASURED.0 — a rule nobody applies is the anti-pattern, not the exception`

- ID: `CLAIM-PROSE-UNMEASURED.1`
  Status: `done`
  Goal: `Rule on enforcement for claims published in layer-C prose: mint the check, or decline with THIS population's number and state the residue where a reader meets it.`
  Acceptance: `SCOPE FIRST, VERDICT SECOND -- .1b's discipline, and this class needs it more, because "a number in prose" is unbounded exactly as "a published constant" was. Name the population and what it excludes before counting anything. THE CANDIDATE DISCRIMINATOR IS ALREADY VISIBLE AND MUST BE TESTED IN BOTH DIRECTIONS: a duration claim is re-derivable when its two endpoints are commits or dated records (0057's "seven weeks" is), and is not when it names no endpoint at all (this session's "eight days" named none). A predicate over THAT -- does the sentence carrying an interval also name something a command can resolve? -- is the first thing to measure, and it must be shown to stay SILENT on 0057 and to FIRE on 0073 before it is worth proposing. IT MAY NOT mint a doctrine that cries wolf on correct claims: DOCTRINE_ENFORCEMENT.md section 9 records that a gate which cries wolf gets deleted, taking its real coverage with it. It may not extend claim_leg_census.py into this population without asking whether one instrument should read two surfaces, and it may not treat a lexical predicate over prose as strong -- 0055 (c) already measured what that is worth here. DECLINING AGAIN IS A LEGITIMATE OUTCOME and may be the right one; what is NOT legitimate is declining on the Verification-field number a second time. VERIFY WITH: a tracked floored producer for the population; the discriminator demonstrated silent on a correct interval and firing on an unsourced one; the ruling recorded in section 4 format; registered in check_doctrines.sh or declined with this population's own figure; and if declined, the residue written where a reader meets it rather than only in a decision record.`
  Verification: `DONE 2026-08-16. DECLINED, on THIS population's number, and recorded at 0075. SCOPE FIRST: the subject is a DURATION (quantity + time-unit) in tracked docs/decisions/*.md body prose; excluded and each with a reason -- fenced examples (an example is not a claim), the indefinite-article form ("a day later", idiom far more often than measurement), ISO dates (read only on the OTHER side of the predicate, as endpoints), docs/tasks/ (layer B, already owned) and every non-duration number (unbounded, no discriminator). THE OPEN QUESTION IS ANSWERED: two instruments, not one widened one -- a Verification: field is EXPECTED to name a producer so one that does not is a finding, while decision prose is argument where most sentences carry no number, so the same predicate over both would measure two things under one name; feedback_full_factorization forbids two mechanisms for ONE job, not one mechanism per job. THE POPULATION, RE-DERIVED WITH A TRACKED FLOORED PRODUCER: 18 claims across 8 of 74 records over 5,332 prose blocks -- NOT the 17 across 9 that .0 published, and .0's figure reproduces exactly under .0's own pattern, so the disagreement is the pattern and not the tree (the auditor's asymmetry discharged by accounting). THREE INDEPENDENT DEFECTS IN THAT PATTERN, NEARLY CANCELLING: writ+"ten days" in 0072:195 matched for want of a word boundary (false positive); sentence-initial "Seven weeks" in 0057:38 was missed for want of case-insensitivity (false negative, and it is THE MEMBER .0's OWN ARGUMENT RESTS ON); and "eight"/"days" WRAPPED ACROSS LINES 142-143 of 0073 was missed because git grep is line-wise (false negative -- BOOK-LINK-TARGETS' whole-file lesson in a third extractor). .0's floor could not have caught any of them: it asked "is the result non-zero?", which catches a DEAD extractor and is silent on a MISCALIBRATED one. A MEMBERSHIP FLOOR IS MINTED (each declared exemplar must contribute a hit; exemplars are swept parameters, rows F4/F4b). THE DISCRIMINATOR, BOTH DIRECTIONS: at paragraph scope 15 sourced / 3 unsourced, silent on 0057 and firing on 0073's seeded claim as the acceptance required. SCOPE IS A MEASUREMENT AND THE LEAF'S PROPOSED PHRASING LOSES -- at SENTENCE scope 13 of 18 fire INCLUDING 0057's correct claim, whose endpoint sits one sentence back, so a sentence-scoped gate cries wolf on day one; the opposite bound is equally live, since 0073's Consequences bullets carry no blank line and a blank-line-only splitter merges four bullets and silences the seeded defect by inheriting a neighbour's work-unit id. FOUR NUMBERS DECIDE THE DECLINE: (1) precision 1 of 3 -- one real defect, two firings on the sentence that RETRACTS it; (2) THE ONE THAT NEEDS NO HAND-CLASSIFICATION -- one clause is published VERBATIM TWICE in 0073, at lines 137 and 183, and gets OPPOSITE verdicts because 137's paragraph happens to mention -2.31 in an unrelated clause, so the predicate is reading neighbours and not claims; (3) 6 of 15 silences are coincidence, labelled as judgement rather than measurement; (4) the class covers 1 of the 3 registered violations, so it is blind to 66.7 percent -- 0071 (c)'s own test, applied to this population, returning a WORSE ratio than the one that declined the twelfth doctrine. And the single true positive is a landed layer-C record 0038/0031 forbid rewriting, so a gate would need a count+SHA-256 pin on the day it landed -- 0071 (c) bullet 3 verbatim. REGISTRY STAYS AT 11. CHECKS: python3 scripts/prose_interval_census.py --self-test 24/24 (S0 first; S1/S1b/S1c rebind .0's pattern in-process so both halves of the correction are proved live; S9 paragraph-silent vs sentence-FIRES; S10/S10b neuter list splitting; S12/S12b run the exemplars against the REAL files; F1-F5 five floors at exit 2 plus F4b proving the pin live); python3 scripts/prose_interval_census.py under both scopes; bash scripts/check_doctrines.sh all 11 PASS; python3 scripts/frontier_integrity.py 0 violations; python3 scripts/index_frontier_agreement.py 0 drift; python3 scripts/gen_task_index.py regenerated. WHAT IT DOES NOT CLAIM: not that prose claims are now watched -- they are not, and that is the point of the residue; not that the 18 is the population of "numbers in prose", which stays unbounded and unmeasured, and which is where the OTHER two registered violations live; not that any of the 15 silent claims is correct, only that nothing here fires on it; and the 6-of-15 coincidence figure is a hand classification over prose, explicitly labelled as judgement, which is why the ruling is carried by the verbatim-duplicate result instead.`
  Commit: `CLAIM-PROSE-UNMEASURED.1 — a proximity predicate is not an endpoint binding`

## Current Frontier

**None active — the tree is `done`.** Both leaves closed `2026-08-16`; the ruling is
[`0075`](../decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) and the
residue is published on three reader-facing surfaces. Nothing here is adopted by a successor.

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `CLAIM-PROSE-UNMEASURED.1` | `done` | Ruled `2026-08-16`: **DECLINED** on this population's own numbers — precision **1 of 3**, blind to **2 of 3** registered violations, and **one clause published verbatim twice receives opposite verdicts**. Registry stays at **11**. |
| — | `CLAIM-PROSE-UNMEASURED.0` | `done` | Registered `2026-08-16` on an owner challenge. **Three violations in one session, zero caught by a mechanism.** First population count **17 across 9 of 74** — corrected by `.1` to **18 across 8**, three extractor defects nearly cancelling. |

## Decisions

- `2026-08-16`: **Registered as its own tree rather than reopening `CLAIM-VERIFICATION-ADOPTION`.**
  That tree is `done` and its six leaves each closed on their own evidence; re-opening it to carry
  a defect discovered *after* closure would re-status landed work, which
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) §(c)
  forbids. The successor-tree shape is [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md)'s,
  applied to a finding instead of to a size limit.
- `2026-08-16`: **`.0`'s population figure is corrected ADDITIVELY, and the correction is a
  three-defect finding rather than a typo.** `.0` published *"17 occurrences across 9 of 74"*; the
  true figure under a word-bounded, case-insensitive, block-flattening extractor is **18 across
  8**. `.0`'s number reproduces exactly under `.0`'s own pattern, so the disagreement is the
  pattern — `CLAIM_VERIFICATION.md` §4's auditor's asymmetry discharged by accounting. The three
  defects nearly cancel, which is why nothing looked wrong, and the missed member is **the very
  record `.0`'s reasoning rests on**. `.0`'s landed bytes stay as they are
  ([`0038`](../decisions/0038-changes-md-position-repair-by-pointer.md),
  [`0031`](../decisions/0031-ssd-volume-exclusivity.md), the
  [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) treatment); this
  line and `0075` are the correction.
- `2026-08-16`: **The three violations are recorded as violations, not as "learnings".** Each names
  the surface it landed on and the fact that a human, not a gate, caught it. `0041` §(f) requires
  the finding be written by the session holding the evidence, and softening the label is how a
  measured breach becomes an anecdote.

## Open Questions

- ~~**Should one instrument read two surfaces, or should there be two?**~~ **ANSWERED at `.1`
  (`2026-08-16`): two.** A `Verification:` field is *expected* to name a producer, so one that
  does not is a finding; decision prose is argument, where most sentences carry no number at all,
  so one predicate over both surfaces would measure two different things under one name.
  `feedback_full_factorization` forbids two mechanisms for **one** job — not one mechanism per
  job. `claim_leg_census.py` keeps `docs/tasks/`; `prose_interval_census.py` takes
  `docs/decisions/`.
- **Left open deliberately, and owned by nobody yet:** the **non-duration** number in prose — a
  count, a share, a quantifier like *"all four"*. Two of this tree's three registered violations
  live there, it is unbounded, and `.1` found no discriminator for it. Stated as an open class
  rather than closed by silence; a future tree that wants it must start with its own scope ruling.

## Blockers

- None. Both leaves are closed and the ruling is recorded.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-16` | `CLAIM-PROSE-UNMEASURED.1` | `python3 scripts/prose_interval_census.py --self-test`; `python3 scripts/prose_interval_census.py` at both `--scope` values; `git grep -noP` over `docs/decisions/0*.md` under `.0`'s exact pattern and under the repaired one, and their `diff`; `bash scripts/check_doctrines.sh`; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py`. | **DECLINED, on this population's own number** — [`0075`](../decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md). Population re-derived at **18 claims across 8 of 74** records over 5,332 prose blocks; `.0`'s **17 across 9** reproduces exactly under `.0`'s own pattern, so **the pattern was the disagreement, not the tree**. **Three defects in it, nearly cancelling:** `writ`+`ten days` matched for want of `\|b`; sentence-initial `Seven weeks` missed for want of `(?i)` — **the member `.0`'s own argument rests on**; and `eight`⏎`days` **wrapped across `0073:142–143`** missed because `git grep` is line-wise. A count floor is blind to all three; a **membership floor** is minted and proved live in both directions (`F4`/`F4b`). Discriminator at paragraph scope **15 sourced / 3 unsourced**, silent on `0057` and firing on `0073` as required; at **sentence** scope — the phrasing the acceptance proposed — **13 of 18** fire **including `0057`'s correct claim**, so that scope cries wolf on day one. **The decline rests on four numbers and one of them needs no hand-classification: a clause published VERBATIM TWICE in `0073` (lines 137, 183) receives OPPOSITE verdicts**, because only its neighbours differ. Precision **1 of 3**; **6 of 15** silences coincidental (labelled judgement); the class covers **1 of the 3** registered violations ⇒ **66.7 % blind**, worse than the ratio that declined the twelfth doctrine. **Registry stays at 11**; residue published in `CLAIM_VERIFICATION.md`, `DOCTRINE_ENFORCEMENT.md` §9 and `TOOLBOX.md` §11. `--self-test` **24/24**; all **11** doctrines PASS; frontier **0 violations**; index-frontier **0 drift**. |
| `2026-08-16` | `CLAIM-PROSE-UNMEASURED.0` | `git grep -cP` over the known member as a **floor before any count**; `git grep -ohP` for the population; `git ls-files 'docs/decisions/0*.md'` for the denominator; `bash scripts/check_doctrines.sh`; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py`. | **Three violations of the adopted standard in one session, all in layer-C prose, and every one caught by an owner challenge rather than by a mechanism.** An unsourced interval reached `0073`, `INDEX.md`, two task-leaf fields **and a commit subject**; a *"none of them"* over-claim reached `0072` and the owner report; and a correction cited evidence sitting in `.cache/`. **The first population measurement returned `0` and was wrong** — `git grep -E` is POSIX ERE, so `\b` matched nothing — caught by asserting the known member first (**7** hits in `0073`). Re-measured with PCRE: **17 occurrences across 9 of 74** decision records, which is small and tractable and **is not the 55.7 %** `.1a`'s decline rested on. Not uniformly bad either: `0057`'s *"seven weeks"* is re-derivable, so the discriminator — not a blanket gate — is `.1`'s subject. All **11** doctrines PASS; frontier **0 violations**; index-frontier **0 drift**. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `CLAIM-PROSE-UNMEASURED.0` | `CLAIM-PROSE-UNMEASURED.0 — a rule nobody applies is the anti-pattern, not the exception` | Registration only. Gates nothing, re-statuses nothing, and mints no doctrine — `.1` owns the ruling. |
| `CLAIM-PROSE-UNMEASURED.1` | `CLAIM-PROSE-UNMEASURED.1 — a proximity predicate is not an endpoint binding` | The ruling: **declined**, decision `0075`, plus the tracked producer, the residue on three surfaces, and an additive correction to `.0`'s own population figure. Mints no doctrine; **registry stays at 11**. |

## Changelog

- `2026-08-16`: Created on an owner challenge — *"What's the point in having a rule/policy if no
  one is interested in applying or respecting them."* The answer this tree records is that the
  standard was adopted as prose over one population and left with **zero** enforcement over the
  one where its violations actually landed, and that three such violations followed inside a
  single session.
- `2026-08-16`: Closed at `.1`. The answer the tree set out to produce is the **negative** branch
  its own Goal named — *honestly declare unclosable* — and it is declared with numbers rather
  than with a shrug: **18** claims, **1 of 3** precision, **66.7 %** blind to its own defect
  class, and a predicate that gives **two verbatim copies of one sentence opposite verdicts**.
  The residue is written on the three surfaces a reader arrives at, not only in
  [`0075`](../decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md).
