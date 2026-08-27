# `scripts/negative_control.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

a negative control whose **mutation never landed** — `sed -i` / `perl -pi -e` exit `0`
whether or not the pattern matched, so a mistyped substitution leaves the tree unchanged,
the check passes, and that reads exactly like a control that correctly did not fire. `apply`
refuses a zero-count substitution *before* any verdict can be read; `restore` is verified
with `cmp`; `probe` runs the whole cycle against a **declared** expectation

**And a mutation that lands can still change something it was not asked to**
(`NEGATIVE-CONTROL-MODE-FIDELITY.1`). `> "$tmp"` creates a fresh file at the umask default
and `mv` is a rename, so the temp inode's mode became the subject's: an executable carrier
went **755 → 644 at apply**, and `restore` then printed *"verified byte-identical"* — true,
and mode-blind. `apply` now writes its result **into** the subject (a redirect onto the existing path
truncates that inode instead of replacing it, so mode, hard links and open handles survive)
and **asserts the mode afterwards**, repairing the subject and failing if it moved; `restore` sets the mode from the
backup, asserts it, and names the mode it checked. So the tree a control reads its verdict
from differs from the baseline **in the mutation and in nothing else**.

## Output

per-probe PASS/FAIL; exit `9` means *the experiment did not run* (distinct from `2`, a
broken expression, and from `1`, which now also covers a restore that reproduced the bytes
but not the mode, and an apply that changed the subject's permission bits).

**19 `--self-test` rows**, and the carrier is the design decision: on a 0644 file the
executable bit cannot be lost, so every mode row would pass whatever the tool did — the
saturated-instrument trap [`TOOLBOX.md`](../../TOOLBOX.md) §7 records. A seam
(`NEGATIVE_CONTROL_SKIP_MODE_PRESERVE`) selects the **pre-repair `mv`** and requires `apply`
to **fail on its own assertion**, so the write path is proved load-bearing and the assertion
is proved able to fire on the real defect rather than on a synthetic one; the silent half
is a 0644 carrier round-tripping at 0644, because the assertion is about identity and not
about executability. **One trap generalizes past this tool:** `mode_of` validates its
**output** rather than `stat`'s exit code — GNU `stat -f` does not fail on the BSD flag, it
means *filesystem status*, succeeds, and prints block counts, which a status-trusting first
draft returned as a permission mode. A shimmed `stat` printing exactly that is a row.
