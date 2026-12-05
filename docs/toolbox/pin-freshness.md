# `scripts/pin_freshness.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**A pinned lint toolchain that has silently gone stale** — the cost `CI-GATE-HEALTH.19`
accepted when it pinned `ci.yml`'s `CI_RUST_TOOLCHAIN`. Pinning buys a CI verdict that is a
function of the *repository* rather than of the *calendar*
([`0107`](../decisions/0107-cis-lint-toolchain-is-pinned-and-it-is-a-second-pin-not-the-msrv.md));
it costs a lint set nobody refreshes. A pin nobody bumps is a lint set silently frozen, and
`.19` took that trade explicitly — so the refresh has to be owned, or the trade is not honest.

**It is an instrument and not a doctrine, and that is structural.** Answering *"is this pin
the current stable?"* requires knowing what the current stable **is**, which requires the
network — and `DOCTRINE_ENFORCEMENT.md` §4(3) requires every registered check to be
deterministic and network-free. So the doctrine is refused on the same ground
[`0057`](../decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) records
for CI's own verdict, and the obligation is discharged the same way: by someone running
something, at the workflow moment that already reaches the network
([`0109`](../decisions/0109-a-network-dependent-obligation-is-carried-by-an-instrument-at-a-named-step.md)).
`COMMIT.md` step 11 — the push — is where it is named, beside
[`ci_verdict.sh`](ci-verdict.md), which exists for exactly the same reason.

**One authority for the pin, reused through a published seam.** The pin comes from
[`hygiene.sh --print-toolchain`](hygiene.md), which is what that mode is for. Re-reading the
YAML here would be a second mechanism for one job and a
[`0033`](../decisions/0033-shadow-enumeration-classification.md) shadow of `ci.yml` — and it
would drag the network into a script whose freedom from it is worth keeping. The network lives
here and only here.

**Three outcomes, never two.** `0` the pin **is** the current stable, or is ahead of it · `1`
a newer stable exists — a finding, printed with the exact three-step act (install, edit
`ci.yml`, re-run the local gate) and the reminder that a bump which goes red is a *finding*
rather than a regression · `2` **could not determine**: no `rustup`, no network, an unreadable
reply, no `stable` line, or a pin that is not a numbered release.

**`rustup check`'s own exit code is not a verdict, and is not used as one.** Measured
`2026-08-28`: it exits **`100`** while cheerfully reporting an available update. A caller
folding that into failure would report *could not determine* for the one answer it actually
has. Only the output decides.

**The absent-`stable`-line trap is closed rather than left to be discovered.** `rustup check`
reports a channel **only when that channel is installed**, so on a machine with no `stable`
toolchain it prints nothing about stable at all. That is `2`, never `0`: learning nothing is
not *the pin is fresh*.

**A channel or dated pin is `2`, deliberately.** Staleness is only defined against a numbered
release, and a `stable`/`nightly-…` pin has a different problem anyway — it is the floating
channel `.19` pinned to get away from.

## Output

The pin and its source, the current stable, then the verdict. The last line is always
`pin_freshness: EXIT <n>` as **content**, so it survives a pipe.
The pin reader's diagnostic capture uses `.cache/scratch/` in the checkout
and is removed after the lookup.
`ANVIL_PIN_FRESHNESS_FIXTURE=<file>` replaces the `rustup check` call with a recorded reply
and `ANVIL_PIN_STABLE_LINE_RE=<regex>` overrides the `stable`-line anchor; both are the seams
[`control_pin_freshness.sh`](control-pin-freshness.md) drives, and what they do not cover is
stated there. `ANVIL_HYGIENE_CI_YML` is honoured too, inherited straight through to the pin
reader.
