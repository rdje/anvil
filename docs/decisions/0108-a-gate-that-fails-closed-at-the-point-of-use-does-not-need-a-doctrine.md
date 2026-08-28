---
id: a-gate-that-fails-closed-at-the-point-of-use-does-not-need-a-doctrine
title: The local hygiene gate READS CI's pin instead of remembering it — and the doctrine that would watch that binding is REFUSED, because the rule is an act no clone can observe and the weaker proposition a check could assert is already fail-closed at the point of use
answers:
  - "how does the local clippy run on the same toolchain as CI"
  - "which command should i run for cargo clippy and cargo fmt before committing"
  - "why is there no doctrine checking that the hygiene gate can read ci.yml"
  - "should an instrument's own health be a registered doctrine"
  - "may i add a rust-toolchain.toml to bind the local toolchain"
  - "why does the hygiene script refuse instead of falling back to the default toolchain"
  - "what does exit 2 from scripts/hygiene.sh mean"
  - "where is the toolchain the local lint gate runs on written down"
  - "why is cargo test not run on the pinned toolchain by default"
  - "when would the hygiene pin binding get a doctrine after all"
date: 2026-08-28
status: accepted
tags: [ci, gate-quality, toolchain, doctrine-enforcement, rejected-alternatives, honest-limits, workflow]
evidence: "docs/tasks/CI-GATE-HEALTH.md `.19` (the pin, and the owner-delegated call it handed on) and `.22` (this ruling); scripts/hygiene.sh; scripts/control_hygiene.sh (27 rows, 0 failed); .github/workflows/ci.yml `CI_RUST_TOOLCHAIN`; COMMIT.md checklist item 1 and workflow steps 1 and 11; DOCTRINE_ENFORCEMENT.md §1 (an unchecked rule is a suggestion), §4(3) (deterministic and network-free), §6.1 (a box is EARNED, not ticked); docs/decisions/0047 (a doctrine is structurally disqualified where the only commit-visible trace is the author's own claim); docs/decisions/0057 (the un-bypassable layer is unobserved by construction); docs/decisions/0107 (the pin itself)"
reverify: "bash scripts/control_hygiene.sh; echo control-exit=$?; scripts/hygiene.sh --print-toolchain; echo toolchain-exit=$?; ! grep -cF $(scripts/hygiene.sh --print-toolchain) scripts/hygiene.sh; echo no-copy-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the last two legs were unreachable until REVERIFY-EXECUTABILITY.6c5, and the third had to be REWRITTEN TWICE OVER rather than moved. ONE, it pinned the literal 1.98 -- a DEMONSTRATION VALUE CHOSEN RELATIVE TO A LIVE QUANTITY, which is 0114 amendment .5c's pin in disguise: the day the toolchain is bumped, grepping for the old pin proves nothing and the leg stops asserting SILENTLY. The needle is now DERIVED at run time from the same reader the record is about, so it cannot go stale -- 0113's shape, which does exactly this for CI_MDBOOK_VERSION. TWO, the claim is an ABSENCE and a grep that matches nothing exits 1, so the field as published reported FAILURE on the very outcome it asserts; the leading bang inverts it, so no-copy-exit=0 now MEANS the claim holds. That is 0057's shape, which .6c3 repaired in the same way. It also carried a DOUBLED backslash in the pattern (REVERIFY-EXECUTABILITY.9's class), now gone with the literal. Expect 27 passed, 0 failed; then the value .github/workflows/ci.yml declares for CI_RUST_TOOLCHAIN; then a printed 0 -- the subject holds no copy of the pin, it READS one. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0108 — `CI-GATE-HEALTH.22`: bind the gate, not the shell; and refuse the doctrine, out loud

- Date: 2026-08-28
- Status: accepted
- Tree: `CI-GATE-HEALTH.22`
- Activated by: the owner-delegated call `.19` recorded and handed forward

## Context

[`0107`](0107-cis-lint-toolchain-is-pinned-and-it-is-a-second-pin-not-the-msrv.md) pinned
`ci.yml`'s `CI_RUST_TOOLCHAIN` after the first CI run in nine weeks to reach the clippy step
went red on **9** instances of a lint added in the toolchain `stable` had drifted to — a red
nobody caused, on a tree that had not moved. The pin makes CI's verdict *reproducible* and
gives a session a number to install. It does **not** make anyone use it.

That leaves a divergence the pin cannot close by itself. `COMMIT.md` step 1 told an author to
run `cargo clippy --all-targets -- -D warnings`; on this workstation that is a *different lint
set* from the one CI runs, and the 9 errors were literally unobservable here. A number an
author must remember to pass is discipline, not a mechanism, and `DOCTRINE_ENFORCEMENT.md` §1
is explicit that an unchecked rule is a suggestion.

## Decision

### (a) The binding is at the GATE, and the `rust-toolchain.toml` is refused a second time

`scripts/hygiene.sh` **is** the local hygiene command, and it selects its toolchain by reading
`ci.yml`'s own `CI_RUST_TOOLCHAIN`. `ci.yml` stays the only place the number is written — read,
never copied (`feedback_full_factorization`), so the two cannot drift and `CI-GATE-HEALTH.21`'s
bump reaches E3 and E4 with one edit. The subject holds **no** version literal at all, and its
own illustrative examples are deliberately chosen not to be this repository's pin.

A repo-root `rust-toolchain.toml` is the obvious alternative and is refused **twice, on two
different measured grounds**. `0107`: `dtolnay/rust-toolchain` installs with `rustup default`,
rustup's *lowest*-precedence selector, and a repo-root toolchain file beats it — so the file
would silently supersede `release.yml`'s deliberate MSRV pin. Here: rustup resolves a repo-root
toolchain file for **every** cargo invocation under the root, so it re-aims all **three**
workflows — including `release.yml`, whose only oracle is a `v*` tag never cut, and
`action-selftest.yml`, which reached the first green run of its recorded history one commit
before. Making an unobservable change to two workflows no clone can read the verdict of is the
exact shape [`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md) describes
and this tree exists to remove.

**Reading the pin is strictly narrower and strictly stronger.** It binds the *gate* rather than
the shell — a toml pins which rustc a command uses and never that the command is run — and its
blast radius on the other two workflows is **zero**.

### (b) Three outcomes, and never a silent fallback

`0` every selected step ran and passed · `1` a step **ran and failed**, a real defect in the
tree · `2` the gate **could not run**. The third is the load-bearing one: a reader that could
not find the pin and quietly ran on the developer's default toolchain would reinstate the exact
divergence this removes, **and would print a green while doing it**. So an unresolvable pin, a
missing `rustup`, an uninstalled toolchain and a missing component each refuse by name, with
the `rustup` line that repairs them; none of them is ever folded into pass or into fail.

### (c) The doctrine is REFUSED — and the refusal is the argued half

Registration was available and is declined, on three grounds rather than on cost:

1. **The rule is an ACT.** What this leaf enforces is *the local gate runs at CI's toolchain*,
   and no check inside a clone can observe an author running something — the structural
   disqualification [`0047`](0047-negative-control-carrier-is-the-mutation.md) already applied
   to negative-control practice, and §6.1's *a box is EARNED, not ticked*. A doctrine here
   would assert something strictly weaker — *the pin is resolvable* — while carrying the rule's
   name. Naming a weak assertion after a strong rule is manufacturing the confidence, not
   earning it.
2. **The weaker proposition is already fail-closed at the point of use.** The one failure mode
   a doctrine would catch — `ci.yml` stops declaring the key — cannot produce a false green: it
   produces a *refusal to run*, by name, at exit `2`. A breach that is already loud,
   fail-closed and un-fakeable does not need a second observer; that is one mechanism, never
   two.
3. **What is left is instrument health, and this repository already has one home for it.** A
   tracked control under `sweep_controls.py` (`0047` rung R1) is where an instrument's own
   health lives. Promoting it to a doctrine sets a precedent that scales with the **instrument**
   count, not the doctrine count — 89 catalogued members against 12 registered doctrines.

**The honest limit, stated rather than hidden.** The breach is invisible to a *commit* that
does not run the gate — a workflow-only edit that renames the key would land, and the next
author to run `scripts/hygiene.sh` would be the one to find it. That is the residue this
refusal accepts.

**The named reversal trigger.** If the binding ever breaks and is *not* noticed because no
author ran the gate between the break and a push, register it then — git history will contain
the evidence, and a doctrine argued from a real occurrence is a different proposition from one
argued from a hypothetical.

### (d) The pre-commit hook is not where this goes either

`scripts/hygiene.sh` is **not** added to `.githooks/pre-commit`. The hook runs on every commit
and the standing CI policy is that ordinary commits run a selected set of checks rather than
the full gate; a clippy compile on every commit is exactly the throughput cost that policy
refuses. The gate belongs at `COMMIT.md` step 1, where the author already is.

## Consequences

- `COMMIT.md`'s hygiene checklist goes from four bullets to three: `cargo check --all-targets`,
  `cargo test`, and `scripts/hygiene.sh` — which *is* the lint pair, on CI's toolchain.
- `--with-tests` puts `cargo test` on the pinned toolchain too and is named at step 11, the
  pre-push moment, because it is the expensive one. The mdBook steps stay uncovered: they need
  `mdbook` on `PATH`, which the gate does not require.
- **A toolchain-scoped `CARGO_TARGET_DIR` was drafted and refused, because the problem it
  solved does not exist.** Cargo's unit hash already includes the rustc version, so two
  toolchains' artifacts coexist in one `target/` and neither invalidates the other. Alternating
  them twice measured `0.07 s / 0.11 s / 0.09 s / 0.10 s` with no `Checking` line in any of the
  four runs. A warm full gate is **0.67 s**.
- The number keeps exactly one authority, so `.21`'s bump is a one-line edit that moves E3 and
  E4 together.
