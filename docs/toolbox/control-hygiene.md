# `scripts/control_hygiene.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether [`hygiene.sh`](hygiene.md) **refuses every way of not having a pin** — and whether it
stays silent on the real file. The owning leaf named one failure mode in advance: a **silent
fallback** to the developer's default toolchain would reinstate the E3/E4 divergence the
subject exists to remove and would do it while printing a green. So most of the 27 rows below
are about the *refusal* rather than about the happy path.

**27 rows, 0 failed.** The near-misses are the point:

- **`B4`** — `release.yml`'s `RUST_TOOLCHAIN` present while `CI_RUST_TOOLCHAIN` is absent. A
  reader that fell back to it would silently run the local gate at the **MSRV**, which is a
  *different* pin answering a *different* question ([`0107`](../decisions/0107-cis-lint-toolchain-is-pinned-and-it-is-a-second-pin-not-the-msrv.md)).
- **`B3`** — a commented-out pin is not a declaration; **`B2`** — a renamed key is not
  fuzzy-matched; **`D3`** — a pin that lives only in a *job*'s `env:` is a missing pin here,
  loudly, rather than a silently different one.
- **`C1`–`C4`** — the key is present and the value is not a toolchain: empty, `''`, a
  `${{ … }}` expression that cannot be resolved outside a runner, and an embedded space.
- **`E1`** replays the **real** `2026-06-21` line that kept this very workflow from being
  scheduled for nine weeks (`CI-GATE-HEALTH.2`): a plain YAML scalar may not contain `": "`.
  It must be reported as *unparseable*, not as a missing key.
- **`F1`–`F5`** are the cry-wolf half — unquoted, double-quoted, a channel name, a dated
  nightly, and a trailing comment must all **resolve**, not be refused.

**RUNG R1 for every resolution row** ([`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)):
each is a constructed workflow fixture fed through `ANVIL_HYGIENE_CI_YML`, so there is no
substitution to mis-type and `exit 9` cannot occur. No tracked file is mutated.

**The floor runs first.** `F0` extracts the pin from the real `ci.yml` with an *independent*
`sed` reader; every value comparison below is against that. With the extraction empty the rows
would be vacuous, which is the failure [`sweep_controls.py`](sweep-controls.md) exists to
catch, so it is checked before anything runs rather than assumed.

**What the seam does not cover, and the three rows that narrow it.** `ANVIL_HYGIENE_CI_YML`
replaces the **file**, not the cargo invocations, so the fixture rows exercise the resolution
and the exit-code discrimination and not the gate itself. `A1` runs the real, unseamed path
and additionally requires stderr to be **empty**; `A2` proves a byte-copy of the real file
through the seam resolves identically, so the seam is faithful; `G3` runs the live gate end to
end on the real pin.

**`Z1` and `Z2` are `DOCTRINE_ENFORCEMENT.md` §9's delete-the-subject probe**, applied to a
copy rather than to the tracked file. `Z1` **installs the silent fallback the acceptance
forbids** — with the refusal replaced by a default, the absent-key fixture reports `stable`
instead of refusing, so the refusal is what decides. `Z2` removes the toolchain guards and the
same uninstalled pin then reaches cargo and comes back **`1`**, a hygiene *defect*, rather than
`2` — which is the three-outcome design doing work, and proves the named install message is the
subject's own and not rustup's.

**Two things `Z2` measured rather than assumed.** The refusal is **layered**: deleting only the
*"is the toolchain installed"* test left the *"are clippy and rustfmt installed"* test refusing
the same fixture for a different and equally correct reason, so a one-guard mutation reported
`exit 2` and looked like a failed probe. Both mutations are applied and the count is asserted.
And the copy is **re-rooted** as part of being made — the subject derives its repo root from
its own location, so a copy three directories down resolves the fixture *and* `Cargo.toml`
against the wrong root and returns `exit 2` for a reason unrelated to the mutation. It did
exactly that on this control's first run. Every edit is asserted to have landed before the row
is believed (`0047`, leg 3).

## Output

27 rows PASS/FAIL + exit status; fixtures, mutated subject copies and per-row transcripts
under `.cache/scratch/control-hygiene/`. A row that fails prints the subject's own stderr
indented beneath it, so a failure is diagnosable without re-running by hand.
