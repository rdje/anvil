# CLAIM-PROSE-UNMEASURED: the adoption declined a gate on a population that excluded where its own defects landed

## Metadata

- Tree ID: `CLAIM-PROSE-UNMEASURED`
- Status: `active`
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
  Status: `active`
  Goal: `Close or honestly declare unclosable the gap between the standard being adopted and being applied.`
  Children: `CLAIM-PROSE-UNMEASURED.0, CLAIM-PROSE-UNMEASURED.1`

- ID: `CLAIM-PROSE-UNMEASURED.0`
  Status: `done`
  Goal: `Register the finding with its three measured instances and the first population count, while the evidence is still in hand.`
  Acceptance: `Registration classifies and gates nothing. It must record the three violations with WHERE each landed and HOW each was caught, name the flaw in .1a's decline without re-statusing it, and carry a population number that survived a floor — per 0041 (f), the finding is written down by the session that has the evidence.`
  Verification: `DONE 2026-08-16. THREE VIOLATIONS OF THE ADOPTED STANDARD, ALL WITHIN ONE SESSION AND ALL IN LAYER-C PROSE, none caught by any mechanism -- each caught by the owner asking whether the claim was stood behind, which is the "trust me" compliance DOCTRINE_ENFORCEMENT.md section 1 exists to abolish. THE FIRST POPULATION MEASUREMENT FAILED AND WAS CAUGHT BY ITS OWN FLOOR: git grep -E is POSIX ERE where \\b is not a word boundary, so the pattern matched nothing and reported 0 -- the third zero-from-a-dead-extractor this session, after .1b's 0 of 464 and .1f's greedy capture reading 4. Asserting the KNOWN MEMBER first (0073 must contain a hit) tripped it; re-run with PCRE the population is 17 occurrences across 9 of 74 decision records. That is small and tractable and is NOT the 55.7 percent .1a's decline rested on, which is the whole point of this registration: the decline was correct for the Verification-field population and was never tested against this one. IT IS ALSO NOT UNIFORMLY BAD -- 0057's "seven weeks" is re-derivable from git -- so a blanket gate cries wolf and the discriminator is .1's question, deliberately not answered here. CHECKS: git grep -cP over the known member (floor, 7 hits) BEFORE the population count; git grep -ohP for the population; bash scripts/check_doctrines.sh all 11 PASS; python3 scripts/frontier_integrity.py 0 violations; python3 scripts/index_frontier_agreement.py 0 drift; python3 scripts/gen_task_index.py regenerated. WHAT IT DOES NOT CLAIM: the 17 is one predicate's reading of one narrow class, not the population of "numbers in prose", which is unbounded and is exactly why .1 owes a scope ruling before it owes a verdict; no claim is made that any of the 17 besides this session's own is wrong; and nothing here is gated -- registering a gap is not closing it.`
  Commit: `CLAIM-PROSE-UNMEASURED.0 — a rule nobody applies is the anti-pattern, not the exception`

- ID: `CLAIM-PROSE-UNMEASURED.1`
  Status: `pending`
  Goal: `Rule on enforcement for claims published in layer-C prose: mint the check, or decline with THIS population's number and state the residue where a reader meets it.`
  Acceptance: `SCOPE FIRST, VERDICT SECOND -- .1b's discipline, and this class needs it more, because "a number in prose" is unbounded exactly as "a published constant" was. Name the population and what it excludes before counting anything. THE CANDIDATE DISCRIMINATOR IS ALREADY VISIBLE AND MUST BE TESTED IN BOTH DIRECTIONS: a duration claim is re-derivable when its two endpoints are commits or dated records (0057's "seven weeks" is), and is not when it names no endpoint at all (this session's "eight days" named none). A predicate over THAT -- does the sentence carrying an interval also name something a command can resolve? -- is the first thing to measure, and it must be shown to stay SILENT on 0057 and to FIRE on 0073 before it is worth proposing. IT MAY NOT mint a doctrine that cries wolf on correct claims: DOCTRINE_ENFORCEMENT.md section 9 records that a gate which cries wolf gets deleted, taking its real coverage with it. It may not extend claim_leg_census.py into this population without asking whether one instrument should read two surfaces, and it may not treat a lexical predicate over prose as strong -- 0055 (c) already measured what that is worth here. DECLINING AGAIN IS A LEGITIMATE OUTCOME and may be the right one; what is NOT legitimate is declining on the Verification-field number a second time. VERIFY WITH: a tracked floored producer for the population; the discriminator demonstrated silent on a correct interval and firing on an unsourced one; the ruling recorded in section 4 format; registered in check_doctrines.sh or declined with this population's own figure; and if declined, the residue written where a reader meets it rather than only in a decision record.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `CLAIM-PROSE-UNMEASURED.1` | `pending` | **Next.** The ruling — mint or decline, but on **this** population's number. The discriminator to test first is *does the sentence carrying an interval name an endpoint a command can resolve?*, shown silent on `0057` and firing on `0073`. |
| — | `CLAIM-PROSE-UNMEASURED.0` | `done` | Registered `2026-08-16` on an owner challenge. **Three violations in one session, zero caught by a mechanism.** First population count: **17 across 9 of 74** — after its own first measurement returned a broken `0`. |

## Decisions

- `2026-08-16`: **Registered as its own tree rather than reopening `CLAIM-VERIFICATION-ADOPTION`.**
  That tree is `done` and its six leaves each closed on their own evidence; re-opening it to carry
  a defect discovered *after* closure would re-status landed work, which
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) §(c)
  forbids. The successor-tree shape is [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md)'s,
  applied to a finding instead of to a size limit.
- `2026-08-16`: **The three violations are recorded as violations, not as "learnings".** Each names
  the surface it landed on and the fact that a human, not a gate, caught it. `0041` §(f) requires
  the finding be written by the session holding the evidence, and softening the label is how a
  measured breach becomes an anecdote.

## Open Questions

- **Should one instrument read two surfaces, or should there be two?** `claim_leg_census.py` walks
  `docs/tasks/` node fields. The natural cheap move is to widen it to `docs/decisions/`; the
  natural objection is that the two surfaces have different contracts — a `Verification:` field is
  *expected* to name a producer, while decision prose is argument, where most sentences carry no
  number at all. `.1` owns this and must answer it before widening anything.

## Blockers

- None. The population is measurable, the discriminator is nameable, and nothing gates `.1`.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-16` | `CLAIM-PROSE-UNMEASURED.0` | `git grep -cP` over the known member as a **floor before any count**; `git grep -ohP` for the population; `git ls-files 'docs/decisions/0*.md'` for the denominator; `bash scripts/check_doctrines.sh`; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py`. | **Three violations of the adopted standard in one session, all in layer-C prose, and every one caught by an owner challenge rather than by a mechanism.** An unsourced interval reached `0073`, `INDEX.md`, two task-leaf fields **and a commit subject**; a *"none of them"* over-claim reached `0072` and the owner report; and a correction cited evidence sitting in `.cache/`. **The first population measurement returned `0` and was wrong** — `git grep -E` is POSIX ERE, so `\b` matched nothing — caught by asserting the known member first (**7** hits in `0073`). Re-measured with PCRE: **17 occurrences across 9 of 74** decision records, which is small and tractable and **is not the 55.7 %** `.1a`'s decline rested on. Not uniformly bad either: `0057`'s *"seven weeks"* is re-derivable, so the discriminator — not a blanket gate — is `.1`'s subject. All **11** doctrines PASS; frontier **0 violations**; index-frontier **0 drift**. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `CLAIM-PROSE-UNMEASURED.0` | `CLAIM-PROSE-UNMEASURED.0 — a rule nobody applies is the anti-pattern, not the exception` | Registration only. Gates nothing, re-statuses nothing, and mints no doctrine — `.1` owns the ruling. |

## Changelog

- `2026-08-16`: Created on an owner challenge — *"What's the point in having a rule/policy if no
  one is interested in applying or respecting them."* The answer this tree records is that the
  standard was adopted as prose over one population and left with **zero** enforcement over the
  one where its violations actually landed, and that three such violations followed inside a
  single session.
