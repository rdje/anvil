---
id: ungated-practice-treatments-and-the-prose-gate-limit
title: The four candidates from `UNGATED-PRACTICE-AUDIT.1` are decided — one **specification repair** (the eroding candidate was **re-hosted, not repaired**, by the retirement that deleted its file), two **recorded acceptances on measured evidence**, one **routed to the leaf that owns its class** — and the general limit behind three of the four verdicts is that **a gate over prose cannot be written without crying wolf**, measured by building the same predicate three times and getting two confident wrong answers
answers:
  - "should MEMORY.md have a freshness or currency check"
  - "why is there no gate that next_action is up to date"
  - "did retiring CHANGES.md fix the five-section template erosion"
  - "where do What Why Validation Impact live now that CHANGES.md is gone"
  - "should check_no_boot_volume_refs.sh be widened to untracked files"
  - "where should an agent write scratch files in this repo"
  - "why does a doctrine check only read tracked files"
  - "a knowledge map card described the wrong mechanism, what stops that"
  - "does a reverify field prove a card is correct"
  - "when is a lexical gate over a prose document the wrong mechanism"
  - "how do I decide between a gate, a redesign, and a recorded acceptance"
date: 2026-08-08
status: accepted
tags: [gate-quality, doctrine-enforcement, workflow, memory-architecture, data-locality, knowledge-map, measurement, honest-limits, north-star]
evidence: docs/tasks/UNGATED-PRACTICE-AUDIT.md (`.1`'s 20-obligation classification and its single eroding candidate; `.2`'s re-derivation and the three-predicate census); COMMIT.md item 2 (the re-hosted requirement); docs/tasks/TEMPLATE.md and docs/TASK_TREE.md "Node Rules" (the host template, which defines `Verification:`/`Commit:` and none of the four labels); docs/decisions/0053-changes-md-retirement.md (the retirement that moved the requirement); docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md (the honest limit this record answers); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (R1-over-R2, and candidate C's "a check over prose gates a self-description"); docs/decisions/0031-ssd-volume-exclusivity.md §1 (agent scratch is inside the storage obligation); scripts/check_no_boot_volume_refs.sh (tracked-only by construction); docs/knowledge/gated-workflow-shell-gotchas.md (the card whose `reverify:` covered one of its two claims)
reverify: "bash scripts/reverify_0054.sh; echo counted-claims-exit=$?; bash scripts/control_pointer_staleness.sh; echo control-exit=$?; bash scripts/measure_pointer_staleness.sh 250; echo staleness-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c3. LEG 1 re-derives all THREE of this record counted claims -- section (b) the four labels of COMMIT.md item 2 against the task files that host them, expecting 0/0/1/0; section (e) the fact cards carrying evidence: with no reverify:, where the denominator is CARDS, files carrying answers:, and NOT files in the directory; section (d) the tracked files naming .cache/scratch. Each leg is COUNT-FLOORED so an extractor that silently matches nothing fails loudly instead of confirming the claim -- section (e) own finding applied to section (e) own record. LEG 2 is section (c) census, this record central empirical claim, which therefore carries its own leg rather than resting on prose: the predicate FIRES on a done leaf, is SILENT on a pending one, and reports UNRESOLVED on a nonexistent one, so the zero is known not to be an inert instrument. LEG 3 expects 0 STALE of the resolved population; its header records v1 and v2, the two predicates that got this wrong, because the disagreement IS the finding. THE RESOLVED TOTAL IS A DATED OBSERVATION per 0114 and grows with the tree. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0054 - UNGATED-PRACTICE-AUDIT.2: what follows from `.1`, per candidate

- Date: `2026-08-08`
- Status: accepted
- Tree: `UNGATED-PRACTICE-AUDIT.2` (the decide-what-follows leaf; `.1` supplied the measurement)
- Activated by: autonomous PNT selection under the owner's standing **DECIDE, DON'T ASK** directive
  ([`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) §(b)/§(e))

## Context

`.1` classified **20 atomic obligations** derived by recorded command from `COMMIT.md`'s
non-negotiable checklist, and produced **one** candidate in the `unobserved-and-eroding` class plus
three items it explicitly handed to `.2`: obligation 9's *blind* gate, the
`0031`-versus-`check_no_boot_volume_refs.sh` scope gap, and — added by `.4` — the discovery that a
**recorded mechanism can itself be wrong**.

`.1` measured on `2026-08-02` at `1dedbd8`. Between that commit and this one, **three decisions
rewrote the document `.1` derived its denominator from**:
[`0051`](0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) made `MEMORY.md`
conditional and deleted its hash fields, [`0053`](0053-changes-md-retirement.md) deleted
`CHANGES.md` outright, and `.4` collapsed steps 7–9 into `scripts/commit_slice.sh`.

**So `.2`'s first act was to re-derive the denominator rather than decide about a measurement of a
document that no longer says what it said.** That is not diligence for its own sake: one of the four
verdicts below inverts on what the re-derivation found.

## (a) The re-derivation — the count survived, the membership did not

`.4` had already re-run `.1`'s two recorded commands after editing `COMMIT.md` and reported the
shape **unchanged: 12 numbered items, 4 sub-boxes.** Re-run here, that still holds. It is also
**not the fact that matters**, and treating it as reassurance would have been the error:

| `.1`'s obligation | Fate under `0051` / `0053` / `.4` |
| --- | --- |
| #6 — a `CHANGES.md` entry exists at the **top** | **deleted with its subject**; `CHANGES-ENTRY-PLACEMENT` retired with it |
| #7 — the entry carries **What / Why / Validation / Impact / Files touched** | **RE-HOSTED, not repaired** — see §(b). `COMMIT.md` item 2 now asks the owning **task leaf** for What/Why/Validation/Impact; *Files touched* is dropped |
| #8 — the previous entry's landed hash is backfilled | **deleted with its subject** |
| #9 — `MEMORY.md` refreshed | **narrowed** to *only when resumable state changes* (`0051`); the obligation `.1` scored no longer exists in that form |
| #10 — `MEMORY.md` carries the previous commit's hash | **deleted and inverted** — `MEMORY-ARCH` now fails a commit that reintroduces the field |
| #20 — post-commit `truncate -s 0 git_message_brief.txt` | **converted from a discipline into a tool by-product** — `scripts/commit_slice.sh` clears it if and only if the commit landed (`.4`) |

Five of `.1`'s twenty obligations no longer exist as stated, and a sixth changed host. **A count that
holds while its members are replaced is the same class of false reassurance this tree exists to
find** — it is `ENUMERATION-PARITY`'s vacuity failure (`DOCTRINE_ENFORCEMENT.md` §9) in the time
dimension rather than the lexical one. Recorded so the next reader does not cite `.1`'s table as
current.

Today's checklist decomposes to **20 obligations again** at `.1`'s granularity (item 2 counted as
one; item 3 as three — the conditional, the four fields, and the no-hashes/roster/queue
prohibition). The decomposition is stated so it can be disputed rather than assumed, exactly as `.1`
stated its own.

## (b) Candidate 1 — the eroding obligation: **repair the specification (R1). Do not gate it.**

`.1`'s finding was precise and is worth restating exactly, because the repair follows from its
precision: what eroded was the **specification**, not the practice. The five labels were equally
ungated; three held at 94–100 % and two collapsed; the substance was present under bespoke headings.
`.1` called this *"a fourth class this tree did not predict"*.

**`0053` did not repair it. It re-hosted it, onto a document whose own template does not carry the
labels — so the specification got worse, on day one, by construction.** Measured at this leaf:

| Label `COMMIT.md` item 2 names | Task files carrying it, of **86** |
| --- | ---: |
| `**What.**` | **0** |
| `**Why.**` | **0** |
| `**Validation.**` | **1** |
| `**Impact.**` | **0** |

`docs/tasks/TEMPLATE.md` and `docs/TASK_TREE.md`'s *Node Rules* define a leaf record as
`Goal` / `Acceptance` / `Verification` / `Commit`. **None of item 2's four labels exists in the host
item 2 names.** The old spec described its host 32 % of the time; the new one describes it ~0 % of
the time.

**Verdict: rewrite `COMMIT.md` item 2 to require what the host actually carries** — the owning
leaf's `Verification` field and Verification Log stating *what changed, why, the validation actually
run, and its measured effect* — without prescribing four labels no task file uses.

**Why R1 and not a gate,** applying [`0047`](0047-negative-control-carrier-is-the-mutation.md)'s
R1-over-R2 ladder rather than invoking it:

- **Gating the four labels would mandate retro-fitting 86 layer-B files**, which
  `docs/TASK_TREE.md` forbids on its own terms (task files are append-only history, *not
  retro-edited*). A gate whose compliant state requires a forbidden edit is not a gate; it is a
  standing failure.
- **The requirement is already carried by a mechanism**: `TASK-TREE-OWNERSHIP` gates the leaf as
  co-staged, and since `0053` that leaf is *"the only live-doc evidence surface"*. What is missing
  is not observation of the leaf — it is that the specification names sections the leaf does not
  have.
- **A spec that matches practice needs no gate**, which is the whole content of *removing the need
  outranks watching harder*.

**Honest limit, stated rather than discovered later:** this repairs the *specification*. It does
**not** make item 2 mechanically checkable, and `.1`'s own diagnosis is why — a requirement to state
*why* and *to what effect* is satisfiable only in prose, so any check over it is lexical, and §(c)
below is the measurement of what lexical checks over prose do. Item 2's real oracle stays where
`DOCTRINE_ENFORCEMENT.md` §6 put it: the cited commands re-run.

Registered as **`UNGATED-PRACTICE-AUDIT.6`** — this leaf decides, it does not build
(`.2`'s acceptance: *"before building anything"*).

## (c) Candidate 2 — obligation 9's blind gate: **recorded acceptance. No freshness check.**

`.1` measured that `MEMORY-ARCH` asserts four field **names** are present and never that their
content is fresh — *"a file frozen for fifty commits passes every leg."* `0051` left the matching
hole open in its own honest limits: *"Nothing verifies `next_action` still describes reality."*

**This leaf tried to build the check before declining it**, because declining without trying is an
opinion. The predicate chosen is derivable from the tree with no author judgement in it:
*`next_action` names a leaf; if that leaf's own tree file records it `done` at that commit, the
pointer points at finished work.*

**It was built three times. Two of the three produced a confident wrong answer.**

| Predicate | Result over the newest 250 commits | Why it was wrong |
| --- | --- | --- |
| **v1** — leaf id from the `next_action` line; status from the `- ID:` record | **0 stale** / 184 resolved | under-resolved: `next_action` is routinely written **relative** (`` `.2` ``, `` `.8b` ``) with the tree named one line up |
| **v2** — v1 plus the relative-to-`active_work_unit` join | **3 stale / 26 dangling** / 210 resolved | **both classes false**. The 3 "stale" are **prose mentions** — *"pick the next tree — `NEGATIVE-CONTROL-HARNESS` closed at `.3`"* — where a first-leaf-shaped-token scan takes an id being **discussed**, not named as the action. The 26 "dangling" leaves **do exist**, as *Current Frontier* rows, and v2 looked in only one of the two places a leaf is legitimately written |
| **v3** — first **backticked** token after the field label; status from the `- ID:` record **or** the frontier table | **0 stale** / 211 resolved (84.4 %) | the honest number |

**All three predicates are tracked and re-runnable** —
[`scripts/measure_pointer_staleness.sh`](../../scripts/measure_pointer_staleness.sh) carries v3 with
v1 and v2 recorded in its header as the wrong answers they were, because *the disagreement is the
finding* and a header that kept only the winner would delete the evidence for §(c)'s verdict.
Tracking it is this record obeying its own §(e): a claim whose only leg is prose is a claim nobody
can check, and the census is §(c)'s central number.

The v3 predicate is **control-proved rather than trusted**: a constructed fixture
([`0047`](0047-negative-control-carrier-is-the-mutation.md) rung **R1** — built from nothing, so
there is no `match` step that can silently no-op) feeds it a `next_action` naming a leaf this repo
records `done` (**fires**), one naming a `pending` leaf (**silent**), and one naming a leaf that
does not exist (**unresolved**, the anti-vacuity leg — without it, *"resolved and fresh"* would also
be satisfied by a predicate that never looks the leaf up). 3 of 3 as declared, and it is tracked as
[`scripts/control_pointer_staleness.sh`](../../scripts/control_pointer_staleness.sh) — *a control
that is not re-runnable is a claim that the control ran.*

**Verdict: recorded acceptance. No currency gate on `MEMORY.md`.** Two independent grounds, and the
second is the more transferable:

1. **The practice is healthy: 0 stale in 211 resolved.** A gate that never fires is `0033` test (2)
   — over-gating, a defect in its own right. And `.1`'s **refined** rule explains why it is healthy
   without a gate: the next action is written by the author who has just finished the previous leaf
   and is choosing the next one, so it is a **by-product of work already forced**, exactly like the
   five healthy unobserved practices `.1` measured.
2. **A gate shipped at v2 would have failed 29 of 250 compliant commits (11.6 %).** That is not a
   hypothetical: v2 is what a competent author writes on the second attempt, and it read prose
   confidently and wrongly in **both** directions at once. A gate that cries wolf gets deleted,
   taking its real coverage with it (`DOCTRINE_ENFORCEMENT.md` §9; `0033` test (2)).

> **The general limit, which is this record's transferable finding:** *a doctrine check must
> re-derive its verdict from the repository. Where the subject is **prose**, the derivation is
> lexical, and a lexical predicate cannot distinguish a document's **subject** from a **mention** of
> its subject.* `0051` already recorded this shape when it made `MEMORY-ARCH`'s `latest_commit`
> assertion match the **field shape, not the word** — *"a check that cannot distinguish its subject
> from a mention of its subject is wrong in whichever direction it errs."* That was a narrow escape
> on a **field**; §(c) is the same failure on a **sentence**, where no field shape is available to
> escape into.

**This is a recorded acceptance, not a shrug**, and it is owned by this leaf per `0041` §(f)'s
route 2 — the failure mode is stated: *`MEMORY.md` can go stale and nothing will say so; the next
session that reads it is the detector, and `SESSION_BOOTSTRAP.md` already instructs that session to
trust `git log` over the pointer and repair it.* **What would change the answer:** an observed stale
pointer that actually misdirected a session. None exists in 250 commits.

## (d) Candidate 3 — the `0031` scope gap: **R1 default path. Do not widen the check.**

`0031` §1 puts *"agent scratch"* inside the storage obligation.
`scripts/check_no_boot_volume_refs.sh` reads **tracked files only**, by construction and with the
reason in its own comment (*"untracked scratch is the author's business"*). `.1` violated the
decision within twenty minutes of reading it, under a fully green driver, and proved by control C
that the gap is structural rather than accidental.

**Widening the check is declined, and the reason is structural rather than economic:**

- **A pre-commit or CI check has nothing to read.** Untracked scratch can be created and deleted
  between two commits; the tree the check inspects never contains it. This is precisely the
  disqualification `.3` established for the piped-exit-status fault and `0047` candidate C
  established for negative controls — *the only commit-visible trace would be the author's own
  claim*.
- **`0031` itself exempts the harness's own runtime files**, which live under a boot-volume path. A
  repository-side check cannot distinguish *agent-chosen project scratch* from *harness runtime
  files* in the same directory, so it could only be wrong in one of the two directions.

**The R1 move — remove the need — is available and cheap, and the measurement says why it works.**
`.cache/scratch/` **already exists**, is already gitignored, and is already on the repository volume
(`/dev/disk5s1`, verified). What is missing is that **nothing an agent reads names it**:

| Surface | Names `.cache/scratch/`? |
| --- | --- |
| Tracked files, whole repository | **2** — `docs/decisions/0031`, `docs/decisions/0041`, both inside honest-limit prose |
| `AGENTS.md` · `CLAUDE.md` · `GEMINI.md` · `.cursorrules` · `.windsurfrules` · `.github/copilot-instructions.md` | **0 of 6** |
| `SESSION_BOOTSTRAP.md` · `TOOLBOX.md` · `MEMORY.md` · `README.md` | **0 of 4** |

So an agent reaching for scratch has **no on-volume default in its read path** and takes whatever
its harness offers — which is a boot-volume path. That is the mechanical explanation for `.1`'s
violation, and it makes the repair concrete: **name the on-volume scratch path in the surface a
session actually reads.**

**Verdict: R1 (make `.cache/scratch/` the named default), and the residue is accepted.**
Registered as **`UNGATED-PRACTICE-AUDIT.7`**.

> **Amendment, `2026-08-08` — `UNGATED-PRACTICE-AUDIT.7` executed this verdict; the table above is a
> dated measurement of the gap, not a live one.** The path is now named in **8 of the 10** surfaces:
> all six bootstrap pointers (bodies kept byte-identical per `DOCTRINE_ENFORCEMENT.md` §8 Group C),
> `SESSION_BOOTSTRAP.md` (which the `PostCompact` hook re-injects, so it survives compaction) and
> `TOOLBOX.md` §8. **`MEMORY.md` and `README.md` are excluded by ruling, not missed:** layer A is
> overwrite-only under a hard byte cap and a standing operational default is exactly the layer-C
> content [`0041`](0041-owner-standing-directives-recorded-in-layer-c.md)/[`0050`](0050-resume-pointer-holds-one-work-unit-not-a-roster.md)
> moved *out* of it, and `README.md` is a landing page under `README_POLICY.md`. Driving the number
> to 10 would breach two doctrines to make a third look tidier.
>
> **This section's own `reverify:` leg was rebuilt there, and the reason belongs in the record.** As
> written it counted *tracked files* naming `.cache/scratch` and recorded **2** — a number **this
> record's own commit falsified**, by naming the path in six more tracked files. Re-run at `.6` it
> printed `8` above an `ok` line still claiming `2`. That is **not** the drifting-denominator limit
> stated below (a window sliding with `HEAD`); it is *a measurement invalidated by the act of
> recording it*, because its subject included the repository's own records. The leg now scores the
> **8 eligible surfaces**, which a write-up cannot perturb — and the first attempt at *that* scored
> all ten and read **9**, because `.6` had written this very leaf's `next_action` into `MEMORY.md`.
> Layer A's content rotates every leaf, so the exclusions are not merely unscored but **uncountable**.
> Negative-controlled three ways at `.7`: an eligible surface losing the path **fires**; `MEMORY.md`,
> an *excluded* surface, **gaining** it is **silent** and the count holds at `8 of 8` — the repair
> proven rather than asserted; and a listed surface that does not exist trips the **floor**. That
> middle control had to be inverted: removing the path from `MEMORY.md` returned `negative_control.sh`
> **exit 9** (matched nothing), because `.7`'s own `next_action` rewrite had already removed it — the
> stale-control failure `0047` built that instrument to catch, caught inside the leaf that wrote it.

**Honest limit, stated because `0047` measured it rather than guessed it:** *discovery cannot compel
its own use* — `.cache/book_link_controls.sh` existed, its author knew it existed, and both leg-3
failures were written outside it in the same hour. So this is E1 with E1's known ceiling, and the
claim is the narrower true one: an agent that reads the bootstrap will find an on-volume default
where today it finds nothing. **What would change the answer to a harness hook** (the `.3`/`.4`
precedent, which *can* observe an event that leaves no repository trace): **a second occurrence.**
One occurrence does not clear the over-gating bar this tree's Non-Goals set.

## (e) Candidate 4 — a recorded mechanism can be recorded wrong: **not gateable; the treatment is the leaf's acceptance, and the retrieval half is `.5`'s**

`.4` found the third state neither the original nor the refined rule anticipated: the card was
written down, discoverable, freshly read — and **describing the wrong mechanism** for over a week,
teaching readers to avoid the one form that is safe.

**The measurement `.2` adds, which changes the diagnosis:** the Knowledge Map already has the field
for *"does the written form reproduce?"* — `reverify:` — and **the card carried one throughout.**
Before `.3` it read `"false | tail -1; echo $?"`. That re-executes the **pipe/exit-status** claim.
The card's **other** claim — that `&&` *"remains a live way to destroy an unlanded commit message"* —
had **no re-executable leg at all**, and it is the one that was false.

> **The transferable rule: a `reverify:` is a proof about ONE claim. A card asserting N claims with
> one `reverify:` leg has N−1 unverified claims, and the schema cannot tell the difference —
> because `KNOWLEDGE-MAP` asserts the field is PRESENT, never that it COVERS.**

**Verdict: not gated.** A *"does the reverify cover every claim?"* check would have to know what a
card's claims **are**, which is semantic; it would gate the author's own self-description
(`0047` candidate C) and is the §9 vacuity trap by construction. The treatment that **did** work is
already demonstrated and costs nothing: `.4`'s acceptance said *"FIRST verify the mechanism
empirically rather than trusting the card's wording"*, and that instruction is what caught it.

**So the rule lands where leaves are written, not where cards are:** *when a leaf is opened to act on
a recorded mechanism, reproducing that mechanism is the leaf's first acceptance criterion, not an
assumption behind it.* Recorded here; folded into `.6`'s repair of `COMMIT.md` item 2 is **rejected**
as a different subject.

**The class is routed, not logged** (`0041` §(f)). Measured here and handed to **`.5`**, whose
denominator it belongs in: `KNOWLEDGE-MAP` requires **at least one of** `evidence:` or `reverify:`,
and **22 of 80 fact cards carry `evidence:` with no `reverify:` at all** — i.e. **27.5 %** of the
fact set satisfies the check using only the field `.5` has already proved can dangle. `.5` is
amended to carry this leg rather than a new leaf being opened, because it is the same subject:
*what a card's front matter proves about the card.*

> **This record's own `reverify:` leg caught this number wrong before the record landed, and the
> correction is recorded rather than quietly applied.** The first draft asserted **23 of 81** — taken
> from the subtraction `81 − 58` rather than derived. Both terms were wrong for the same reason:
> `docs/knowledge/README.md` is a file in the directory but carries no `answers:`, so it is **not a
> fact card**, and it is the one file without a `reverify:` that is not a card missing one. Derived
> rather than subtracted, the answer is **22 of 80**. *A count reached by arithmetic over two other
> counts is not a measurement of the set* — which is §(e)'s finding, arriving in §(e)'s own
> paragraph and caught only because the leg was built to run rather than to be quoted.

## The refined rule, extended

`.1` refined the tree's founding rule to: *a practice survives where its output is a by-product of
work the author is already forced to do.* Three of this leaf's four verdicts turn on it, and it
takes one extension:

> **A practice cannot be gated where its output is prose.** The by-product test says *what
> survives*; this says *what a mechanism can observe*. Together they explain every verdict above:
> obligation 9 is a healthy by-product **and** unwatchable, so accept it; item 2's four labels are
> neither, so repair the spec rather than gate it; the scratch path is not prose at all — it is a
> **path**, which is why R1 works there and only there.

## Honest limits

- **`.2` decides; it does not build.** `.6` and `.7` are registered with their failure modes stated
  (`0041` §(f) route 2). Nothing here is repaired by this record alone.
- **The staleness census resolves 211 of 250 commits (84.4 %).** The 39 it does not resolve are 29
  where `next_action` names no backticked leaf (legitimately — *"pick the next tree"*) and 10 where
  the named leaf carries no status in either place. No claim is made about those.
- **That denominator MOVES, and a re-run will not reproduce 211 exactly.** The census walks the
  newest 250 commits from `HEAD`, so every new commit shifts the window: re-run one commit later it
  reads **212**. The **stable** claim — the one the verdict rests on — is `STALE = 0`, and the
  resolved count is reported so a reader can see how much of the window the predicate actually
  covers. Stated here because a *"recorded number that no longer reproduces"* is exactly the trap
  §(e) is about, and the distinction between a **drifting denominator** and a **broken proof** is
  not one a reader should have to work out unaided.
- **The 0-of-211 is a claim about this repository's newest 250 commits**, not a general one, and it
  is the number that would change the verdict if it moved.
- **Three of the four verdicts are "do not build a gate."** That is a real risk of under-gating and
  it is stated rather than presented as thrift: the evidence for each is a measurement, and each
  names what would reverse it.
- **This record does not re-run `.1`'s classification.** Six of its twenty obligations changed; the
  other fourteen are taken as measured at `1dedbd8` and are not re-scored here.

## What this decision does NOT license

1. **Not a general licence to decline gates.** Each verdict names its evidence and its
   reversal condition. *"Prose is unwatchable"* applies to prose — it says nothing about paths,
   counts, digests, staging, or file shape, all of which this repository gates today.
2. **Not a licence to weaken item 2.** `.6` repairs what it *names*, never what it *requires*: the
   leaf must still carry what changed, why, the validation run, and its measured effect —
   `0053` made that the only live-doc evidence surface and this record does not touch it.
3. **Not a licence to write scratch off-volume.** `0031` §1 is unchanged and absolute; §(d) declines
   a *check*, not the *obligation*.
4. **Not a licence to treat a `reverify:` as proof of a card.** §(e) measured the opposite.
5. **Not a licence to skip re-deriving a stale denominator.** §(a) exists because a measurement six
   days old had lost five of its twenty members while its count held.

## Consequences

- `UNGATED-PRACTICE-AUDIT.2` closes. Its docket of four is decided: **one repair (`.6`), one
  recorded acceptance (obligation 9), one repair-plus-accepted-residue (`.7`), one routed (`.5`)**.
- **`.6`** rewrites `COMMIT.md` item 2 to describe its host, and re-derives `.1`'s denominator
  afterwards so the change does not silently invalidate the measurement — the discipline `.4`
  established and §(a) shows was necessary.
- **`.7`** names `.cache/scratch/` as the on-volume default in the agent-facing read path.
- **`.5`** gains the `reverify:`-coverage leg and the 23-card no-`reverify:` denominator.
- The rule that outlives this record: **before deciding what a measurement implies, check that the
  document it measured still says what it said.** A stable count is not a stable set.
