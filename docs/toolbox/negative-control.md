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

**And a check that already fails fires on anything** (`TRUST-HARDENING.42`). `probe` reads a
failing check as a control that fired, and prints the same line whether the mutation did
that or the check was failing anyway. Two real batches were void this way: all 4 controls in
`TRUST-HARDENING.34` fired on a test whose config panicked before generating anything. So
`probe ... fires` runs the check on the unmodified tree first, and refuses with exit `3`,
with the subject untouched, if it fails:

```text
before  PROBE OK: expected fires, observed fires (check exit 101)
now     BASELINE FAILED: the check already exits 101 with no mutation, so it firing would say nothing
```

That adds a run per probe, and since `restore` changes a file's time, a rebuild: three probes
on a cargo test took 105 s. `baseline <cmd...>` lets a batch share one run, 76 s for the same
three. A later probe skips its own run only when the tree git can see is byte-identical to
the stamped one and its check **ends with** the stamped command, so a stamp on one test
vouches for no other. An ignored file is not seen, so do not stamp a check that reads one you
are editing. No committed script calls `probe`, so the cost falls on batches run by hand.

Choose an expectation that describes the failure you want to measure.

| Expectation | Required outcome |
| --- | --- |
| `fires-test:MODULE::TEST` | Cargo exits 101 and prints the exact named failed-test row in its ordinary text output. |
| `fires-compile` | Cargo exits 101 and reports a compilation error. |
| `fires` | The command exits nonzero. The probe also reports the observed kind. |
| `silent` | The command exits zero. |

A compilation error takes precedence when a command reports more than one failure kind.
Use Cargo's ordinary output for `fires-test`, since quiet or terse output can omit the
named row. The probe prints the relative path of its command transcript and saves it
under `.cache/scratch/negative-control-probes/`. [Testing strategy](../../book/src/architecture.md#testing-strategy)

## Backup and recovery

`apply` saves the original bytes and mode under `.cache/negative-control/v2/` before
editing. The slot is keyed by the SHA-256 of the repository-relative file path and keeps
that exact path alongside the saved file. `restore` checks that path before copying.
For example, `a/b%z` and `a%b/z` can each have an outstanding backup. Use the same
relative subject name for recovery after moving the checkout and its cache together.
The runner refuses symlink subjects and a second backup through a hard link or case
alias while the first backup is pending.

A local lock covers the full `probe`, including its check. If another invocation
reports that the lock is held, retry after the first command exits. If the first
command stops before restoring, run `scripts/negative_control.sh restore FILE`.
An alternate `NEGATIVE_CONTROL_BACKUP_DIR` must live under the checkout's `.cache`
on the checkout volume. Give independent fixtures their own cache directories.

The authority, operation, partition and debt declaration controls stop on a
failed `restore`. Their output gives the subject and the log path. Resolve
the reported failure and run `restore` on that subject before rerunning the
control suite.

Older flat `*.orig` files carry no separate subject record. If one is present, the
runner preserves it and reports that it needs manual recovery. Identify the original
subject from its earlier invocation and saved path, copy the backup while preserving
mode, then compare both bytes and mode before moving the legacy copy out of the
backup directory. This also applies if the old checkout location has changed.

## Output

per-probe PASS/FAIL; exit `9` means *the experiment did not run* (distinct from `2`, a
broken expression, from `3`, a check that already fails, and from `1`, which now also covers
a restore that reproduced the bytes but not the mode, and an apply that changed the
subject's permission bits).

**70 `--self-test` rows**, and the carrier is the design decision: on a 0644 file the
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
