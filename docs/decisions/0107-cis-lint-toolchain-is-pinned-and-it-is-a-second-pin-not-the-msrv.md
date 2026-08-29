---
id: cis-lint-toolchain-is-pinned-and-it-is-a-second-pin-not-the-msrv
title: CI's lint toolchain is PINNED, and it is a SECOND pin rather than the MSRV — the `rust-toolchain.toml` form is refused on a measured rustup precedence, not on a preference, because it would silently supersede `release.yml`'s MSRV in the one workflow no clone can observe
answers:
  - "why is ci.yml pinned to an exact Rust version instead of floating stable"
  - "why are there two Rust toolchain pins in this repository"
  - "may I add a rust-toolchain.toml to the repo root"
  - "does a rust-toolchain.toml override dtolnay/rust-toolchain"
  - "why did CI go red on clippy with no change to the code"
  - "why is -D warnings kept as a hard failure in CI"
  - "why is action-selftest.yml still on floating stable"
  - "who bumps the CI toolchain pin"
date: 2026-08-28
status: accepted
tags: [ci, gate-quality, toolchain, doctrine-enforcement, measurement, rejected-alternatives, honest-limits]
evidence: "docs/tasks/CI-GATE-HEALTH.md `.18` (the run that surfaced it: CI run 33126000393, step 7, 9 errors) and `.19` (this ruling); .github/workflows/ci.yml `CI_RUST_TOOLCHAIN`; .github/workflows/release.yml `RUST_TOOLCHAIN` (the MSRV pin, unchanged); Cargo.toml `rust-version = \"1.95\"`; dtolnay/rust-toolchain action.yml step `rustup default ${toolchain}`"
reverify: "python3 -c 'import re,pathlib; ci=pathlib.Path(".github/workflows/ci.yml").read_text(); rel=pathlib.Path(".github/workflows/release.yml").read_text(); src=[p.read_text() for p in pathlib.Path("src").rglob("*.rs")]; print("ci_pin", re.search(r"CI_RUST_TOOLCHAIN: .([0-9.]+).", ci).group(1), "release_pin", re.search(r"RUST_TOOLCHAIN: .([0-9.]+).", rel).group(1), "chunks_exact", sum(s.count("chunks_exact") for s in src), "as_chunks3", sum(s.count("as_chunks::<3>()") for s in src))'; echo pins-exit=$?   # AMENDED 2026-08-29 by REVERIFY-EXECUTABILITY.4b, replacing this field outright on the 0030 precedent and non-silently per 0056. WHAT WAS BROKEN: the published text opened the program with a BACKSLASH-ESCAPED QUOTE after -c, which is only a delimiter if something applies YAML double-quoted-scalar unescaping first — and NOTHING in this repository does, so a reader pasting it got a bash syntax error at the first parenthesis and the command never ran. The program is unchanged; only its quoting is, single quotes outside and double quotes inside, which is the shape .9 landed. THE CLAIM IS UNCHANGED AND WAS NOT REWRITTEN TO FIT THE COMMAND: the repaired text prints exactly what the published annotation predicted, so this record's figures were CURRENT and the repair is pasteability alone. EVERY LEG IS BEFORE THIS COMMENT, because a reverify: is ONE LINE and a shell comment runs to end of line. THE STABLE CLAIMS, which are what an annotation is for (0114): chunks_exact is 0, because the nine sites (a) repaired are gone and a reappearance is a regression; and ci_pin and release_pin are DIFFERENT values read from DIFFERENT files, which is this record's whole thesis — the lint pin is a SECOND pin and not the MSRV. DATED OBSERVATION, never an expectation: on 2026-08-29 this reads ci_pin 1.98.0, release_pin 1.95, chunks_exact 0, as_chunks3 9, identical to the day the record landed. Do NOT pin as_chunks3: it counts occurrences in src/ and moves with ordinary code changes. Do NOT read a changed ci_pin as staleness either — scripts/pin_freshness.sh exists to raise it, and COMMIT.md step 11 says a bump needs no authority."
---

# 0107 — `CI-GATE-HEALTH.19`: the lint toolchain is pinned, and it is a second pin

## Context

`.18` pushed under the grant recorded at [`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) §(d.3)
and read CI run `33126000393` — the first run in nine weeks to get past step 3. It reached **step 7**,
`cargo clippy --all-targets -- -D warnings`, and failed with **9** instances of
`clippy::chunks_exact_to_as_chunks`, a lint that ships in **Rust 1.98.0 (2026-08-18)**.

Nothing in this repository had changed. `ci.yml` installed `dtolnay/rust-toolchain@stable` — a
**floating** selector that names no version anywhere in the tree — while the workstation ran the
MSRV toolchain, `1.95.0` of `2026-04-14`. So the gate had two properties that are the same property
seen from two sides:

1. **E4's verdict was a function of the calendar, not of the repository.** A build that goes red
   while the tree stands still is [`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md)'s
   class arriving through the toolchain, and a red nobody caused is a red **nobody owns** —
   [`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) §(f)'s unowned obligation.
   Because `-D warnings` is a hard failure it did not fail alone: it took `cargo test` and **both**
   mdBook steps down with it, which is the exact mechanism by which E4 stayed dark from
   `2026-06-24` to `2026-08-28`.
2. **There was no number a session could read to reproduce it.** Reproducing meant querying the
   network and hoping to draw the same `stable` CI drew — a moving target that changes mid-week.

## Decision

**Both (a) and (b): repair the nine sites *and* pin the toolchain — with (b) taken in `ci.yml`, and
NOT as a repo-root `rust-toolchain.toml`. (c) is refused.**

### (a) alone is insufficient, and (b) alone would launder a finding

Fixing nine sites and leaving `stable` floating buys one release cycle: the next lint upstream adds
does this again, with the same total blackout behind it. But pinning *without* fixing would make the
gate green by silencing the messenger, and the nine sites are a real, measured defect — that is
*"a green obtained by deleting an assertion"*, which `CI-GATE-HEALTH`'s own Non-Goals forbid and
`DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies. So both, in one slice.

### (c) — keep floating stable but stop it failing the build — is refused on structure

Demoting `-D warnings` to a non-failing warning **inverts E3 and E4**: `.githooks/pre-commit` and
`COMMIT.md`'s checklist would both be strictly *stricter* than the layer `DOCTRINE_ENFORCEMENT.md` §7
calls **un-bypassable**, so the backstop stops being a backstop. And a warning in a log nobody is
obliged to read is §11's last anti-pattern — *a rule nothing checks is a rule nothing follows*. The
nine-week dark period is this repository's own evidence that unread CI output is not a signal.

### The `rust-toolchain.toml` form is refused ON A MEASUREMENT

It is the **stronger** fix in principle, and it was the expected choice: a toolchain file makes local
and CI agree *by construction*, which is precisely the divergence that cost this leaf a toolchain
install. It is refused because it reaches **further than `ci.yml`**:

- `dtolnay/rust-toolchain` selects its toolchain with **`rustup default ${toolchain}`** — read from
  the action's own `action.yml`, not inferred — and `rustup default` is rustup's **lowest-precedence**
  selector.
- A repo-root toolchain file **beats** it. Measured rather than assumed: a directory holding
  `channel = "1.98.0"` resolves to `rustc 1.98.0` against a `rustup default` of `stable` / `1.95.0`.

So a `rust-toolchain.toml` would **silently supersede `release.yml`'s deliberate `RUST_TOOLCHAIN: '1.95'`
MSRV pin** — in the one workflow whose only oracle is a `v*` tag **that has never been cut**. A
regression there is invisible until a release, which is the shape this whole tree exists to remove.

**The escape is recorded with the refusal, so a future leaf does not have to re-measure it:**
`rustup override set` and `RUSTUP_TOOLCHAIN` both **beat** the toolchain file (measured the same
way). A leaf that wants the toml can make `release.yml` immune with either. This leaf does not edit
a workflow it cannot observe.

### Two pins, two purposes, deliberately not unified

| Pin | What it is | Floats? |
| --- | --- | --- |
| `release.yml` · `RUST_TOOLCHAIN: '1.95'` | the **MSRV** — the floor a *user* must have, tracking `Cargo.toml`'s `rust-version` | patch level floats: it *wants* the latest `1.95.x` build fixes |
| `ci.yml` · `CI_RUST_TOOLCHAIN: '1.98.0'` | the **development lint level** | exact: this gate wants byte-stable lint behaviour |

`.18` recorded that *"the repository is inconsistent with itself today"* because one workflow pins and
another floats. That observation is **half right**: floating-versus-pinned was a real inconsistency,
and it is repaired here — but collapsing the two onto **one** number would be a different defect.
Tying them means the project cannot adopt a new lint without raising the floor for its users, and
cannot raise its floor without adopting every lint since. They are separate questions and stay
separate knobs.

## Consequences

- **The pin's cost is real and is owned, not waved through.** A pin defers new lints until someone
  bumps it, so *a pin nobody bumps is a lint set silently frozen*. Bumping is `CI-GATE-HEALTH.21`,
  and it needs no authority: raising this number is expected, and a bump that goes red is a
  **finding**, not a regression.
- **`action-selftest.yml` is left on floating `stable`, deliberately.** It carries no `-D warnings` —
  it only builds — so it has no lint-driven failure mode, and it reached the **first green run of its
  entire recorded history** one commit ago (`.18`). Changing it in the same commit would confound the
  next run's verdict on [`0022`](0022-ci-packaging-prebuilt-binaries-and-github-action.md)'s
  workflow. Named here so the remaining inconsistency is a recorded choice rather than an oversight.
- **Steps 8–11 are still unconfirmed and this record does not change that.** `cargo test` and both
  mdBook steps have never concluded in CI, and `.3`'s repair is unconfirmed for a fourth time. `0057`
  establishes that a clone structurally cannot read CI's verdict, and the unpushed count is far below
  the cadence `0041` §(d.2) sets, under which an agent **neither pushes nor re-raises it** — §(d.3)'s
  grant was one date, one set of leaves, and does not extend here. Reading the next run is registered
  as `CI-GATE-HEALTH.20` rather than left to whoever notices, which is the omission §(f) refuses.

## Honest limits

- **The pin makes CI reproducible; it does not make the workstation agree.** A developer on a
  different toolchain still gets a different verdict — the pin only guarantees there is a **written
  number** to install (`cargo +1.98.0 …`) instead of a network query with a moving answer. The
  by-construction agreement is exactly what the refused `rust-toolchain.toml` would have bought, and
  that trade is the substance of this record rather than a footnote.
- **One leg of the refusal is a network fact and can go stale.** `dtolnay/rust-toolchain` uses
  `rustup default` *today*; if that action ever switches to `rustup override set` or
  `RUSTUP_TOOLCHAIN`, the refusal's ground disappears and the toml becomes available. The `reverify`
  above is deterministic and network-free by design, so it checks the *state this record established*
  and **not** that leg — re-read the action before reversing the refusal.
- **`fmt` was checked for the same divergence and had none.** `cargo fmt --all --check` exits `0` at
  both `1.95.0` and `1.98.0` on this tree, so step 6 was not a second instance today. It is the same
  class and the pin covers it going forward.
