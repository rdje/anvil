# `scripts/seed_window_partition.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries
this instrument's one-line summary and its invocation.

## What it pinpoints

**which fixed seed windows have a margin that can be SPENT, and which have none.** A sweep
written `for seed in 0..N` is two different things wearing one syntax:

| shape | the assertion runs | what `N` is | margin |
| --- | --- | --- | --- |
| **existence** | **after** the loop, over accumulated state | a **budget** | yes — shrink `N` and the test can fail with the generator unchanged |
| **invariant** | **inside** the loop, per seed | a **sample size** | none — any `N ≥ 1` is sound |

`POOL-INDEX-STALENESS.3` spent one of the first kind — **five seeds on a window of 32** — with
a change that touched none of the code the test is about, and it surfaced as `red_and` missing
from a category, which is **indistinguishable in the assertion's own output** from the
generator having lost the op. `COVERAGE-WINDOW-MARGIN` owns the class; this mode says which
windows can do that at all, so `.1b` measures the ones where the question is defined.

## The criterion, and why it is in the docstring

**It was written before any count was taken**, and it lives in the module's own docstring so a
reader cannot get the partition without it — a criterion fitted after the numbers are known is
fitted to them ([`0036`](../decisions/0036-readme-growth-cap-derivation.md) §(c),
[`0040`](../decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) §(c)).
One refinement is fixed in advance so it cannot be tuned later: **a sweep that asserts both
inside and after the loop is classified by its POST-LOOP assertion**, because that is the one a
small `N` can starve.

The third bucket covers a post-loop rate, paired comparison or
full-sample count. The mixed bucket reports tests with an independent
existence condition and a full-window condition. For example, two
static-fold comparisons require a positive control before comparing the
treated and control counts.

## The universe is declared, and it is wider than the tree that opened it

`COVERAGE-WINDOW-MARGIN.0` counted `for seed in 0..<literal>u64` in `tests/pipeline.rs` — and
said so — while its own Open Questions recorded that `src/` unit tests were unswept and the
count was a **lower bound**. This mode sweeps every tracked `*.rs`. The
historical run on August 31, 2026 counted **56** sweeps over **4** files,
of which **52** were in `tests/pipeline.rs` and **4** in `src/`.
A **named** window is resolved from its own `const`, never guessed, and an unresolvable one is
**reported**.

On December 7, 2026, the repaired probe finds 61 sweeps over seven files.
It reports 22 existence, 25 invariant, eight mixed and six third-bucket
sweeps. It resolves every window and preserves each sweep's source
location, function and bound from the earlier probe on the same revision.

## Three defects it found in itself, each fixable only because it was provable without the counts

1. **Attribution.** The criterion says *enclosing `#[test] fn`* and the first implementation
   took the **innermost** `fn`. Two inner helpers that *return* their accumulated counts to the
   asserting test therefore read as *"asserts nothing at all"* — a finding that was an
   artefact.
2. **A word-boundary bug.** The existential pattern was `\b(…|>\s*0\b|…)`, and a `\b` before an
   alternative beginning with `>` can never hold: the character before `>` is a space and `>`
   itself is non-word. It could not match `total_fires > 0` for a purely structural reason,
   demonstrable on the literal string with no count in sight — and fixing it moved **9** sweeps
   out of the residue.
3. **Scope.** Four `#[test] fn`s hold **two** sweeps each, so an after-region running to the end
   of the test swallowed the second loop and read *its* in-loop assertions as the first loop's
   post-loop ones. The region now ends at the next sweep, and **the cost is stated**: a test
   that accumulates in both loops and asserts once at the very end has its first sweep truncated
   away from that assertion and lands in the residue, to be ruled by reading.

**All three are the same lesson in three places: a classifier's verdict is only as good as the
region it reads, and the region is the part nobody checks.**

The packed-aggregate test later exposed another scope error. Closing
braces in a format string brought the raw brace count to zero before
the loop ended. The probe now masks Rust literals and comments while
preserving offsets, then reads each `assert!` condition and the
recognized expected-set equality form. This keeps messages outside the
classification and records positive controls separately from paired
comparisons.

## What it does not do

The original probe had four sweeps that its criterion could not reach.
Three had full-sample counts such as `total_mem >= strategies.len() * 6`.
The fourth asserted a fraction. The current probe recognizes these
forms and the fixed integer floors in the proof and integration tests.

**It measures no margin.** The worst first-hit seed of an existence window is `.1b`'s, and it
costs a release build and a per-seed sweep per property.

## Floors

`--self-test` runs 20 controls. They cover literal and named windows,
nested blocks, masking Rust strings and comments, independent positive
controls, scaled counts, rates and expected-set equality. Live checks
require a nonempty population, resolved bounds and correct classification
of the packed-aggregate loops and the paired fold comparisons.

## Output

the sweep count per file, the literal/named split with every named window's resolution, the
buckets with percentages, and then every member of each non-invariant bucket with its
window and the reason it landed there. **NOT a gate**: the exit code is instrument health.
