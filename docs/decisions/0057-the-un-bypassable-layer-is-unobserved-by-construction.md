---
id: the-un-bypassable-layer-is-unobserved-by-construction
title: E4 is the layer that **cannot be defeated from a clone** and the only layer **nothing in the repository can read** — its verdict lives behind an API, and `DOCTRINE_ENFORCEMENT.md` §4(3) requires every check to be network-free, so *"is CI green?"* is structurally ungateable rather than an unwritten check
answers:
  - "why does no doctrine check whether CI is green"
  - "can a doctrine check call the github api"
  - "how long was ANVIL's CI red before anyone noticed"
  - "what is the E4 honest limit in practice"
  - "is 'only as strong as CI actually running' a real limit or a formality"
  - "does WORKFLOW-PARSE mean CI is now watched"
  - "what class of CI defect is gated and what class is not"
  - "why can't the pre-commit driver observe a red build"
  - "who reads CI's verdict in this project"
  - "should CI run on a schedule"
date: 2026-08-12
status: accepted
tags: [doctrine-enforcement, ci, e4, honest-limits, gate-quality, measurement, workflow, north-star]
evidence: docs/tasks/CI-GATE-HEALTH.md (`.1`'s root-cause of all three defects from CI's own artifacts; `.2`/`.3`/`.4`'s repairs; `.7`'s `WORKFLOW-PARSE` registration); DOCTRINE_ENFORCEMENT.md §7 (the E1→E4 layering and the *"cannot be defeated from a clone"* claim), §4(3) (deterministic, no network) and §9 (the honest-limits list this record is cited from); scripts/check_workflow_parse.sh; scripts/control_workflow_parse.sh; docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md
reverify: "! grep -lE 'gh api|curl |wget |https?://[a-z]' scripts/check_*.sh knowledge-map/scripts/check_*.sh scripts/verify_changes_archive.sh; echo network-free-exit=$?; bash scripts/check_workflow_parse.sh; echo workflow-parse-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so leg 2 was unreachable until REVERIFY-EXECUTABILITY.6c3. LEG 1 ALSO HAD ITS SHAPE REPAIRED AND THE DEFECT WAS SUBTLE: the claim is that the grep matches NOTHING, and a grep that matches nothing exits 1 -- so the field as published reported FAILURE on the very outcome it asserts, which .6c1 measured when it executed the worklist. The leading bang inverts it, so network-free-exit=0 now MEANS the claim holds and any other value is a real finding. Expect no matching filenames printed: not one registered doctrine check reaches the network, so not one of them CAN read CI verdict. That is the whole argument -- the limit is a consequence of section 4(3), not an omission anybody chose. LEG 2 is the class that IS gated. Both together are the boundary this record draws. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0057 - CI-GATE-HEALTH.8: the un-bypassable layer is unobserved by construction

- Date: 2026-08-12
- Status: accepted
- Tree: `CI-GATE-HEALTH.8` (`.1` measured it; `.7` gated the part that is gateable)

## Context

`DOCTRINE_ENFORCEMENT.md` §7 calls **E4 — CI** the un-bypassable backstop: *"`--no-verify`
cannot reach it, so a non-compliant branch **cannot merge**."* §9 already concedes the
matching limit in one clause — *"only as strong as CI actually running"* — and states it in
the abstract, beside limits about bypassable hooks and gameable evidence.

`CI-GATE-HEALTH` turned that conceded clause into a **measurement**, and the measurement is
worse than the clause suggests.

**The un-bypassable layer had not been green since at least `2026-06-24`.** Seven weeks, with
**three unrelated defects** accumulated behind it, each with a different cause and none
visible to any gate in this repository:

| # | Defect | First red | How it hid |
| --- | --- | --- | --- |
| 1 | the job exceeded `timeout-minutes: 45` — `cargo test` cancelled at 2,644 s, against 2,464 s green six weeks earlier | `2026-07-25` | a **threshold crossed by drift**, so the run's conclusion changed from *failure* to *cancelled* |
| 2 | `mdbook test book` failed on two untagged fences compiled as Rust doctests | `2026-06-24` | **masked by (1)** — once the timeout fired, the step never ran at all |
| 3 | `.github/workflows/action-selftest.yml` had **never parsed** since it landed | `2026-06-21` | a run with **zero jobs**; GitHub's only tell is that it lists the workflow by **path** rather than by `name:` |

None of this was found by a gate. It was found because a human asked about one failed run.

## The finding

> **E4 is simultaneously the layer that cannot be defeated from a clone and the layer that
> nothing in the repository can read.**

The two properties have the same cause. CI is authoritative *because* it runs server-side,
outside the clone — and that is exactly why its verdict is unreachable from inside the clone.
The strength and the blindness are the same fact seen from two sides.

## Decision

**Record this as a structural limit of the architecture, not as a missing check**, and cite
it from `DOCTRINE_ENFORCEMENT.md` §9 so the abstract clause carries its measurement.

### (a) Why no ordinary doctrine check can observe it — the part a later session would re-derive

This is the load-bearing paragraph, because *"nobody wrote that check yet"* and *"that check
cannot exist"* look identical from outside and lead to opposite next actions.

`DOCTRINE_ENFORCEMENT.md` §4 requires every check to be **deterministic** — *"(3) Same
repository state → same verdict. **No clocks, no network**, no randomness"* — and to **read
the repository** (§4(4)). CI's verdict is neither: it is a property of a *run*, it lives
behind `api.github.com`, it changes without the tree changing, and it does not exist at all
for a commit that has never been pushed.

A check for *"is CI green?"* would therefore have to **violate the contract that makes every
other check trustworthy**. It could not be re-run to the same answer, it would fail on an
aeroplane, and it would gate the local commit path on a remote service. **Re-verify it
rather than believe it:** `grep -lE 'gh api|curl |wget |https?://[a-z]'` over every
registered check returns **nothing**. Not one of the eleven can read CI's verdict, and that
is a consequence of §4(3) rather than an omission anybody chose.

**So the gap is not fillable by writing a better check.** It is fillable only by something
outside the doctrine-check contract — and what that should be is not this record's to decide.

### (b) What `.7` fixed, and the boundary it did not move

`CI-GATE-HEALTH.7` registered `WORKFLOW-PARSE`, which asserts that every tracked
`.github/workflows/*` and `action.yml` parses and carries a mapping document. That closes
defect (3)'s **class**: a workflow that cannot be scheduled at all can no longer be committed.

**It does nothing about defects (1) and (2), and the distinction is the useful one:**

| Class | Example | Observable from the clone? |
| --- | --- | --- |
| CI cannot **start** | an unparseable workflow | **yes** — `WORKFLOW-PARSE`, since it is a fact about a tracked file |
| CI starts and **fails** | `mdbook test book` at exit 101 | **partly** — the underlying oracle is re-runnable locally, but *"did CI run it"* is not |
| CI runs and its **verdict is never read** | a red run nobody opens | **no** — this record's subject |

`.7` narrows the first class to empty. The third class is untouched, and nothing in this
repository narrows it.

### (c) What is deliberately NOT decided here

**Whether CI should run on a schedule as well as on push is not proposed.** `CI-GATE-HEALTH`
records it as an owner-facing question on cost grounds, and a decision record is not the
place to mint workflow policy. The observation that motivates it is recorded plainly and left
there: **a gate that runs only on push, at an owner-set push cadence of 250
([`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) §(d)), can be red for weeks
by construction** — which is precisely what happened.

> **Pointer repaired, claim left intact ([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)):
> the cadence is **300** since `0041` §(d.5) (`2026-08-28`), and the citation above should be read as
> §(d.5). The sentence's claim is unaffected and is now better supported, not worse — a larger
> cadence lengthens the window in which a gate that only runs on push can be red. `250` was the
> number when this record was written, and it stays as the dated figure the argument was made on.**

## Consequences

- `DOCTRINE_ENFORCEMENT.md` §9's honest-limits list cites this record, so the clause *"only
  as strong as CI actually running"* now carries a measured instance and a mechanism.
- The registry gains no doctrine from this record. `WORKFLOW-PARSE` (`.7`) is the only
  mechanization the finding supports.
- `CI-GATE-HEALTH.6` still owns confirming the three repairs against the real GitHub on the
  next push the cadence produces — **which is this limit in miniature**: an obligation that
  exists only because nothing in the repository can read the answer.

## The transferable rule

**Ask which artefact the harm lands on, and confirm something reads it.** A check and the
thing it protects can live on different artefacts, and when they do, green means *the check
ran* — never *the artefact is sound*. E4's verdict is one such artefact; the rendered page is
another, and [`MARKDOWN-TABLE-CONTINUITY`](../tasks/MARKDOWN-TABLE-CONTINUITY.md) found half
of §10's own registry invisible on the same day, for the same reason. When the unread
artefact is *also* the thing you call un-bypassable, the confidence it produces is inverted:
**the strongest-sounding layer is the one with the least local evidence behind it.**
