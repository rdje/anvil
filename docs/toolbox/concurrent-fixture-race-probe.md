# `scripts/concurrent_fixture_race_probe.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a test fixture that is unique among TESTS and shared among PROCESSES.**
`anvil::paths::sandbox_root()` resolves to one directory per CHECKOUT, so a fixture that
joins a fixed name onto it is safe under one `cargo test` — libtest's parallelism is threads
inside one process, and the names do not collide — and a data race across two. One run's
`remove_dir_all` on entry deletes the tree the other is mid-write in. **THE COST IS THE
DIAGNOSIS, NOT THE RETRY:** the panic names the writer under test and an absent file
(`write_bundle: ... introspection.json: No such file or directory`), so the suite
manufactures a red that reads exactly like a product defect, and the next reader chases it
into `src/` before finding the fixture. Measured at `CI-GATE-HEALTH.10`: **24 of 25**
overlapping rounds collided at the parent commit, **0 of 25** after the repair.

**NOT A GATE, AND NOT A DOCTRINE CHECK.** `DOCTRINE_ENFORCEMENT.md` §4(3) requires a check
to be deterministic; a race is the opposite by construction. The honest claim this
instrument makes is *"the collision reproduced k times in R attempts"* — never *"the tree is
compliant"* — so its exit code is instrument health, the line `book_prose_census.py` and
`hunt_sweep.py` already draw. A run that reproduces the race exits `0` and says so.

**THE OVERLAP FLOOR IS THE ONE TO READ, because every other way this instrument can fail
looks like good news.** A pair that never actually ran at the same time reports zero
collisions, and that output is indistinguishable from a repaired tree — decision
[`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)'s *the experiment
never ran*, arriving through the **schedule** instead of through a mutation, where no
mutation-hygiene tool can see it. Each round therefore records both processes' wall
intervals and asserts they intersect, and a run where no round overlapped is a **floor**
rather than a verdict. `--serialize` is the rung-R1 parameter sweep that proves that floor
can fire: same pair, back-to-back, and it must trip.

**THE PAIR IS THE TEST BINARY, NOT `cargo test`.** Two `cargo test` processes contend on the
build-directory lock, so a probe that let them build would be measuring cargo's lock and
calling it concurrency. The binary is built once up front, located from cargo's own artifact
stream, and raced directly.

## Output

per-round exit codes with the overlapping and collided tallies, then the verdict in words.
**8 rung-R1 `--self-test` rows.** `F1`/`F2`/`F3` are the floors by name — a round count that
observes nothing, a `--test` filter matching no test (a renamed subject must never read as a
clean tree), and the overlap floor under `--serialize`. `S1` is `F2`'s discriminating half,
requiring the live default subject to still match exactly one test, so the row cannot pass
on a fixture the repository does not have. `S2` requires the un-swept form to overlap, or
`F3` proved nothing about the sweep. `S3` and `S4` fire the counting leg in both directions
against commands whose verdict is known outright — a pair that cannot fail must report `0`
collided rounds, a pair that always fails must report every round — so a broken counter is
loud in whichever direction it broke. Floors exit `2`; a failed self-test row exits `1`.
