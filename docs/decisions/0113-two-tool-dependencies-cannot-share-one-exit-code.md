---
id: two-tool-dependencies-cannot-share-one-exit-code
title: The mdBook half of the local/CI divergence closes in a SIBLING gate, not a flag on the lint gate — because two tool dependencies cannot share one exit code — and an absent mdBook is exit 2 rather than the one skip that might have been defensible
answers:
  - "how do i run ci's mdbook steps locally"
  - "which command mirrors mdbook build and mdbook test before a push"
  - "why is there a separate book gate instead of a --with-book flag on hygiene.sh"
  - "what does exit 2 from scripts/book_gate.sh mean"
  - "why does the book gate refuse instead of skipping when mdbook is missing"
  - "where is the mdbook version ci installs written down"
  - "may i hardcode the mdbook version in the download url"
  - "where does the local gate look for the pinned mdbook"
  - "why does mdbook test run under rustup run"
  - "why is the workflow-env reader a shared library"
date: 2026-08-28
status: accepted
tags: [ci, gate-quality, mdbook, toolchain, doctrine-enforcement, rejected-alternatives, honest-limits, workflow]
evidence: "docs/tasks/CI-GATE-HEALTH.md `.20` (the divergence, measured while verifying a push) and `.23` (this ruling); scripts/book_gate.sh; scripts/control_book_gate.sh (39 rows, 0 failed); scripts/workflow_env.sh; scripts/control_hygiene.sh (27 rows, 0 failed, unchanged across the extraction); .github/workflows/ci.yml `CI_MDBOOK_VERSION` and the Install mdBook step; COMMIT.md workflow step 11; DOCTRINE_ENFORCEMENT.md §1, §4(3), §6.1, §9; TOOLBOX.md §6 (a nonzero exit is not automatically 'the check fired'); docs/decisions/0033 (the shadow test); docs/decisions/0047 (rung R1); docs/decisions/0057 (the un-bypassable layer is unobserved by construction); docs/decisions/0107 (the Rust pin); docs/decisions/0108 (bind the gate, not the shell; and the refused doctrine); docs/decisions/0112 (a needle is matched against the breach corpus)"
reverify: "bash scripts/control_book_gate.sh; echo control-book-gate-exit=$?; bash scripts/control_hygiene.sh; echo control-hygiene-exit=$?; scripts/book_gate.sh --print-version; echo version-exit=$?; grep -cF $(scripts/book_gate.sh --print-version) .github/workflows/ci.yml; echo one-declaration-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the last three legs were unreachable until REVERIFY-EXECUTABILITY.6c5. Expect 39 passed, 0 failed; then 27 passed, 0 failed, which is what says the shared-reader extraction is faithful; then the value .github/workflows/ci.yml declares for CI_MDBOOK_VERSION; then exactly 1 -- ONE declaration, and no second copy hidden in the download URL. THE FOURTH LEG DERIVES ITS OWN NEEDLE from the reader under test rather than pinning the version literal, which is what stops it going quietly vacuous when the pin moves (0114 amendment .5c). It is the shape .6c5 carried BACK to 0108, whose sibling leg had pinned the toolchain literal instead. control_book_gate.sh REFUSES rather than skipping when CI's mdBook is absent, so a 2 here means the gate could not look, never that it looked and was happy -- the two-outcome collapse this record exists to forbid. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0113 — `CI-GATE-HEALTH.23`: a sibling gate, a declared version, and the skip refused

- Date: 2026-08-28
- Status: accepted
- Tree: `CI-GATE-HEALTH.23`

## Context

[`0108`](0108-a-gate-that-fails-closed-at-the-point-of-use-does-not-need-a-doctrine.md) bound
the local lint gate to CI's Rust toolchain and stated exactly what it left uncovered: *"The
mdBook steps are NOT covered at all: they need `mdbook` on `PATH`, which this gate does not
require."*

`CI-GATE-HEALTH.20` then measured what that costs. `ci.yml` installs a **pinned** mdBook; this
workstation had v0.5.2. So steps 10 and 11 were **the only CI steps with no local mirror at
all** — and they are the two that were dark for nine weeks, whose repair (`.3`) went unconfirmed
**four** times before `.20` finally read a run that reached them.

**The divergence is currently harmless and this record says so.** `.20` ran both book steps on
CI's pinned mdBook *and* on v0.5.2, and both are green on this book. What follows is about the
**class**, not a live defect; dressing a latent risk as a fire is its own failure.

## Decision

### (a) The version becomes a DECLARED KEY, and the workflow edit is proved outside a runner

The version was already pinned — **inside a download URL, as two literals**, the release tag and
the asset name, with nothing reconciling them. A half-edited URL fetches a different mdBook than
the tag names, silently. And it is a pin with **no number a session can read**, which is the
very complaint `ci.yml`'s own comment records about the floating Rust toolchain at `0107`.

So `ci.yml` gains `CI_MDBOOK_VERSION` in its top-level `env:`, and the install step builds its
URL from `$CI_MDBOOK_VERSION` — a **plain shell variable**, not a `${{ … }}` expression, because
workflow-level `env:` is exported into every step's environment. That choice is what makes the
edit provable **without CI**: the URL template is extracted from the step's own `run:` body,
expanded with the value read from the `env:` key, and the result is byte-identical to the URL
that was there before and returns **HTTP 200**. `0057` says a clone cannot read CI's verdict;
it does not say a workflow edit cannot be verified at all, and here the verification is
ordinary shell.

The literal now appears **exactly once** in `ci.yml`, asserted by a control row rather than
claimed.

### (b) The gate is a SIBLING, not a flag — because two dependencies cannot share one exit code

`--with-book` on [`hygiene.sh`](0108-a-gate-that-fails-closed-at-the-point-of-use-does-not-need-a-doctrine.md)
was the obvious alternative and has real pull: same shape as `--with-tests`, same reader, one
command. It is refused on **composition**, which is a structural ground and not a preference.

`0108` §(b) fixed three outcomes: `0` passed, `1` ran and failed, `2` could not run. Fold a
second tool dependency into that and a **missing `mdbook`** makes the whole gate exit `2` —
suppressing a `fmt`/`clippy` verdict that was perfectly obtainable. One exit code cannot report
*"the Rust half passed and the book half could not run"*, so a single gate over two dependencies
must lose one of the two answers. That is the exit-code conflation `TOOLBOX.md` §6 records the
cost of, reached through composition instead of through a fallback. **Two dependencies, two
verdicts, two scripts.**

### (c) An absent `mdbook` is `exit 2`, NOT a documented skip

This was the open question the leaf was registered with, flagged there as *the one place a
silent fallback might be defensible*. It is refused.

A skip prints a **green for two steps that never ran**. That is `0108` §(b)'s silent fallback in
different clothes, and it is worse here than there, because it would re-create — locally, on
purpose, in the instrument built to prevent it — the exact darkness over steps 10 and 11 that
this tree exists to remove.

**The case for the skip was weighed rather than waved away.** `mdbook` is a heavier optional
dependency than `rustup`, and a gate that refuses is a gate an author cannot run. The answer is
that this gate is **opt-in at `COMMIT.md` step 11**, not on every commit: a refusal therefore
reaches an author only at the moment they were about to hand those two steps to CI, which is
precisely the moment the answer matters. And `exit 2` does not say *do not push* — it says
*this gate did not run*, which is true, and which the script makes actionable by printing the
version-exact install command.

**A wrong-version `mdbook` is `exit 2` too**, never silently used: the version divergence *is*
the subject, so *"found an mdbook and ran it"* must not be reportable as *"ran the gate CI
runs"*. A binary whose `--version` yields no version token is also `exit 2` — *could not
determine* — and never *assume it matches*.

**The repair line is `cargo install`, and that is measured rather than preferred.** A
per-platform tarball table would print a **dead URL on this very workstation**: at v0.4.40
upstream publishes `x86_64-apple-darwin` and `x86_64-unknown-linux-gnu` (both **200**) and no
`aarch64-apple-darwin` (**404**), and this host is Darwin/arm64. A table that goes stale per
host *and* per release loses to one command that is version-exact everywhere.

### (d) The reader is shared; the diagnosis is not

Two callers now read a top-level `env:` key out of `ci.yml`. A second copy of the YAML-AST walk
would be `0033`'s shadow on all three counts — derivable from the first, growth-coupled to it,
silent when the two drifted — so it moves to `scripts/workflow_env.sh` and both call it. The
**messages** stay per-caller: *"that key is the local gate's toolchain"* and *"that key is the
mdBook CI installs"* are different sentences with different repairs, and a generic one would be
neither.

**The extraction is proved faithful by the control that already existed**:
`control_hygiene.sh`'s **27 rows pass across it, unchanged**. That is the cheapest possible
evidence for a refactor and it is the reason the refactor was affordable at all.

The library carries no `TOOLBOX.md` row and no `docs/toolbox/` record, deliberately: that
catalogue lists **instruments** — things an author runs — and this is a function two of them
call. It is reached through its callers and covered by their controls.

### (e) `mdbook test` runs under CI's rustdoc, so the gate reads BOTH pins

`mdbook test` hands every untagged and `rust`-tagged fence to **rustdoc**, so its verdict is a
function of the toolchain as well as of the mdBook — the second half of the same divergence, and
the reason `.20` ran it under `rustup run` at CI's pin. The toolchain is not re-read: it comes
from `scripts/hygiene.sh --print-toolchain`, so `ci.yml` keeps one authority for that number too
and `.21`'s bump reaches this gate with no second edit. An unresolvable Rust pin surfaces **the
pin reader's own diagnosis**, indented — a reason swallowed one layer down is a reason nobody
acts on.

### (f) The doctrine is refused again, on `0108` §(c) unchanged

Registration was available and is declined on the same three grounds, which transfer without
weakening: the rule is an **act** no check inside a clone can observe; the weaker proposition a
check could assert (*the version key is resolvable*) is already **fail-closed at the point of
use**, producing a refusal by name at `exit 2` and never a false green; and what is left is
**instrument health**, which lives in a tracked control under `sweep_controls.py`.

The honest limit is `0108`'s, restated because this gate is *more* skippable than the lint one:
the breach is invisible to a commit that does not run the gate, so a workflow-only edit renaming
`CI_MDBOOK_VERSION` would land and the next author to run the script would find it. Same
reversal trigger: if that happens and is **not** noticed before a push, register it then, from
the occurrence.

## Consequences

- `COMMIT.md` step 11 gains one line — `scripts/book_gate.sh` — beside `hygiene.sh
  --with-tests`, `ci_verdict.sh` and `pin_freshness.sh`. The account lives in
  [`docs/toolbox/book-gate.md`](../toolbox/book-gate.md) and here, which is `0098`/`0099`'s
  factoring and not a concession to the containment ceiling; the part lands at **8,149 B /
  109 lines** against **8,192 / 112**.
- **Every CI step now has a local mirror**, and the two that never had one are the two the tree
  was opened for. `check_doctrines.sh` mirrors step 3; `hygiene.sh` mirrors 6, 7 and (with
  `--with-tests`) 8; `book_gate.sh` mirrors 10 and 11.
- **The control's own floor caught the subject on its first run.** `F2` — *the subject holds no
  copy of the version* — found **three**: two illustrative examples and one dated measurement,
  all in prose. That is `0108`'s lesson recurring in the very next file written under it, so
  `F3` now asserts the same for the **Rust** pin the same script reads. Two numbers read,
  neither held.
- Every needle in the control is matched against **stderr**, per
  [`0112`](0112-a-needle-is-matched-against-the-breach-corpus-not-the-whole-output.md), and
  `P0` asserts the precondition that makes that narrowing meaningful — a compliant run writes
  **0 bytes** to stderr.
- The pinned mdBook lives at `.cache/mdbook/<version>/bin/mdbook`: gitignored, on the repository
  volume (`0031` §1), so nothing is vendored and no binary is tracked — both forbidden by the
  leaf's own acceptance.
