# `scripts/control_pin_freshness.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether [`pin_freshness.sh`](pin-freshness.md) can tell a **stale** pin from a fresh one, and
whether *could not determine* stays out of both. It matters more here than for most subjects:
the instrument cannot be a doctrine (it needs the network, `DOCTRINE_ENFORCEMENT.md` §4(3)),
so **nothing re-runs it on a schedule** and this control is the only thing standing between it
and quiet wrongness.

**20 rows.** Two carry most of the value:

- **`B10`** compares `1.98.0` against `1.100.0`. A **string** comparison calls that fresh and a
  **numeric** one calls it stale — the classic sort bug, latent until Rust ships a three-digit
  minor, at which point the instrument would report *nothing to bump* forever.
- **`B4`** is the absent-`stable`-line case. `rustup check` reports a channel only when that
  channel is **installed**, so a machine without one learns nothing — and learning nothing must
  not read as a clean bill of health.

Around them: an up-to-date line equal to the pin (`0`), a newer stable whose report must name
the exact `ci.yml` edit (`1`), a released stable *older* than the pin as ahead-ness rather than
staleness (`0`), a patch-level move as real staleness (`1`), an empty reply, a `stable` line
with no version, a missing fixture file, and a **near-miss line that merely contains the word
`stable`** (`2`). The pin side is driven through `ANVIL_HYGIENE_CI_YML`: a dated nightly, a
channel name, and an unresolvable key are each `2` — and `C4` additionally requires the
unresolvable case to surface the **pin reader's own named diagnosis** rather than a generic
failure, because a reason that is swallowed one layer down is a reason nobody acts on.

**`A1` runs the live, unseamed path** and holds its reported current stable against an
independent read of `rustup check`, so the fixture rows cannot all agree with a subject that
has stopped talking to `rustup` at all.

**`Z1`/`Z2`/`Z3` are `DOCTRINE_ENFORCEMENT.md` §9's delete-the-subject probe, and two of them
are SWEEPS rather than mutations** ([`0094`](../decisions/0094-a-resume-pointer-holds-the-pointer-and-a-ratchet-is-what-makes-that-mechanical.md)):
the `stable`-line anchor is a declared parameter, so `Z2` widens it — and the beta line's
`1.99.0` is then read as the stable release, `1` where the anchored subject says `2` — while
`Z3` sweeps it to a pattern nothing matches and requires `2`. Both directions, because a sweep
only to something that must *not* fire agrees with a predicate that has been silently
disabled. `Z1` is the one real mutation: `cmp_ver` forced to *equal* makes the newer-stable
fixture report fresh, so the comparison is what decides.

**Why the anchor is a parameter at all is a correction this control earned.** `Z2` was first
written as a `sed` into the middle of a multi-line pipeline. The substitution *landed* — leg 3
of [`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md) was satisfied — and
produced a copy `bash` could not run, whose exit code meant nothing; the row passed anyway on a
loose *exit ≠ 2*. Two things came out of it: the predicate became a swept parameter, and
`mutate_copy` now requires every mutated copy to still **parse** (`bash -n`) before its verdict
is believed. A mutation that lands and breaks the file is not a weakened subject.

## Output

20 rows PASS/FAIL + exit status; fixtures, workflow fixtures, the mutated copy and per-row
transcripts under `.cache/scratch/control-pin-freshness/`. A row that fails prints the
subject's own output indented beneath it.
