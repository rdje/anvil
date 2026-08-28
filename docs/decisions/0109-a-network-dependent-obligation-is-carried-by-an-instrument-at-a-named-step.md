---
id: a-network-dependent-obligation-is-carried-by-an-instrument-at-a-named-step
title: A staleness question needs the network, so a registered doctrine is structurally unavailable — the obligation is carried by an instrument named at the workflow step that already reaches the network, and the pin was already current the day the leaf ran
answers:
  - "how do i know if the ci rust toolchain pin has gone stale"
  - "who bumps ci_rust_toolchain and when"
  - "why is there no doctrine watching that the toolchain pin is current"
  - "can a doctrine check use the network"
  - "does rustup check exit 0 when there is an update"
  - "why does an absent stable line mean could not determine"
  - "what happens if a toolchain bump makes clippy go red"
  - "why is the local stable channel deliberately left un-updated"
  - "how is a network-dependent obligation owned in this repository"
date: 2026-08-28
status: accepted
tags: [ci, gate-quality, toolchain, doctrine-enforcement, honest-limits, workflow, measurement]
evidence: "docs/tasks/CI-GATE-HEALTH.md `.21` (this ruling) and `.19` (the pin, and the cost it named); scripts/pin_freshness.sh; scripts/control_pin_freshness.sh (20 rows, 0 failed); scripts/hygiene.sh `--print-toolchain` (the pin's single authority); .github/workflows/ci.yml `CI_RUST_TOOLCHAIN`; COMMIT.md workflow step 11; DOCTRINE_ENFORCEMENT.md §4(3) (deterministic, network-free); docs/decisions/0057 (the un-bypassable layer is unobserved by construction); docs/decisions/0107 (the pin); docs/decisions/0108 (the local gate reads it)"
reverify: "bash scripts/control_pin_freshness.sh; echo control-exit=$?; scripts/pin_freshness.sh; echo pin-freshness-exit=$?; rustup check; echo rustup-check-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so both instrument legs were unreachable until REVERIFY-EXECUTABILITY.6c5. Expect 20 passed, 0 failed. THEN READ THE TWO EXIT LINES AS A PAIR, because the pair IS the record: pin_freshness.sh answers in THREE outcomes -- 0 the pin is the current stable, 1 a newer stable exists and the act to take is printed, 2 could not determine -- while rustup check's own exit code is measured 100 WITH an update available, which is exactly why it is not used as a verdict and why the instrument exists at all. THESE TWO LEGS REACH THE NETWORK and are therefore the one thing in this field that is not deterministic; that is the whole subject of the record, not a defect in it -- DOCTRINE_ENFORCEMENT.md section 4(3) forbids a doctrine here, so the obligation is carried by an instrument at a named COMMIT.md step. A nonzero pin-freshness-exit is a FINDING to act on, never a red gate. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0109 — `CI-GATE-HEALTH.21`: the pin was already current, and the staleness question gets an instrument rather than a gate

- Date: 2026-08-28
- Status: accepted
- Tree: `CI-GATE-HEALTH.21`

## Context

[`0107`](0107-cis-lint-toolchain-is-pinned-and-it-is-a-second-pin-not-the-msrv.md) pinned
`ci.yml`'s `CI_RUST_TOOLCHAIN` and stated the price in the same breath: *a pin defers new lints
until someone bumps it, so a pin nobody bumps is a lint set silently frozen.* `.21` was
registered as the owner of that price — *"the refresh has to be owned or the trade is not
honest"* — with two halves: **do** the bump, and **rule** on whether anything should observe
that the pin has gone stale.

## Decision

### (a) The bump was performed and is a no-op today — measured, not assumed

`rustup check` on `2026-08-28` reports the current stable as **`1.98.0`** (`2026-08-18`), which
is exactly what `ci.yml` pins. There is nothing to raise. That is the leaf performing its act
and finding an empty result, not skipping it: Rust's six-week cadence puts the next stable
around `2026-09-29`, so the pin being current ten days after `.19` set it is the expected
outcome. The local gate was re-run on the pinned toolchain and is green.

### (b) A registered doctrine is REFUSED, structurally

Asking *"is this pin the current stable?"* requires knowing what the current stable **is**,
which requires the **network**. `DOCTRINE_ENFORCEMENT.md` §4(3) requires every registered check
to be deterministic and network-free — the property that makes every other check trustworthy —
so this is not a cost trade-off, it is unavailability. It is
[`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md)'s limit arriving in a
**third** place: E4's verdict, a CI run's outcome, and now the toolchain's own currency are all
facts that live outside the clone.

### (c) The obligation is carried by an INSTRUMENT at a NAMED workflow step

Refusing a gate is legitimate; refusing it silently is not, and *"someone will remember"* is
the shape this whole tree exists to remove. So `scripts/pin_freshness.sh` answers the question
and `COMMIT.md` **step 11** — the push — is where it is named, beside `scripts/ci_verdict.sh`,
which exists for precisely the same reason and at precisely the same moment. **This is the
general treatment**: when §4(3) makes a doctrine unavailable, the obligation goes to an
instrument invoked at the workflow step that already pays that cost, rather than to a rule
nobody re-runs.

Three outcomes, never two: `0` current (or ahead), `1` a newer stable exists — printed with the
exact three-step act and the rule that a bump going red is a **finding** rather than a
regression, `2` could not determine. The pin itself is not re-read here: it comes from
`scripts/hygiene.sh --print-toolchain`, so `ci.yml` keeps one authority
([`0108`](0108-a-gate-that-fails-closed-at-the-point-of-use-does-not-need-a-doctrine.md)) and
the network stays out of the offline gate.

### (d) Two traps closed by measurement, both of which would have produced a confident wrong answer

- **`rustup check`'s exit code is not a verdict.** Measured: it exits **`100`** while reporting
  an available update. A caller folding that into failure would report *could not determine*
  for the one answer it actually has. Only the output decides.
- **`rustup check` reports a channel only when that channel is installed.** On a machine with
  no `stable` toolchain it prints nothing about stable at all — which is `2`, never `0`.
  Learning nothing is not *the pin is fresh*.

### (e) The local `stable` channel is deliberately left un-updated

`rustup update stable` would move this workstation's default from `1.95.0` to `1.98.0` and make
a bare `cargo clippy` coincide with CI's pin **by accident**. That would mask the exact
divergence class `0107` and `0108` exist to remove, and it would do so silently and only until
the next release. The default toolchain stays at the MSRV; the gate selects CI's toolchain
explicitly.

## Consequences

- `.21` closes. Future bumps are ordinary work with a **detector** and a named act, not an open
  leaf that never closes; a bump that goes red takes a task-tree leaf like any other defect
  ([`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) §(a)).
- A control ships with the instrument (20 rows), because nothing re-runs a network-dependent
  reader on a schedule — the control is the only thing between it and quiet wrongness. Its
  `1.100.0` vs `1.98.0` row exists because a string comparison gets that backwards and the bug
  is latent until Rust ships a three-digit minor.
- **A negative-control rule generalised out of this leaf:** a mutated copy must still *parse*
  before its verdict is believed. `0047` leg 3 asks whether the mutation **landed**; a `sed`
  into the middle of a multi-line pipeline landed and produced a file `bash` could not run,
  whose exit code meant nothing — and a loose assertion accepted it. The repair was both a
  `bash -n` floor on every mutated copy and turning the predicate into a **swept parameter**
  ([`0094`](0094-a-resume-pointer-holds-the-pointer-and-a-ratchet-is-what-makes-that-mechanical.md)),
  swept in **both** directions.
