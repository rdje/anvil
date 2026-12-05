---
id: owner-standing-directives-recorded-in-layer-c
title: The owner's standing directives are **recorded here**, in layer C, not in the resume pointer — thirteen citations across nine decision records pointed at `MEMORY.md`, which is overwrite-only with a hard cap, so the directive that says *"if you just record it in `MEMORY.md` it will be lost there"* was itself parked in `MEMORY.md`
answers:
  - "what are the owner's standing directives for this project"
  - "must every defect be owned by a task tree"
  - "should I ask the owner or decide autonomously"
  - "what does DECIDE DON'T ASK mean and when do I escalate anyway"
  - "when am I allowed to stop and ask the owner a question"
  - "is it enough to record a finding in MEMORY.md"
  - "where is the owner directive that a defect is only handled if a task-tree owns it"
  - "may an agent delete or migrate ~/Documents/github"
  - "which directories are excluded from every audit"
  - "where do the standing directives live now that MEMORY.md points at them"
  - "why is a directive not recorded in the resume pointer"
  - "how often should I push to the remote"
  - "what is the push cadence for this project"
  - "how many unpushed commits are acceptable"
  - "should I push after every commit or after a batch"
  - "is the push cadence mechanically enforced"
  - "must I check that CI passed after pushing"
  - "what do I do when GitHub CI fails after a push"
  - "is a push finished when the commits land"
  - "how do I surface a decision I have already made"
  - "should I offer to reverse a decision I already decided"
  - "is your call a valid callout label"
  - "does DECIDE DONT ASK apply to how I report as well as what I choose"
  - "am I qualified to make this scope call"
  - "may MEMORY.md hold anything besides the resume pointer"
  - "what did the owner direct about MEMORY.md size"
  - "may the API change before the first release"
date: 2026-07-31
status: accepted
tags: [owner-directive, workflow, task-tree, memory-architecture, provenance, autonomy, audit, north-star]
reverify: "(set -o pipefail; git grep -lE "DECIDE, DON'T ASK|DEFECT IS ONLY HANDLED" -- docs/decisions/ | wc -l); echo citing-records-exit=$?; grep -qE "DECIDE, DON'T ASK|DEFECT IS ONLY HANDLED" MEMORY.md && echo "BREACH: a standing directive is back in layer A" || echo "ok: layer A carries no directive text"; echo layer-a-exit=$?   # AMENDED 2026-08-29 by REVERIFY-EXECUTABILITY.4b, replacing this field outright on the 0030 precedent and non-silently per 0056. THREE DEFECTS IN ONE LINE, and the second was hidden behind the first. ONE, the pattern was delimited with BACKSLASH-ESCAPED QUOTES, which are only delimiters if something applies YAML double-quoted-scalar unescaping first — and NOTHING in this repository does. Unescaped, the apostrophe in DON'T opened a single-quoted region that never closed, so bash refused the whole line. TWO, THE PROSE ARROW WAS A REDIRECT, and repairing ONE is what would have exposed it: with the escapes removed and nothing else changed, this line CREATES A FILE NAMED the in the reader's working directory — reproduced in a sandbox at REVERIFY-EXECUTABILITY.4a, 24 bytes of wc output, because bash reads the arrow as a word and a redirect and hands wc the following words as filenames. That is the class REVERIFY-EXECUTABILITY.11 owns, and this was the ONE field of .4's thirteen that it applied to. THREE, wc ALWAYS EXITS 0, so a git grep that matched nothing reported a clean run; the pipefail is scoped to a SUBSHELL so pasting this does not change the reader's own shell options, and it is CONTROLLED — against a pattern nothing matches the leg exits 1 rather than 0. EVERY LEG IS BEFORE THIS COMMENT, because a reverify: is ONE LINE and a shell comment runs to end of line. THE CLAIM IS UNCHANGED: the prose that used to sit in the command region said these directives are cited BY DECISION RECORDS, where before this record they were cited from MEMORY.md — an overwrite-only file with a hard line cap. That second half is now a LEG rather than a sentence, which is what makes it re-checkable. THE STABLE CLAIMS, which are what an annotation is for (0114): the citing-record count is NON-ZERO, and layer A carries NO directive text. DATED OBSERVATION, never an expectation: on 2026-08-29 the count reads 14. Do NOT pin it — it rises with every record that cites a standing directive."
evidence: MEMORY.md (the pre-move text, verbatim below; measured 2,696 B across 9 lines at e4b4fd5); docs/decisions/0032-emit-surface-interaction-gate.md:440 and 0035:324 (two of the four records citing "`MEMORY.md` standing directives, `2026-07-30`"); docs/decisions/0033-shadow-enumeration-classification.md:405 and 0034:373 (the "Owner doctrine" citations); MEMORY_ARCHITECTURE.md §3 (layer A is overwritten each update with a hard size cap) and §6; docs/decisions/0031-ssd-volume-exclusivity.md (the four directives that were ALREADY recorded in layer C and are pointed at rather than restated); docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md §4 (the measurement that 65 % of MEMORY.md is layer-C content). Counts re-derived 2026-07-31 at 85e4b7f.
---

# 0041 - The owner's standing directives, recorded in layer C

- Date: 2026-07-31
- Status: accepted
- Tree: `OVERFLOW-DESTINATION-INSTRUMENTATION.5a`
- Provenance: **owner directives, dated below.** Cited by **owner + date**, never by a harness
  bootstrap file — a rule that binds every author must not appear to rest on what one harness was
  told (`README-POLICY-PROVENANCE.1`).
- **Amended `2026-08-01`** — see §(e): two new dated owner statements extending §(b)
  from decision time to **disclosure** time. The originals below are untouched.
- **Amended `2026-08-19`** — see §(h): `MEMORY.md` holds the pointer and nothing else,
  and that must be mechanical. The originals below are untouched.
- Relocation authorised by the owner on `2026-07-31` (*"OK then to relocate"*), in response to the
  measurement in [`0040`](0040-overflow-destination-classification-and-the-unmeasured-axis.md) §4.

## Context

[`0040`](0040-overflow-destination-classification-and-the-unmeasured-axis.md) §4 measured that
**65 % of `MEMORY.md` is layer-C content living in layer A**, invisible to that file's line cap
because it is written as 23 very long lines. `## Standing directives` is 2,696 bytes of it.

Measuring *why that matters* produced something sharper than a size problem.

**Thirteen citations across nine decision records point at these directives, and four of them
name their location literally as `(MEMORY.md standing directives, 2026-07-30)`.** `MEMORY.md` is
layer **A**: `MEMORY_ARCHITECTURE.md` §3 defines it as **overwritten** on each update with a hard
size cap, and §6 states the rule as *"Overwrite, don't append — it always describes now, never
the journey."* So nine decision records were citing, as durable provenance, a file the standard
guarantees will be overwritten.

The first directive below says exactly this, in the owner's own words — *"If you just record in
`MEMORY.md` it will be lost there."* **The directive warning against parking things in the resume
pointer was itself parked in the resume pointer**, and it is the most-cited one in the project.
That is not irony worth a sentence; it is the failure mode operating on its own statement, and it
is why this record exists rather than a size trim.

### What was already in layer C, and is therefore pointed at rather than restated

Four of the seven entries in that section were **already fully recorded** in
[`0031`](0031-ssd-volume-exclusivity.md) — not merely mentioned, but stated with the owner's
verbatim quotes:

| directive | recorded at |
| --- | --- |
| **Never rewrite history** — no `rebase` / `--amend` of landed commits / `reset --hard` / `filter-branch` / force-push; `CHANGES.md` + `DEVELOPMENT_NOTES.md` never retro-edited | `0031` (the owner quote *"Keep it raw, keep honest, so that people can follow the whole history"*, and the explicit prohibitions) |
| **The SSD is the only project volume** | `0031` — the whole record |
| **Shared means shared — use it, never duplicate** (`~/.cargo`, `~/.rustup`, `/opt/homebrew`; `CARGO_HOME`/`RUSTUP_HOME` at defaults) | `0031`, with the owner's verbatim clarification of `2026-07-29` |
| **Harness runtime files belong to the harness** — never depend on them; redirect real output to `.cache/scratch/` | `0031`, stated as an honest limit |

Their copies in `MEMORY.md` were therefore **shadows under [`0033`](0033-shadow-enumeration-classification.md)**
— derivable from `0031`, growth-coupled to it, and silent on divergence — and are repaired at
rung **R1** by a pointer, not reproduced here. Restating them would be the second copy this
project's own doctrine forbids.

The **three** below had no layer-C home at all. They are recorded now, **verbatim**.

## Decision

> **These are owner-set standing directives. Violating them is worse than not shipping.** They are
> recorded verbatim; an agent may relocate and point at them, and may **never** reword them.

### (a) A DEFECT IS ONLY HANDLED IF A TASK-TREE OWNS IT

**Owner-set, `2026-07-30`.** In the owner's words:

> *"If you just record in `MEMORY.md` it will be lost there."*

Correct, and mechanical: layer A is **overwrite-only with a hard cap**, so a finding parked there
is queued for deletion by the next state refresh. **Surfacing a finding is step one; opening the
tree is step two, in the same turn.** Never leave a defect in the resume pointer, a commit
message, or prose alone.

*Applies to itself:* a finding recorded in a decision record but not in a task tree is parked the
same way — nothing re-reads a landed record looking for outstanding work. `OVERFLOW-DESTINATION-INSTRUMENTATION.6`
was opened for exactly that reason.

### (b) DECIDE, DON'T ASK

**Owner-set, `2026-07-30`.** In the owner's words:

> *"You are an elite coder and you know the roadmap and the objectives of ANVIL, so take SOTA and
> signoff-level decisions whenever you can."*

Pick the next work unit, narrow or supersede a decision record, choose the mechanism —
autonomously, and **record the reasoning where it survives**. Escalate only when proceeding under
any assumption would be unsafe or would make the work useless if wrong.

**Surfacing a finding is still mandatory; turning it into a question is not.** The two halves are
independent: the directive removes the *question*, never the *disclosure*.

### (c) `~/Documents/github` is owner-owned

**Owner-set.** It holds the pre-move checkouts. **No agent deletes or migrates it; the owner
removes it themselves.** It is excluded from every audit.

This is the one directive of the three that constrains an *action* rather than a *judgement*, and
it is the one most likely to be violated by a well-meaning cleanup sweep — which is why it is
recorded beside the other two rather than left as a line in a file that gets overwritten.

### (d) The push cadence is every 200 commits

> **Superseded in part by §(d.2) (`2026-08-11`) and again by §(d.5) (`2026-08-28`): the number is
> now 300, and the owner has stated it will not move again.** Everything else in this
> section — why it is layer C, why it is not gated, and *"neither push nor re-raise it"* below the
> threshold — is unchanged and still governs. The paragraph below is left exactly as written,
> because `MEMORY_ARCHITECTURE.md` §10 supersedes rather than mutates, and because §(d)'s value was
> never the number alone: it is that **105 unpushed commits were explicitly judged acceptable**, a
> dated fact a rewrite would destroy.

**Owner-set, `2026-08-01`, verbatim: *"The push cadence is every 200 commits."*** Stated in answer
to an agent that had surfaced 105 unpushed commits as a durability risk — so the recorded fact is
not merely the number but that **105 was explicitly judged acceptable**, and an agent below the
threshold should neither push nor re-raise it.

**Why this is layer C and not a line in `COMMIT.md`.** It is an *owner preference*, not a workflow
step, and it resolves a question the project's own documents leave open in both directions:
`MEMORY_ARCHITECTURE.md` §8 says *"push regularly"* without a number, and `COMMIT.md`'s nine
workflow steps **never mention pushing at all**. A cadence recorded only inside a workflow step
would also be re-derived every time a session asked *"is 105 a lot?"* — which is precisely the
archaeology layer C exists to eliminate. `COMMIT.md` gains a **pointer** here, not a copy
(`feedback_full_factorization`: one mechanism, never two).

**It is deliberately NOT mechanically gated, and the reason is stated rather than left implicit**
(`DOCTRINE_ENFORCEMENT.md` §9). A check is *technically* available and needs no network —
`git rev-list --count origin/main..HEAD` reads the last-known remote ref locally. It is not built
because a cadence is an owner **preference about risk appetite**, not an invariant of the
repository: the correct threshold is a judgement the owner has now made once and may revise, and a
gate that blocked a commit over it would convert a preference into a rule the owner never asked
for. Registering a doctrine is a deliberate act (`OVERFLOW-DESTINATION-INSTRUMENTATION.7` applied
the factorization test explicitly rather than waving it through); this does not clear that bar
today. **If the count is ever missed in practice, that is the evidence that changes the answer** —
and the check is one line when it is wanted.

#### (d.1) Amendment `2026-08-08` — the cadence admits an owner-granted exception, and **200 is unchanged**

**Owner-set, `2026-08-08`, verbatim: *"ok push then, but normally the push cadence shall be 200
commits. So this particular commit at 196 commits is exceptional."*** Recorded because a push below
the threshold is visible in the reflog forever, and a future session that finds one without this
note has exactly two readings available — *the cadence changed* or *someone broke the rule* — and
both are wrong.

**The measured count at authorization was 195**, not 196 (`git rev-list --count origin/main..HEAD`
at `9fa9369`); the agent had reported 196 through an arithmetic slip and the owner authorized
against that figure. The discrepancy changes nothing about the grant and is recorded rather than
quietly fixed, because §(d)'s whole value is that the *number* is trustworthy.

**The ground, and it is narrow.** `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b` deletes `CHANGES.md`
outright. Retention then rests on the git version object, which
[`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../../LIVE_DOCUMENT_SIZE_CONTAINMENT.md) calls *"a conditional
retention mechanism, not a self-proving archive"* and requires to carry *"an explicit
reachability/backup guarantee."* With every object on one machine that guarantee **cannot be written
truthfully**, so the push is not a durability preference here — it is the **precondition of a
sentence the archive descriptor has to contain.**

**What this does NOT license.** The cadence stays **200**. This is not a new threshold, not a
standing exemption for migrations, and not a licence to re-raise the count when it is merely large —
§(d)'s *"neither push nor re-raise it"* stands unchanged for every ordinary case. The exception is
one grant, on one date, for one leaf, because a doctrine required a factual claim the tree could not
otherwise support.

> **The sentence above — *"the cadence stays 200"* — was true on `2026-08-08` and is superseded by
> §(d.2).** It is preserved rather than corrected: its job was to stop *that* grant being read as a
> new threshold, and it did that job. A revision arriving three days later by a separate owner
> directive is not the drift this paragraph was guarding against, and editing it would erase the
> guard along with the number.

#### (d.3) Grant `2026-08-28` — a second below-threshold push, delegated rather than specified, and **250 is unchanged**

**Owner-set, `2026-08-28`, verbatim: *"about the call, it is yours to make but it got to be sota,
signoff and production-grade."*** Recorded for §(d.1)'s reason and no other: a push below the
threshold is visible in the reflog forever, and a future session that finds one without a note has
exactly two readings available — *the cadence changed* or *someone broke the rule* — and both are
wrong.

**The measured count at authorization was 5**, at `2ef431c` (`git rev-list --count
origin/main..HEAD`). Far below 250, and deliberately so.

**This grant has a different SHAPE from §(d.1)'s and the difference is the point.** §(d.1) was the
owner authorizing a *specific* push. This one delegates the *decision*, which is a grant of
authority rather than of an act — so what makes it legitimate is not that permission was given but
that the ground was stated and is checkable. It is recorded verbatim above so a later reader can
judge the delegation rather than infer it.

**The ground, and it is narrow.** `CI-GATE-HEALTH.15`, `.16` and `.17` each repaired a defect whose
**only** oracle is a run on GitHub's own runner:
[`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md) establishes that a clone
structurally cannot read CI's verdict, so a locally-proved CI repair is *unverified by
construction*. `.18` exists to read that verdict and was registered `pending` precisely because
nothing else owned the act. Without a push it stays blocked for roughly 246 commits, during which
`Action self-test` — **failure on 6 of 6 runs in its entire recorded history**, `2026-06-21`
onward — and `release.yml`'s first `v*` tag both stay unverified, and the un-bypassable layer's
own repair stays unconfirmed. Landing a repair and leaving its verification to whoever notices is
the unowned obligation §(f) refuses, and it is the exact mechanism by which E4 stayed dark for nine
weeks.

**What this does NOT license.** The cadence stays **250**. This is not a new threshold, not a
standing exemption for CI work, and not licence to re-raise the count when it is merely large —
§(d)'s *"neither push nor re-raise it"* stands unchanged for every ordinary case. The narrowness is
the same as §(d.1)'s: one grant, one date, for repairs whose verification cannot be obtained any
other way.

> **The number in the sentence above is superseded by §(d.5) (`2026-08-28`): it is now 300.** What
> it says about the *grant's narrowness* is unchanged and still governs.

#### (d.2) Amendment `2026-08-11` — the cadence is now **250 commits**

> **Superseded by §(d.5) (`2026-08-28`): the number is now 300, and the owner has stated the mark
> will not move again.** This section is left exactly as written, for its own reason: it is the
> dated record of what was true between `2026-08-11` and `2026-08-28`, and its *method* — amend
> rather than mutate, check the copies rather than assume them — is what §(d.5) follows.

**Owner-set, `2026-08-11`, verbatim: *"Change the push cadence to 250 commits."*** Recorded here,
in the same section as the number it replaces, because that is where every reader and every future
session already looks: `COMMIT.md` step 10 holds a **pointer** to §(d) and no copy, so this
amendment reaches it with no second edit — the `feedback_full_factorization` design working exactly
as §(d) intended.

**The threshold is 250 from this date.** Below it, §(d)'s rule is unchanged and still binding:
**neither push nor re-raise it.** The exception mechanism of §(d.1) is likewise unchanged — a
below-threshold push still needs an explicit owner grant, recorded on the date it is given.

**Why an amendment and not an edit.** §(d) and §(d.1) are dated records of what was true when they
were written, and `MEMORY_ARCHITECTURE.md` §10 requires superseding rather than mutating for exactly
this case. Rewriting `200 → 250` in place would have destroyed two facts that are still load-bearing
and are not about the number: that **105 unpushed commits were explicitly judged acceptable** (§(d)),
and that the `2026-08-08` push at **195** was an authorized exception rather than a broken rule
(§(d.1)). A future session reading the reflog needs both. Forward pointers are added at the head of
each superseded claim so no reader can meet the stale number without meeting this one —
[`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)'s *pointer repaired additively, claim
left intact.*

**Still deliberately not gated**, for §(d)'s own reason and with no new argument: a cadence is an
owner preference about risk appetite, and this revision is itself the demonstration — the number
moved by directive, which is precisely what a mechanical gate would have made expensive. The count
remains `git rev-list --count origin/main..HEAD`.

**Copies checked rather than assumed.** `200 commits` appears in three tracked files:
this record (the authority, amended here), `docs/decisions/INDEX.md` (a **live index, and it did
carry the number** — its `0041` entry quotes directive (d) verbatim, so it is amended in the same
commit with the same superseding pointer. Recorded because the first draft of this paragraph
asserted the index was clean *before* grepping it: a copy you have not looked at is a copy you
are guessing about, which is the shadow `0033` exists to remove), and
`docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md`
(**layer-B history, deliberately not retro-edited** per `docs/TASK_TREE.md`'s own note — it records
what the owner said on `2026-08-01`, which is still exactly what the owner said).

#### (d.4) Grant `2026-08-28` — an OWNER-INITIATED below-threshold push to repair a red backstop, with a stated EXPIRY, and **250 is unchanged**

**Owner-set, `2026-08-28`, verbatim: *"I noticed that you pushed 4 times this morning and they all
failed. Please gh analyze the issue(s) causing this and fix it/them once and for all."*** and, in
the same exchange: *"When that push GitHub CI is green you'll then to resume the current push
cadence, which is, if I am mistaken every 200 or 300 commits. The additional pushes you are doing
right now are just exceptional."*

Recorded for §(d.1)'s reason and no other: a push below the threshold is visible in the reflog
forever, and a future session that finds one without a note has exactly two readings available —
*the cadence changed* or *someone broke the rule* — and both are wrong.

**The measured count at authorization was 9**, at `56df27d` (`git rev-list --count
origin/main..HEAD`).

**This grant has a third SHAPE, and the difference is again the point.** §(d.1) authorized a
specific push; §(d.3) delegated the decision. This one is **owner-initiated** — the owner observed
the red runs and directed the repair — and it is the first to carry an **explicit expiry**: *when
that push's CI is green*, the cadence resumes. **That condition is met.** Run `33151056353` at
`56df27d` concluded **success**, so this grant is **spent**, and §(d)'s rule governs again from
this line: below 250, neither push nor re-raise it.

**The owner asked what the number is, and it is answered from the record rather than from anyone's
memory: 250.** §(d) set 200 on `2026-08-01`; §(d.2) moved it to 250 on `2026-08-11`. The
recollection of *"200 or 300"* is exactly the reading §(d.2)'s forward pointers exist to prevent,
and it is worth recording that the ambiguity was felt by the **owner** and not only by a session —
which is evidence the pointers are load-bearing, not decoration.

**The finding this grant surfaced, stated here because it is about the cadence itself and is NOT
acted on.** All four failed runs had **three** root causes, and **every one of the three repairs
already existed locally and unpushed** — `.15`'s `fetch-depth: 0`, `.16`'s tracked `Cargo.lock`,
`.19`'s clippy repair and pin. Nothing was undiagnosed; the fixes sat behind the cadence while
origin stayed red and the tree that owns CI health believed it was repairing it. **A cadence tuned
to suppress ordinary push noise also delays a repair to the gate itself, and a red backstop is not
noise.** A candidate revision — *push immediately, regardless of count, when the last run at
`origin/main` is red and the local branch contains its repair* — is **surfaced and not enacted**:
§(d) is explicit that the threshold is an owner preference about risk appetite, and a session may
not revise it. If the owner adopts it, it belongs here as §(d.5).

**What this does NOT license.** The cadence stays **250**. This is not a new threshold, not a
standing exception for CI work, and not a licence to push whenever a run is red — the grant was
owner-initiated, scoped to one repair, and has expired.

> **The number in the sentence above is superseded by §(d.5) (`2026-08-28`): it is now 300.** What
> the sentence says about the *grant* is unchanged and still governs — it was scoped, and it expired
> when the run went green.

#### (d.5) Amendment `2026-08-28` — the cadence is **300 commits**, and the owner has declared the mark SETTLED

**Owner-set, `2026-08-28`, verbatim: *"Ok now set the push cadence to every 300 commits. after that
I won't move the mark again, it is high enough."***

**The threshold is 300 from this date.** Below it, §(d)'s rule is unchanged and still binding:
**neither push nor re-raise it.** §(d.1)'s exception mechanism is likewise unchanged — a
below-threshold push still needs an explicit owner grant, recorded on the date it is given.

**The second sentence is the new fact, and it is not decoration.** §(d), §(d.2) and this amendment
are three revisions in twenty-seven days, and each one left a session asking *is this number
current?* — the owner asked that question themselves an hour before this directive
(§(d.4)). *"After that I won't move the mark again, it is high enough"* closes that loop: the
number is **settled**, so a future session should treat re-raising it as out of scope rather than as
diligence. **What it does not mean:** it is not a promise binding the owner, who may revise anything
at any time; it is a statement of intent that changes what a *session* should do, which is exactly
what layer C is for.

**Why an amendment and not an edit**, for §(d.2)'s reason and no other: `MEMORY_ARCHITECTURE.md` §10
requires superseding rather than mutating, and rewriting `250 → 300` in place would destroy three
dated facts that are still load-bearing and are not about the number — that **105 unpushed commits
were explicitly judged acceptable** (§(d)), that the `2026-08-08` push at **195** was authorized
rather than a broken rule (§(d.1)), and that the `2026-08-28` push at **9** was owner-initiated with
an expiry that was met (§(d.4)). Forward pointers are added at the head of every superseded claim so
no reader can meet a stale number without meeting this one.

**COPIES CHECKED RATHER THAN ASSUMED — AND THE CHECK ITSELF IS THE FINDING THIS AMENDMENT ADDS.**
§(d.2) grepped for the literal `200 commits` and reported three files. That pattern was too narrow,
and this census found it out by failing **four times in a row** before it was right:

| Pattern | What it missed |
| --- | --- |
| `200 commits` (§(d.2)'s) | `0053`'s *"a **200-commit** cadence"* — a hyphen |
| `(200\|250\|300)[ -]commit` | `0057`'s wrapped *"cadence of 250 ⏎ commits"* — a newline between number and unit |
| the same, over whitespace-**normalized** text | `0057` again: it writes *"a push cadence of **250** (§(d))"* with **no unit at all** |
| **`cadence` within ±130 chars of a three-digit number**, normalized | nothing yet — this is the pattern that found all of them |

**The lesson is portable and is the reason this table is here rather than in a task file: a census
keyed on the UNIT misses every copy that omits it, and a census keyed on LINES misses every copy
that wraps.** Key on the *concept* and normalize the whitespace. Re-runnable:
`python3 -c "…"` over `git ls-files`, or by hand — the pattern is one regex.

**The classified result.** Live layer-C surfaces carrying a present-tense number, all amended here
with pointers: **this record** (§(d), §(d.2), §(d.3), §(d.4)),
[`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md) (*"an owner-set push cadence
of 250"*), and `docs/decisions/INDEX.md` (**two** rows — its `0041` row *and* its `0057` row, the
second of which §(d.2)'s narrower census never had reason to look at). Deliberately **not**
retro-edited, each for a stated reason rather than by omission:
[`0053`](0053-changes-md-retirement.md) carries **two** cadence numbers and both are *dated
accounts* — *"the owner granted an exceptional push at 195 unpushed against a 200-commit cadence"*
and *"at `.10b` the locator sat 37 commits ahead"* — so they age into history and `0056` leaves them
standing; and `docs/tasks/*` and `docs/archive/*` are layer-B and archival records of what was true
when written (`docs/TASK_TREE.md`'s own note). **Residue asserted, not assumed:** re-run after the
edits, no live layer-C surface states `250` as the current cadence without a pointer to this
section — the only remaining unpointed occurrence is `0053`'s dated pair, which is the classified
outcome and not a miss.

**AND A CLASS THAT A NAIVE EDIT WOULD HAVE CORRUPTED, recorded because the near miss is the useful
part.** Twelve tracked occurrences of *"250 commits"* have **nothing to do with the cadence** — they
are the sliding **measurement window** of `0054`'s staleness census, `reverify_0054.sh`, and
`UNGATED-PRACTICE-AUDIT`. A search-and-replace of `250 → 300` would have silently falsified five
published measurements. They are identified and left alone.

**Still deliberately not gated**, for §(d)'s own reason and with no new argument. The count remains
`git rev-list --count origin/main..HEAD`.

#### (d.6) Grant `2026-08-28` — a below-threshold push to PUBLISH A CI RESULT, and **300 is unchanged**

**Owner-set, `2026-08-28`, verbatim: *"You can push this one time to publish the Ci failure. but
this push doesn't change the push cadence set to 300 commits."*** Granted at **20** unpushed
commits, far below the 300 mark.

**Recorded because a below-threshold push is visible in the reflog forever**, and a future
session that finds one without this note has exactly the two readings §(d.1) names — *the cadence
changed* or *someone broke the rule* — and no way to choose between them. The grant is
**single-use and scoped by its own words**: *this one time*, and the cadence sentence is the
owner disarming the inference in advance.

**What is new about this grant, against §(d.3) and §(d.4).** Those were granted to repair a red
backstop that was already known to be red. This one is granted **to obtain the verdict at all** —
the purpose is `COMMIT.md` step 11, and it is the direct consequence of
[`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md): CI's verdict *does not
exist for an unpushed commit*, so a session sitting below the cadence with a locally-green tree
has **no way to know** whether the un-bypassable layer is green, and no gate can tell it. The
cadence and the observability of E4 are therefore in genuine tension below the threshold, and the
owner resolves it case by case with a grant rather than by moving the mark. **That tension is the
durable fact here**, not the push: it is the same structural blindness `0057` measured at seven
weeks, arriving through the cadence rather than through inattention.

**The obligation the grant creates is not discharged by pushing.** §(g) binds every push: follow
the run to a conclusion with `scripts/ci_verdict.sh`, and **a red run is a defect that takes a
task-tree leaf** (§(a)) rather than a line in a report (§(f)).


### (e) Amendment `2026-08-01` — §(b) binds at DISCLOSURE time, not only at decision time

**New owner statements, `2026-08-01`, recorded verbatim** (this is the mechanism *What this
decision does NOT license* item 1 explicitly permits — *"a dated Amendment recording a **new**
owner statement"*, added beside the originals, never an edit to them):

> *"It is you to decide … why? because you are the elite, expert coder, programmer and you know
> the roadmap and objectives of ANVIL, so you have everything you need to answer your own
> question."*

> *"All your decision shall be SOTA, SIGNOFF and highly professional!"*

**What this adds beyond §(b), which is why it is recorded rather than treated as a repeat.**
§(b) removes the question at *decision time* — pick the work, choose the mechanism, don't ask.
It is silent on the **disclosure**, and that is the gap an agent falls into: having decided
correctly and recorded the reasoning, it then surfaces the decision under a *question* label and
offers to reverse it. That re-opens, at disclosure time, exactly the question §(b) closed at
decision time. It reads as humility and functions as delegation.

**The rule, stated so it is applicable rather than admired:** a decision that is *already made
and already recorded* is surfaced as a **disclosure of what was decided and why** — never as an
open question, never with a standing offer to reverse it. Both halves of §(b) still hold: the
disclosure remains **mandatory** (non-license 4), and escalation remains correct where proceeding
under any assumption would be unsafe or would make the work useless if wrong. What is removed is
the *third* option an agent invents — deciding, then handing the decision back.

**Why this recurs, and where the pressure actually comes from.** The failure is not forgetfulness.
The agent-facing surfacing template offers *"💡 Suggestion — your call"* as a worked example of a
callout label. An agent that has genuinely decided, and then reaches for the nearest template
label, imports the question back into a disclosure that did not have one. **The repair is the
label, not the disclosure** — *"Decision taken, and why"* carries the same information and leaves
the decision where §(b) puts it. A directive and a template that disagree will be resolved in
favour of the template, because the template is the thing being copied at the moment of writing.

**The measured instance.** At `CAPABILITY-BREADTH-EXPANSION.3` the scope call — open a third
strand rather than reframe `.1` — was decided under §(b), reasoned in decision
[`0044`](0044-capability-breadth-unique-priority-case-qualifiers.md), and then surfaced as
*"💡 Suggestion — your call"* with an offer to reverse. The decision was right and the owner let
it stand; the **framing** was the defect. Recorded here rather than in the leaf because the
lesson is not about case qualifiers.

**No task tree is opened, and that is a measured call, not an omission.** §(a) requires a tree for
a defect that has residual work. A sweep for the pattern across every tracked `*.md`
(`owner has not ruled` / `your call` / `awaiting owner` / `pending owner` / `ask the owner` /
`owner scope call`) returned **two** non-index hits, and **both are correct where they stand**:
one sits inside `CAPABILITY-BREADTH-EXPANSION`'s explicitly-superseded verbatim findings block
(`MEMORY_ARCHITECTURE.md` §10 — supersede, don't mutate; the block is labelled as *what was
believed at the time*), the other in `CHANGES.md`, which `0031` forbids retro-editing. **Zero
residual repair work ⇒ recording is the whole of the action**, and a tree whose only leaf is
"write this record" would be the commit itself.

**The quality bar, restated as the owner set it.** The second statement above raises no new
mechanism — `CLAUDE.md` §3 and §(b)'s own *"take SOTA and signoff-level decisions whenever you
can"* already bind — but it is recorded because it is **dated owner reaffirmation**, and because
it settles the tie-break this amendment is about: when an agent is unsure whether it is qualified
to decide, the owner's answer is that it is, and that hedging is the lower-quality outcome, not
the safer one.

### (f) Amendment `2026-08-08` — A SURFACED FINDING IS ROUTED TO A TREATMENT IN THE SAME TURN

**Owner directive, verbatim:** *"Do not let a problem lurking and bite you from time to time,
address it upfront or defer its handling but do not let it survive without any actions to deal with
it once for good."* And, on the habit stated back to them: *"That's all I want. Do not overlook
anything. If you surface an annoyance, treat it, don't just log it away."*

**The rule.** Surfacing a finding is the *first* step of handling it, never the whole of it. In the
**same turn** that a finding is raised, it must be routed to exactly one of:

1. a **treatment that lands** — the mechanism, not a better-worded warning; or
2. an **explicitly deferred owner** — a task-tree leaf with the failure mode stated, which §(a)
   already requires for any defect.

*"Recorded for later"* with no leaf is **neither**, and is now a workflow violation.

**Why this needed recording rather than being obvious.** It generalizes §(a) from *defects* to
*anything an agent raises*, and it has a measured failure behind it. At
`UNGATED-PRACTICE-AUDIT.3`, the `cmd | tail` fault was found to have occurred **three times**
against a Knowledge Map card that was correct, discoverable, and had been read **minutes before**
the third occurrence. The card was the *log*; nothing was the *treatment*. Three repetitions is
what a logged-and-not-treated finding costs, and the cost is paid by whoever hits it next.

**The transferable form:** *a recorded lesson that nothing enforces will be re-learned; the number
of times it is re-learned is bounded only by how long the project lasts.* Escalating from
discovery (E1) to a mechanism is therefore not gold-plating — it is the only thing that ends the
sequence. Decision [`0047`](0047-negative-control-carrier-is-the-mutation.md)'s **R1 over R2**
still ranks the treatments: prefer removing the need over watching harder.

**What it does not license.** Not a mandate to gate everything — `DOCTRINE_ENFORCEMENT.md` §9 and
`0033` test (2) make over-gating a defect in its own right, and a gate that cries wolf gets deleted,
taking its real coverage with it. Route (2) is a **first-class** outcome, not a lesser one: a leaf
that names the failure mode and its owner has handled the finding. What is forbidden is the third
option of writing it down and walking on.

### (g) Amendment `2026-08-17` — A PUSH IS NOT FINISHED UNTIL ITS CI RESULT HAS BEEN READ

**Owner directive, verbatim:** *"I didn't report it earlier, but the push you did a few days
ago failed its GitHub CI. From now on, whenever you push you should always monitor that the
ensuing CI passes, if fails you should investigate and fix any issue."* And, on when it takes
effect: *"Do not do any now, wait until your new push which is not now I guess."*

**The rule.** A push is the *start* of an obligation, not the end of one. Whoever pushes
follows the run it triggers to a conclusion, and a non-green conclusion is investigated and
repaired — not reported and left. The obligation attaches to **every** push, not to the next
one only, and it is **forward-going**: no retrospective CI archaeology was requested, and none
is owed until the next push exists.

**This does not change §(d).** The cadence still decides *when* to push; nothing here asks for
a push, and *"neither push nor re-raise it"* below the threshold stands unchanged. What is
added is what happens **after** one.

**Why this needed recording rather than being obvious, and why it lands here rather than in a
check.** [`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md) measured the
exact hole this closes: E4 had been red for **seven weeks** with **three unrelated defects**
stacked behind it, and *"none was found by a gate"* — it was found because a human asked. That
record also proves no gate **can** find it: `DOCTRINE_ENFORCEMENT.md` §4(3) requires every
check to be deterministic and network-free, while CI's verdict is a property of a *run*, lives
behind an API, and does not exist for an unpushed commit. `WORKFLOW-PARSE` narrowed the *"CI
cannot start"* class to empty; the *"CI runs and its verdict is never read"* class was left
**untouched and unowned**.

**So the treatment for that class is a directive rather than a mechanism, and that is a
deliberate ranking rather than a shortfall.** §(f) requires a surfaced finding to reach a
treatment or an owned leaf; `0047` prefers R1 over R2. Here the R1 move — *remove the need* —
is unavailable, because the thing to be observed is outside the clone by construction. A
standing obligation carried by whoever pushes is the strongest instrument that exists for this
class, and saying so is the honest limit rather than an apology for it. It is owned by
`CI-GATE-HEALTH.9`.

**The measured instance this arrives with is the directive's own evidence:** a push a few days
before `2026-08-17` failed CI, and the failure reached the owner rather than the agent — which
is `0057`'s finding recurring in exactly the shape it predicted, one push later.

### (h) Amendment `2026-08-19` — `MEMORY.md` HOLDS THE POINTER AND NOTHING ELSE, AND THAT MUST BE MECHANICAL

**Owner directive, verbatim:** *"Also make sure `MEMORY.md` only contain the pointer to the
next frontier and nothing else. Meaning it should not grow and explode its size limit, it
shouldn't by design. `MEMORY.md` is overwrite and not append."*

**The rule.** Layer A carries the four resume fields and, above them, the pointers a cold
session needs to reach every other layer — nothing more. *"By design"* is the load-bearing
half: the constraint is a mechanism, not a habit, so any part of the file that a check does
not hold is unbounded regardless of how carefully it has been maintained.

**The premise was measured before it was acted on, and half of it was already false — which
is recorded rather than smoothed over, because the same thing happened the last time this
file was the subject** (`-2.12`, where the owner made the objection first). `MEMORY.md` does
not grow: **0 of 82** post-[`0070`](0070-a-pointer-file-is-bounded-by-its-section-set.md)
revisions were over its health target, the section set is closed and every field is inside
its budget. What was true is the other half — **64.8 %** of the file was not layer A, sitting
in a section the closed set permits and no assertion bounded.

**The treatment is a mechanism, and it exists**: `MEMORY-ARCH` assertion 8 budgets the static
preamble at 1,536 B, derived by reusing the same 384 B row budget rather than minting a
constant, negative-controlled in both directions, and it **fired on the tree that introduced
it** before the reduction cleared it. The full measurement, the duplicate proof behind what
was removed, and the honest limit are
[`0092`](0092-a-closed-section-set-bounds-the-count-of-parts-never-the-size-of-one.md); owned
by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.43`.

**This does not reopen `0070`.** The section set stays closed and stays the thing that bounds
*what* may live here; the preamble budget bounds *how much* the permitted sections may carry.
The two are complementary, and `0092` §(a) states why the first cannot imply the second.

## Decisive test applied

*"If `MEMORY.md` were overwritten tonight, would anything be lost?"*

Before this record: **yes** — the text, the owner's quotes, and the dates of three directives, and
with them the referent of thirteen citations in nine decision records. After it: **no**. The
resume pointer keeps a one-line pointer to this record and to `0031`; both are layer-C files that
are appended to and superseded, never overwritten.

## What this decision does NOT license

1. **It does not license rewording, softening, or "modernising" any directive above.** They are
   owner-set. An agent may add a pointer, a cross-link, or a dated Amendment recording a *new*
   owner statement — never an edit to what the owner said.
2. **It does not license removing the directives from the agent-facing path.** `MEMORY.md` keeps a
   pointer, and the bootstrap files keep routing through `README.md` + `MEMORY_ARCHITECTURE.md`.
   Relocation must not reduce discoverability; that is the whole reason it is a pointer and not a
   deletion.
3. **It does not license restating `0031`'s four directives here.** They are recorded there; a
   second copy is a `0033` shadow, and this record would be the one that rots.
4. **It does not license treating "DECIDE, DON'T ASK" as licence to skip disclosure.** §(b) — the
   directive removes the question, never the surfacing. **Nor its converse** (§(e),
   `2026-08-01`): disclosing a decision already taken as though it were still open — a
   *"your call"* label, or a standing offer to reverse — hands back at disclosure time the
   decision §(b) placed with the agent at decision time.
5. **It does not license auditing, cleaning, or migrating `~/Documents/github`** under any tree.

## Rejected alternatives

- **Leave the directives in `MEMORY.md` and drop the byte cap instead.** Rejected — and it was put
  to the owner, who chose relocation (`2026-07-31`). Independently, it fails on its own terms: the
  problem is not that the file is large, it is that **durable facts are stored in a file the
  standard guarantees will be overwritten**. A larger cap preserves the defect and grows it.
- **Restate all seven directives here for a single self-contained home.** Rejected — four are
  already recorded in `0031` with the owner's own quotes. A second copy is a `0033` shadow that
  can rot away from the original with nothing to catch it, which is the same reasoning
  [`0038`](0038-changes-md-position-repair-by-pointer.md) §(b) used to reject re-publication.
- **Write them as Knowledge Map fact cards instead of a decision record.** Rejected — a card is a
  *retrieval pointer to a canonical home*, and these needed the home itself. `docs/decisions/` is
  a Knowledge Map scan directory, so this record's `answers:` keys are indexed anyway and a card
  would add a hop and a copy (the same reasoning as
  [`0039`](0039-sweep-exemption-past-vs-present-and-recorded-recall.md) §(e)).
- **Fold them into `0031`** as an Amendment, since four of the seven live there. Rejected —
  `0031`'s subject is *volume and data locality*; "decide autonomously" and "a defect needs a task
  tree" are workflow directives with nothing to do with storage. Folding them in would bury three
  general rules inside a specific one, which is the same error
  [`0039`](0039-sweep-exemption-past-vs-present-and-recorded-recall.md) rejected for `0033`.
- **Also relocate `## Operating gotchas` in this leaf.** Rejected as scope — different content
  kind (operational lessons, not owner policy) and a different destination (Knowledge Map cards,
  which `KNOWLEDGE_MAP_ARCHITECTURE.md` §4 names explicitly for gotchas). It is `.5b`, and the
  byte cap is not reachable until both land.

## Consequences

- **Three owner directives move from a file that is overwritten to files that are appended to.**
  Thirteen citations across nine decision records now have a durable referent. No citation needed
  editing: they cite by **owner + date**, which is stable across the move — the provenance style
  `README-POLICY-PROVENANCE.1` mandated is what made the relocation cheap.
- **`MEMORY.md` loses 2,696 bytes of layer-C content and gains a two-line pointer block.** The
  derived 6,144-byte cap (`0040` §(c)) is *not* reached by this leaf alone; `.5b` carries the
  remainder, and the gap is reported rather than met by raising the cap (`0040` non-license 3).
- **Four directives are repaired at `0033` rung R1 by pointer** rather than being copied — the
  project's own anti-shadow rule applied to its own policy statements.
- The relocation is **lossless and proven so**: every token in the removed range was swept, not a
  hand-picked phrase list (`0036` §(iii)), and the residue reported in the owning task leaf.
- Docs-only leaf: no `src/` change ⇒ **DUT byte-identical**, `tests/snapshots.rs` untouched.

## Links

- Tree: [`docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md`](../tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md)
  (`.2` = `0040` measured the 65 %; this leaf is `.5a`; `.5b` relocates the gotchas; `.3` then
  installs the byte cap).
- The four directives **already** recorded, pointed at rather than restated:
  [`0031`](0031-ssd-volume-exclusivity.md).
### (i) Amendment `2026-08-31` — PRODUCT WORK FIRST; GOVERNANCE RESUMES WHEN IT IS DONE

**Owner-set, `2026-08-31`, verbatim:** *"We should stop doing administrative or governance work
and complete all the remaining feature or product work, when done we can still come back to these
administrative and governance work. Let's try to stay focus on the product work."*

**What prompted it, measured rather than impressionistic.** The owner asked whether the project
had stopped working on the product. It had: **0 of the session's 8 commits** touched `src/`,
`tests/` or `examples/`, and over the preceding **60** commits only **7 (12 %)** did. Of 32
workable leaves, **29** sat in Workflow / Quality-meta / Live-doc-hygiene lanes and **2** in
Capability — the lane whose own label reads *north star*.

**The mechanism, because this was not simple inattention.** PNT selects *the first eligible leaf
in `docs/TASK_TREE.md`*, and that table is ordered with governance trees at the top. An audit
finds a real defect; `0041` §(a) requires it be owned by a tree; the new tree is meta and lands
near the top; PNT picks it next; working it produces more findings. **Every step is locally
correct and the loop never surfaces the generator** — which is precisely what a per-leaf
selection rule cannot see.

**What this binds.** While product work remains, a session picks a leaf whose acceptance implies
a change under `src/`, `tests/` or `examples/`, in preference to table order. Governance work is
**deferred, not forbidden**: it resumes when the product queue is empty, and a defect found along
the way is still registered per §(a) — registering is cheap, *working* it is what waits.

**What it does not license.** It is not permission to skip the task-tree gate, the `COMMIT.md`
checklist, or the doctrine driver. Those are the conditions under which a `src/` change may land
at all, not governance work competing with it — and §(a) still binds: a defect found while doing
product work gets a row.

- Why a pointer and never a second copy: [`0033`](0033-shadow-enumeration-classification.md)
  (the three-question shadow rule and rung R1),
  [`0038`](0038-changes-md-position-repair-by-pointer.md) §(b) (re-publication rejected for the
  same reason).
- Why here rather than folded into an existing record:
  [`0039`](0039-sweep-exemption-past-vs-present-and-recorded-recall.md) §(e) and its rejected
  alternatives — a general rule is not buried inside a specific one.
- Provenance style: `README-POLICY-PROVENANCE.1` — cite an owner directive by **owner + date**,
  never by a harness bootstrap file.
- Standard: `MEMORY_ARCHITECTURE.md` §3 (layer A is overwritten; layer C is appended and
  superseded) and §6 (*"if it exceeds the cap, information is in the wrong layer"*).

### (j) Amendment `2026-12-05` — pre-release API changes

**Owner, `2026-12-05`, verbatim:** *"Keep in mind that ANVIL has still not be release so it still a WIP. Meaning we are free to amend, delete, adjust the API anyway we want."*

ANVIL has no users and is still in development. Before the first release, a product task may
change or remove a public API without a compatibility shim. The owner confirmed this when
authorizing the removal of the speculative Rust graph-first builder. The CLI and JSON strategy
alias continue to select interleaved construction as specified in
[`TRUST-HARDENING.19c`](../tasks/TRUST-HARDENING.md).
