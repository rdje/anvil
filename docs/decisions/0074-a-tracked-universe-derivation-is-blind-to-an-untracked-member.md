---
id: a-tracked-universe-derivation-is-blind-to-an-untracked-member
title: A tracked-universe derivation is blind to an untracked member — a registered doctrine had no tracked control, and the sweep of "every control this repository tracks" could not have said so
answers:
  - "does BOOK-LINK-TARGETS have a control"
  - "why did the control sweep miss a control"
  - "what happens to a recorded reason that expires"
  - "how do I promote a scratch producer without changing its measurement"
  - "what is scripts/control_book_link_targets.sh"
  - "what are scripts/book_link_scan.py and book_link_source.py"
  - "why does the untracked-producer census still flag a promoted file"
date: 2026-08-15
status: accepted
tags: [claim-verification, gate-quality, negative-control, honest-limits, measurement, task-tree]
evidence: "scripts/control_book_link_targets.sh, scripts/book_link_scan.py, scripts/book_link_source.py (the three promotions); scripts/untracked_producer_census.py (the sweep that located them, .1b); scripts/sweep_controls.py (the sweep that could not see them, .1c); docs/tasks/CLAIM-VERIFICATION-ADOPTION.md (leaf .1f); docs/tasks/BOOK-LINK-INTEGRITY.md (the closed tree whose stated reason expired); docs/tasks/BOOK-PARAGRAPH-BLOBS.md leaf .4 (the promotion that already happened); docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md (the sweep this corrects additively); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md; docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md; TOOLBOX.md §6 and §7"
reverify: "bash scripts/control_book_link_targets.sh; echo control-exit=$?; mdbook build book && python3 scripts/book_link_scan.py && python3 scripts/book_link_source.py; echo book-links-exit=$?; python3 scripts/sweep_controls.py; echo sweep-exit=$?; python3 scripts/untracked_producer_census.py; echo producers-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2, 3 and 4 were unreachable until REVERIFY-EXECUTABILITY.6c4. LEG 1 expects 0 failed and the tree CLEAN afterwards, its trap restoring the victim chapter. LEG 2 chains three commands with && because they are ONE assertion -- 0 dead in every class -- and it needs mdbook, exiting nonzero without it rather than skipping (0113 rule: an absent tool is a loud failure, never a silent pass). DO NOT PIN THE DENOMINATORS: 1,146 rendered and 72 authored when this record landed, against 1,136 and 71 at BOOK-LINK-INTEGRITY.1, the same quantity in a larger book. WHAT IS PINNED IS THE ZERO. LEG 3 expects every class empty; its executable and control totals are DERIVED from git ls-files and GROW, so 33 and 14 are dated observations per 0114. LEG 4 expects 5 cited, not 7, with the three repro.sh rows unchanged: two promotions cleared by basename collision and two rows REMAIN by design, which section (d) explains. This record is falsified if a control for a registered doctrine is ever found outside scripts/ again without the sweep reporting it. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0074 - `CLAIM-VERIFICATION-ADOPTION.1f`: a tracked-universe derivation is blind to an untracked member

# Context

`.1b` swept the ignored-file listing (`CLAIM_VERIFICATION.md` §7 item 3) and located **four**
scratch producers cited by tracked documents. `.1f` had to dispose of each: **promote** where
a later leaf will re-run the number, **re-label not-durable** where it is one-time archaeology,
or — since [`0073`](0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md)
— **promote and correct**. Four candidates, and the four verdicts are not the same.

# Decision

**(a) One of the four was never a breach: it had already been promoted, and the citation is
the promotion's own record.** `target/tmp/book-blob/census2.py` is cited by
`BOOK-PARAGRAPH-BLOBS.4` — a leaf whose *Goal* is literally *"promote the measuring
instruments out of gitignored `target/tmp/book-blob/` into `scripts/`"*, `done`, with
`scripts/book_prose_census.py` as the result and *"all 12 block sizes identical to
`target/tmp/book-blob/census2.py`"* as its acceptance evidence. The citation names the
**baseline a promotion was validated against** — a historical fact, correct where it stands
and not to be "repaired". `.1b` published these as *candidates, not verdicts*; rendering the
verdict is what `.1f` was for, so this is the design working, not a correction to `.1b`.

**(b) Two were untracked BY AN EXPLICIT DECISION WHOSE STATED REASON HAD EXPIRED.**
`BOOK-LINK-INTEGRITY.1` recorded: *"Kept at `.cache/book_link_scan.py` and
`.cache/book_link_source.py` — untracked by design, since `.3` and not `.1` decides whether a
mechanism is warranted, and committing a script under `scripts/` would preempt that."* That
was right when written. **`.3` has since decided** — it produced
`scripts/check_book_link_targets.sh` and the `BOOK-LINK-TARGETS` doctrine — and the tree is
now `closed`. Nothing re-examined the retention. Meanwhile
`DOCTRINE_ENFORCEMENT.md` §10 rests that doctrine's *anchors are deliberately out of scope*
ruling on **this instrument's measurement**, so a live scope decision was cited to a number
nobody could re-run. Both promoted; both re-derive **0 dead** in every class.

**(c) The fourth is the finding: a REGISTERED doctrine had NO TRACKED CONTROL.**
`.cache/book_link_controls.sh` is the 10-row negative-and-positive control for
`scripts/check_book_link_targets.sh`, cited in **12 places** including
[`0047`](0047-negative-control-carrier-is-the-mutation.md) and
[`0054`](0054-ungated-practice-treatments-and-the-prose-gate-limit.md). Promoted as
`scripts/control_book_link_targets.sh`, it becomes the **14th** tracked control.
[`0072`](0072-a-constructed-fixture-protects-the-input-not-the-premise.md) reported firing
*"every control this repository tracks"* — **13** — and that sentence was exactly true and
materially incomplete, **because a universe derived from `git ls-files` cannot contain a
member that is not tracked**. The sweep could not have flagged it; the sweep that could was
`.1b`'s, which walks the *ignored* listing. **Neither instrument alone closes the class, and
the pairing is the mechanism** — the same complementarity `.1b` recorded for `census2.py`,
arriving on a second subject. This is
[`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md)'s shape a third time:
*the derivation's own scoping is its blind spot.* `0072`'s *"what this sweep cannot observe"*
is corrected **additively** here — it should have named this, and did not.

**(d) A promotion that RENAMES strands its landed citations, and the census says so.**
`untracked_producer_census.py` excludes a candidate whose basename collides with a tracked
one — a proxy for *"this has been promoted"*. It works for the two promoted under their own
names and **cannot** work for the control, deliberately renamed to
`control_book_link_targets.sh` so it joins the sweep's `control` class. Twelve landed
citations still name `.cache/book_link_controls.sh`, and
[`0038`](0038-changes-md-position-repair-by-pointer.md) /
[`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md) forbid rewriting them. So the
cited count moves **7 → 5** rather than 7 → 4, and the residue is **named rather than
absent**: one deliberate rename, one historical baseline citation (§(a)). **The tidier
disposition was available and was refused** — promoting under the original basename would
have cleared the census and left a control outside the control sweep, which is the defect
`0072` exists about. *A control that runs beats a census that reads clean.*

**(e) The promotions changed no measurement, and that was proved rather than intended.**
`BOOK-PARAGRAPH-BLOBS.4`'s standard — *"a promotion that changes the measurement is a new
instrument, not a promotion"* — was met by editing only the docstring and usage line and then
running both versions and comparing output with `cmp`: **byte-identical**. The denominators
have moved since publication (**1,136 → 1,146** rendered, **71 → 72** authored) because the
book grew; the claim — **0 dead** — reproduces, and a zero over a *larger* population is the
stronger result. Neither promoted census carries a `--self-test`, which is disclosed rather
than implied: promotion makes a number re-runnable (leg 3); it does not make the instrument
controlled. Their anti-vacuity guard is the **denominator printed beside every zero**.

# Consequences

- **Before trusting a sweep, ask what its universe is derived FROM.** Tracked-file, ignored-file
  and registry-derived universes each have a complement they cannot see, and the complement is
  where the interesting member sits. Say which one a number came from.
- **A recorded "we can't yet, because X" needs an owner, because nothing re-examines it when X
  goes away.** Here X was *"`.3` has not decided"*; `.3` decided, the tree closed, and the
  retention outlived its reason by two weeks. This is the same shape as `0071`'s pair-7 note,
  which is the second instance — enough to state as a rule rather than an anecdote.
- **The control surface is 14 tracked controls, and `sweep_controls.py` now fires all of them.**
  Adding the 14th also surfaced an eighth summary shape (`passed=n failed=0`) the sweep's parse
  did not know, and it failed **loudly** — reporting the member as `DISAGREEING` rather than
  green. An unknown shape must always fail that way round.
- **Honest limit, unchanged:** nothing re-runs any of this. `0 of 33` control modes execute at
  E3 or E4, and promotion did not change that — it changed only whether a reader *can* run them.
