# `scripts/precommit_cargo_cost_replay.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**what a pre-commit check that shells out to `cargo` actually costs, in the regime a
developer actually pays.** `DOCTRINE_ENFORCEMENT.md` §4(7) says a check is *"fast, or
deferred"*, and `PASS-ORDER-CLAIMS` was kept at pre-commit on **two** timings — 1.08 s warm
and 3.52 s "when the crate must relink". `.4d` then observed a rebuild after a real source
edit at **97.56 s**, four times the whole driver, and registered
`STRUCTURED-EMISSION-EXPANSION-2.4f`.

**THERE ARE THREE REGIMES, NOT TWO, AND CONFLATING THEM IS WHAT PRODUCED THE ORIGINAL
ERROR:**

| Regime | Pays | Is it the pre-commit case? |
| --- | --- | --- |
| `cold` | a full build — no cache for this source path at all | only on a fresh clone or after `cargo clean` |
| `edited` | an incremental rebuild **plus** a link, after a real `src/` edit | **yes** — a developer committing source has been building all along |
| `warm` | process start-up only | only if nothing changed |

**THE `edited` REGIME IS REPLAYED FROM REAL COMMITS, NEVER SIMULATED BY TOUCHING A FILE.**
`touch src/config.rs` re-links but recompiles nothing, which is a **fourth** regime and is
roughly what the original 3.52 s measured. Here the edits are the diffs this repository
actually made: for each commit `C` touching `src/`, the worktree settles at `C^` with a warm
cache, `C` is checked out, and the invocation is timed. One worktree and one target
directory are reused across the series, walking forward — which is what a developer's cache
does too.

**THE MEASURED COMMAND IS EXTRACTED FROM `scripts/pass_order_census.py`, NOT TYPED.** A
hand-copied argument vector would keep measuring whatever it was the day this file was
written — [`0033`](../decisions/0033-shadow-enumeration-classification.md)'s shadow in a
timing instrument, where the symptom is a number that stays plausible forever. A census that
no longer issues that vector is a **floor**, never a fallback to a plausible default.

**FLOORS at exit 2**, because a plausible-looking number is the failure mode here: fewer
commits touching the path than requested (the distribution would be narrower than it
claims); a replayed invocation that **fails** in any regime (a failing `cargo run` returns
fast, and a fast failure must not be averaged in as though it were cheap); and — the one
that matters most — **an `edited` sample indistinguishable from `warm`**. If `C` and `C^`
differ in `src/` and the rebuild costs nothing, the replay is not exercising the regime it
reports: the checkout did not land, or the cache was already warm for that revision. That is
the *harness manufactured the number* trap `hand_rolled_restore_census.py` hit on its own
`.cache/` reset, guarded here in advance rather than after the fact.

**WALL-CLOCK IS NONDETERMINISTIC AND SAYS SO.** Every figure is a property of the machine and
its load at that moment, so the report prints the sample count and the spread rather than one
number, and this is an **instrument, not a gate** (§4(3) forbids a nondeterministic verdict).
**Quiesce the machine first**: `TOOLBOX.md` §6 records a denominator timed while two other
repositories' drivers were running, published as `31.02 s` against a true `21.48 s`, and
`.4d` had to withdraw it.

**It opens a git worktree** under `.cache/precommit-cost-replay/` and removes it in a
`finally`, so the live tree is never checked out to another revision.

## Output

per-regime `n`, median, min and max, then every sample with its revision and the
`--shortstat` of the `src/` diff that produced it — so a reader can see *which* edit cost
what, rather than an average with no shape.

**5 rung-R1 `--self-test` rows.** `S1`/`S2` assert the invocation is extracted and still
carries the profile whose resolution is the reason for the cargo call at all; `S3` requires a
census with no cargo vector to **floor** rather than fall back; `S4` requires an impossible
sample size to floor rather than quietly narrow the corpus; `S5` holds the corpus derivation.
