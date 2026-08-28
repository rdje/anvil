---
id: a-debt-baseline-ratchets-the-declaration-not-the-measurement
title: A transition debt's baseline ratchets the DECLARATION, not the measurement — which quantity "its baseline cannot increase across revisions" governs, ruled where two mechanisms gave opposite verdicts on one relation
answers:
  - "what does a transition debt's baseline actually bound"
  - "may a live document with an entered transition debt grow"
  - "why did --debt and check_live_doc_containment.py disagree about one event"
  - "what bounds the ACTUAL size of a surface that carries a transition debt"
  - "what is allowance_bytes in the live-doc registry for"
  - "why was L5's actual-versus-baseline assertion removed"
  - "how does the containment checker resolve its across-time comparison basis"
  - "may a correctness repair be blocked by a size ratchet"
date: 2026-08-17
status: accepted
tags: [live-document-containment, transition-debt, doctrine-reading, feedback-full-factorization, comparison-basis, honest-limits]
evidence: "LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the four transition-debt sentences quoted verbatim below); scripts/check_live_doc_containment.py leg L5 (the losing mechanism, repaired here) and its --self-test rows F19 / F21 / T2 / F22 / F23; scripts/live_doc_inventory.py --debt legs (e) / (g) and _debt_row's +ALLOW verdict (the winning mechanism, unchanged); docs/live-doc-registry.json (the control-plane transition debt pinned at 35,349 B for the `task-trees` record, and the 15 surface debts of which 11 declare allowance_bytes); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md leaves -3.16 (the 1 B rise that fired it) and -3.33 (this ruling); docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md (the basis this leg imports); docs/decisions/0038-changes-md-position-repair-by-pointer.md and 0031-ssd-volume-exclusivity.md (a sealed part is immutable, which is what leaves the largest counterexample with no legal repair); COMMIT.md step 2 and DOCTRINE_ENFORCEMENT.md section 6 (the mandate to write measured evidence into docs/tasks/)"
reverify: "python3 scripts/check_live_doc_containment.py --self-test; echo selftest-exit=$?; python3 scripts/live_doc_inventory.py --debt --json; echo debt-json-exit=$?; python3 scripts/live_doc_inventory.py --debt; echo debt-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c4. THE FOUR LOAD-BEARING ROWS IN LEG 1 ARE F19, F21, T2 AND F23, AND THEY MUST BE READ AS A SET. F19 is a RECORDED REVERSAL: the same constructed input asserted EXIT_BREACH before this ruling and is silent after it. F21 and T2 sweep the PRIOR pin one byte either side of the standing one and require OPPOSITE verdicts, which is the rung-R1 parameter sweep that proves the surviving predicate is live rather than inert. F23 is what makes the repair a repair rather than a deletion: a second record crossing the tighter limit was invisible before, because it hid under the pin. S3 is the anti-vacuity row, requiring the LIVE across-time basis to RESOLVE, since F21 and T2 would both still pass if previous_registry() returned nothing in service. LEGS 2 AND 3 ARE THE FALSIFICATION, AND THE APPLICATION OF THE DELETED PREDICATE IS A READER STEP rather than a hoisted command, per .6c batch rule: take leg 2 rows and apply actual > baseline to them; it fires on several while leg 3 exits 0. THE FIRING SET AND ITS DRIFTS ARE NOT PINNED and must be re-derived -- every commit moves them. THIS RECORD IS FALSIFIED the day the doctrine is amended to bound a debted surface actual by its pin, or the day a debted surface is found growing past its ceiling with this checker green. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0083 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.33`: which quantity the ratchet governs

## Context

Two mechanisms in this repository implement the same transition-debt sentence of
[`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../../LIVE_DOCUMENT_SIZE_CONTAINMENT.md), and on
`2026-08-17` they gave **opposite verdicts on one relation**.

[`-3.16`](../tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md) repointed a remediation
owner from a 43-character predecessor id to its 44-character successor. That moved the
`task-trees` record of `docs/live-doc-registry.json` from **35,349 → 35,350 B**, one byte
above the baseline the control plane's own transition debt pins, and
`scripts/check_live_doc_containment.py`'s `L5` leg reported:

> `transition_debt BASELINE for record_bytes is 35349 and actual is 35350 — a debt baseline may fall and may never rise`

Meanwhile `scripts/live_doc_inventory.py --debt` exits **0** with five surface debts whose
measured actual stands **above** the baseline they pin, the largest by **+14,107 B**.

That is `DOCTRINE_ENFORCEMENT.md` §9's *same-claim-twice* test — *find a claim published
twice and check both copies get the same verdict* — failed by **two mechanisms** rather than
by one predicate. It is not a defect in either implementation until the sentence is read, so
what was needed was a ruling and not a patch.

### The doctrine's four sentences, verbatim

> At first adoption, a surface already beyond warning or rollover may be entered as explicit
> transition debt **only with its exact measured baseline**, named remediation owner, deadline
> or ordered frontier, and unchanged ceiling. **Only records required to complete the
> containment transition may extend a rollover-debt surface; ordinary unrelated growth remains
> prohibited.** The debt exception ends when the migration lands and **can never excuse ceiling
> overflow**. **Its baseline cannot increase across revisions, but an atomic content reduction
> may lower it so the ceiling can ratchet down.** The current baseline plus **owned allowance**
> must fit below the ceiling.

Two readings of the fourth sentence were live, and a third had to be tested rather than
assumed away:

1. **The DECLARATION reading.** The ratchet governs the pinned number in the registry: it may
   not be edited upward across revisions of that file, and an atomic content reduction is what
   licenses editing it down. This is what `--debt`'s leg (e) implements, comparing the
   declaration against a prior revision.
2. **The MEASUREMENT reading.** The ratchet governs the measured size: once a debt is entered,
   the surface may never exceed the pin. This is what `L5` implemented.
3. **The DISCRETIONARY-PROSE reading.** `L5` is right, and *"only records required to complete
   the containment transition may extend"* is a permission no gate can read, so the honest
   mechanization is to forbid all growth — with the consequence that a debted record must
   **shrink before it may be corrected**.

## Decision

**Reading 1 binds. The baseline ratchets the DECLARATION.** The measured quantity is bounded
by the **inclusive ceiling**, which the doctrine says a debt *"can never excuse"* — enforced
unconditionally by this checker's `L4` for the control plane and `C1` for a surface — and not
by the pin.

Four independent arguments, of which three are measurements rather than readings.

**(a) Every clause of the sentence is about a declared value.** A *revision* is something a
tracked file has and a measurement does not. *Lowering* is something an author does to a
number, not to a size. And the purpose clause names the whole point: *"so the ceiling can
ratchet down"* — the baseline exists to let an inclusive ceiling follow a surface downward as
it shrinks. Under reading 2 that clause is inert, because a pin that already forbids growth
needs no separate justification for being lowered.

**(b) The measurement reading fires on 5 of 15 live surface debts while `--debt` exits 0.**
Handed `--debt`'s own inputs, the deleted predicate reports breaches on `docs/tasks/`
(+14,107 B), `SESSION_BOOTSTRAP.md` (+1,413), `KNOWLEDGE_MAP.md` (+547),
`docs/TASK_TREE.md` (+301) and `README.md` (+272) — the smallest of them **272×** the one-byte
rise that actually failed the checker.

**(c) The largest of those five has no legal repair in either direction, which is what kills
reading 3.** `docs/tasks/`'s pinned worst part is `STRUCTURED-EMISSION-EXPANSION.md`
(571,398 B at pin) and its measured worst part is now
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md` (585,505 B). **Both are `sealed`**, and
[`0038`](0038-changes-md-position-repair-by-pointer.md) and
[`0031`](0031-ssd-volume-exclusivity.md) forbid editing a sealed part. So the +14,107 B is not
growth at all — it is the *max over parts* moving to a file that was always that size — and
reading 3's prescription (*shrink before you may correct*) names an act the repository
forbids. A reading that requires a forbidden act is not the reading.

**(d) Reading 2 makes the doctrine forbid what the commit workflow mandates, and makes a
declared registry field dead.** `COMMIT.md` step 2 and `DOCTRINE_ENFORCEMENT.md` §6 require
every code change to write its measured validation into the owning leaf under `docs/tasks/` —
a surface carrying a live debt. Under reading 2 that is a breach on every commit. And
`allowance_bytes`, declared on **11 of 15** debt records as *"the surface's own measured
transaction quantum… one ordinary update"*, would describe a quantity no debted surface is
ever permitted to spend. A reading under which a governing document contradicts another and a
declared field means nothing is the weaker reading of two.

**The event that fired this is the centre of the permitted class, not its edge.** *"Only
records required to complete the containment transition may extend a rollover-debt surface"* —
and what extended it was repointing a remediation owner onto a successor that can act, which
is the containment transition proceeding.

### What replaces the deleted assertion — this is a repair, not a loosening

`-3.33`'s acceptance forbade loosening a gate to fit its instance. `L5` therefore gains two
assertions it did not have, and both are coverage rather than compensation:

- **The debt names its subject and covers every record over the limit.** The doctrine admits
  *"a surface already beyond warning or rollover"* — one named thing with its own exact
  measured baseline — so a debt entered for record *X* says nothing about record *Y* crossing
  the same limit later. Until now a second record over the tighter limit was **absorbed in
  silence** as long as it stayed below the pin.
- **The pin is held against the previous revision** — the clause `L5`'s message was quoting
  and its code was not running.

### The across-time basis is `0067`'s, imported rather than re-derived

A change-scoped assertion has three candidate bases and *they coincide the moment the commit
lands*, so the obvious *worktree vs `HEAD`* is identically empty at every CI checkout and would
read green forever at the layer
[`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md) says nothing in the
repository can observe. [`0067`](0067-a-change-scoped-gate-must-name-its-comparison-basis.md)
already ruled this — the **INDEX against `HEAD` when something is staged, `HEAD` against
`HEAD~1` on a clean tree** — and `scripts/part_change_gate.py` implements it, so the resolver
is imported. The basis is **printed on every run**, and its vacuous case announces itself as
`(absent)` rather than passing quietly.

`--debt` keeps its `HEAD:`-only basis **deliberately**, and the difference is not an
inconsistency: it is a hand-run instrument whose exit code is declaration health, it is
registered in no gate, and its subject is the unstaged edit sitting in the worktree. `0067` is
a ruling about a *gate*, and `L5` is the leg that becomes one at `-3.3`.

### `feedback_full_factorization` is satisfied by SCOPE, and the split closed a hole

This checker's own class-subtraction table read *"an unauthorized ceiling increase / rewritten
debt → `--debt`'s across-time clauses"*. That was not merely imprecise — it hid a gap.
`--debt` iterates `registry["surfaces"]`; the control plane's own transition debt is a key of
`control_plane.tighter_limit`, so **no across-time clause reached it** and its pinned baseline
could have been rewritten upward with nothing to say so. The registry looked like it had two
opinions about one clause when in fact it had one mechanism aimed at the wrong quantity and
none aimed at the right one. The table now splits by **subject** — surfaces / control plane —
not by predicate.

## Consequences

- **`scripts/check_live_doc_containment.py` exits 0**, which is the unblock condition
  `-3.3` states and tests by *running* the checker rather than by reading a commit log. The
  1 B rise stands, the pin stays at 35,349, and `-3.28` still owns paying the debt down.
- **A debted surface's measured size is bounded by its ceiling and by nothing tighter.** Said
  plainly because it is the ruling's cost, not a detail: between the pin and the ceiling there
  is no mechanical bound, and *"ordinary unrelated growth remains prohibited"* stays prose that
  no gate reads — `DOCTRINE_ENFORCEMENT.md` §9's last honest limit, on a fifth surface.
- **The obvious mechanization of that prose was measured and declined here rather than left
  unexamined.** Bounding the actual by `baseline + allowance_bytes` is available and reads
  naturally, and all five drifting surfaces currently fit inside their own allowance — but
  `docs/tasks/` sits at **14,107 of 14,312 B**, so the predicate would block roughly the next
  ordinary commit, and every commit writes a Verification Log into `docs/tasks/`. That is
  reading 2's collision again at a larger radius. Declined **on the measurement**, with the
  number, so a later leaf can re-take it rather than rediscover it.

  > **CORRECTED AT `-3.37`, `2026-08-17`, on an owner challenge — additive, no landed byte
  > rewritten** ([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md);
  > [`0064`](0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(f) is the worked
  > precedent). **The bullet above states the right conclusion for the wrong reason, and the
  > reason was inferred rather than run.** Re-derived by executing the predicate over every
  > debt record: it fires on **0 of 15** today, and it would *not* block the next ordinary
  > commit. The 205 B of room on `docs/tasks/` is against `worst_bytes`, which is a **max over
  > parts** currently held by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md` at 585,505 B — a
  > **`sealed`** file that cannot grow, as are the next two largest. A Verification Log is
  > written into the **active** part, and the largest active part measures **431,714 B**,
  > i.e. **153,791 B below** the 585,710 B threshold. So *"every commit writes a Verification
  > Log into `docs/tasks/`"* is true and **irrelevant to this quantity**.
  > **The decline still stands, on a better reason that the same run produced:** for
  > `task-strees`' own record the threshold **585,710 B** sits **18 B below the per-part
  > ceiling of 585,728 B**, so where the predicate binds tightest it is not an independent
  > bound at all — it is the ceiling with rounding noise — while on the other twelve it is
  > slack of 1,514 B to 25,613 B. A predicate that is redundant where it is tight and loose
  > where it is not adds no coverage, which is the honest ground for declining it.
  > **The first bullet above is unaffected and was measured, not argued:** `docs/tasks/`
  > stands **14,107 B above its pin and 223 B below its ceiling** and this checker exits **0**,
  > so *"no mechanical bound between pin and ceiling"* is a live execution result.
- **A drift is now REPORTED even though it is not failed.** The pin, the subject, the live
  drift and the prior pin print on every run. A number nobody can see is how a debt stops being
  observed at all, and the deleted assertion was — whatever else was wrong with it — the only
  thing that made this one visible.
- **`F19` is a recorded reversal.** The row asserted `EXIT_BREACH` on this exact constructed
  input before the ruling and is silent after it. Written into the row rather than quietly
  flipped, on `control_markdown_tables.sh`'s `-2.25` precedent.
- **This record does not amend the doctrine.** `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` is unchanged;
  its sentence was not wrong, it was read against the wrong quantity by one implementation. The
  registry's own debt note now carries the ruling additively at the point of the ambiguity
  ([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)'s form: the pointer is
  extended, the landed claim is not rewritten).
