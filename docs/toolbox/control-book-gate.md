# `scripts/control_book_gate.sh`

Catalogued under **7. Book readability** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether [`book_gate.sh`](book-gate.md) **refuses every mdBook that is not CI's** — and whether
it stays silent on the real file. The owning leaf ruled one outcome in advance: a gate that
cannot find CI's mdBook and quietly reports success would print a **green for two CI steps that
never ran**, which is
[`0108`](../decisions/0108-a-gate-that-fails-closed-at-the-point-of-use-does-not-need-a-doctrine.md)
§(b)'s silent fallback in different clothes. So most of the 39 rows are about the *refusal*.

**39 rows, 0 failed.** The rows that carry it:

- **`H6` is the ruled question made a row.** With no cache for the fixture's version and a
  scrubbed `PATH` carrying no `mdbook` at all, the subject must exit `2` **and print the
  repair line** — not skip, not go green. The scrubbed `PATH` is first checked to still
  carry a usable `ruby`, because a row that refused for a missing *parser* would look
  identical and prove nothing.
- **`H2` / `H8`** — a wrong-version mdBook, through the seam and through `PATH`, is refused
  with **both versions named**. **`H3`** — a binary whose `--version` yields no version token
  is `exit 2`, *could not determine*, never *assume it matches*.
- **`H7`/`H7b`** and **`H9`/`H9b`** — a matching `PATH` mdBook is used when the cache has
  nothing, and the on-volume cache is searched **before** `PATH`, so a stale global install
  cannot shadow the version an author deliberately placed. Each pair asserts the exit code and
  then *which binary was chosen*, because the first alone would pass on either.
- **`B4`** — `CI_RUST_TOOLCHAIN` present while `CI_MDBOOK_VERSION` is absent must **not** be
  fallen back to; the sibling of `control_hygiene.sh`'s sharpest row, and here the fallback
  would try to run mdBook at a Rust version number.
- **`B2`/`B3`/`D2`** — a renamed key is not fuzzy-matched, a commented-out version is not a
  declaration, and a version living only in a *job*'s `env:` is a missing version here,
  loudly. **`C1`–`C3`** — empty, a `${{ … }}` expression, an embedded space.
- **`E1`** replays the **real** `2026-06-21` line that kept a workflow from being scheduled for
  nine weeks (`CI-GATE-HEALTH.2`), and must be reported as *unparseable*, not as a missing key.
- **`G1`–`G3`** are the cry-wolf half — unquoted, double-quoted and a trailing comment must all
  **resolve**.
- **`J2`/`J3`** are about the *second* dependency: both fixtures resolve the mdBook fine and
  fail on the **Rust pin**, and `J3` requires the pin reader's **own** diagnosis to reach
  stderr, because a reason swallowed one layer down is a reason nobody acts on (`.21`'s `C4`).

**The floors run first, and `F2` earned its keep immediately.** `F0` extracts the version from
the real `ci.yml` with an *independent* `sed` reader; with that empty every comparison below is
vacuous, which is what [`sweep_controls.py`](sweep-controls.md) exists to catch. `F1` asserts
the literal appears **exactly once** in `ci.yml` — the declaration and nothing else — which is
the property `.23` created by lifting it out of the download URL. `F2` asserts the subject
holds **no** copy of it, and on this control's very first run **it found three**: two
illustrative examples and one dated measurement, all in prose. That is `CI-GATE-HEALTH.22`'s
lesson recurring in the next file, so `F3` now asserts the same for the **Rust** pin the
subject also reads — two numbers read, neither held.

**Every needle is matched against `stderr`, never against the whole output** —
[`0112`](../decisions/0112-a-needle-is-matched-against-the-breach-corpus-not-the-whole-output.md).
The subject writes progress with `note()` to stdout and every refusal with `warn()` to stderr,
so a needle matched against stderr is satisfiable **only by a breach**. **`P0`** asserts that
precondition directly, on a compliant run: `0` bytes to stderr. It is the row to watch, because
the narrowing silently stops protecting anything the moment that stops being true — which it
would, for instance, if a future mode let mdBook's own logging through this path.

**RUNG R1 throughout** ([`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)):
every resolution row is a constructed workflow fixture through `ANVIL_HYGIENE_CI_YML`, and every
binary row is a constructed fake `mdbook` through `ANVIL_BOOK_GATE_MDBOOK` or a prepended
`PATH`. There is no substitution to mis-type and `exit 9` cannot occur. No tracked file is
mutated.

**`Z1` and `Z2` are `DOCTRINE_ENFORCEMENT.md` §9's delete-the-subject probe**, applied to a
copy. **`Z1` installs the skip the acceptance forbids** — with the refusal replaced by a
success, the nothing-found fixture reports green instead of refusing, so the refusal is what
decides and `H2`/`H3`/`H6`/`H8` are not passing for some other reason. **`Z2` removes the
version comparison** and a `0.0.1` mdBook is then accepted as CI's, which is the divergence
class itself: a gate that ran whatever it found would report *"ran the gate CI runs"* while
running something else.

Both copies are **re-rooted** as part of being made (`.22`'s lesson — a copy elsewhere resolves
every repo-relative path against the wrong root and fails for a reason unrelated to the
mutation) and must still **parse under `bash -n`** before their verdict is believed (`.21`'s
lesson — a substitution can land and still produce a file bash cannot run, whose exit code
means nothing).

**What the seams do not cover, and the three rows that narrow it.** The seams replace the
*file* and the *binary*, not the book steps, so the fixture rows exercise resolution and
exit-code discrimination. `A1` runs the real, unseamed path and additionally requires stderr to
be **empty**; `A2` proves a byte-copy of the real file resolves identically, so the seam is
faithful; `J4` runs the live gate end to end — a real `mdbook build` and a real `mdbook test`
on the versions CI runs.

## Output

39 rows PASS/FAIL + exit status; fixtures, fake binaries, mutated subject copies and per-row
stdout/stderr transcripts under `.cache/scratch/control-book-gate/`. A row that fails prints
the subject's own stderr indented beneath it, so a failure is diagnosable without re-running by
hand.
