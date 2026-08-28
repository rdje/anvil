# `scripts/control_hook_modes.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether the driver's **hook-mode meta-check** can fire, and whether it stays silent on the real
repository. The leg it controls exists because **git silently skips a hook it cannot execute** —
so one lost mode bit turns the entire **E3** layer off for every clone, with no signal at all.
That is not hypothetical: the defect `NEGATIVE-CONTROL-MODE-FIDELITY` owns took three executable
bits in flight and **landed them in a commit**. `.1` repaired the instrument that destroyed them;
this leg is the assertion that a lost one is *seen*.

**The leg is worse-placed than most for going quietly inert.** It lives inside a meta-check that
almost never speaks, so nothing routine would ever exercise it — which is precisely the
self-ticked box `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies, and precisely why it ships with a
control.

**11 rows.** It fires on a hook committed `100644`, names the file **and** its mode, and prints
the **two-part** repair — `chmod +x` *and* `git update-index --chmod=+x`, because moving the
working-tree bit alone leaves the index, and the index is what a clone materialises. One bad hook
among good ones still fires, so a breach cannot be diluted by its neighbours; a symlink mode
(`120000`) is not waved through; and a hook whose *name* contains `100644` is judged on its mode,
not on its path. Row `D1` holds the driver's own interface: an unknown argument is refused at
`exit 2` rather than falling through to a no-argument run.

**RUNG R1 THROUGHOUT** ([`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)):
every row is a constructed `git ls-files -s` line fed through `DOCTRINE_HOOK_MODES`, so there is
no substitution to mis-type, `exit 9` cannot occur, and **no file's mode is touched** — which
matters more here than anywhere else in this repository, since mutating a mode is the very defect
the tree exists to remove.

**The needle is searched in stderr only**
([`0112`](../decisions/0112-a-needle-is-matched-against-the-breach-corpus-not-the-whole-output.md)):
the driver writes every message through `note()`, which is `>&2`, so a needle can only be
satisfied by something the driver actually said.

**`F0` is the floor and runs first, on the real unseamed path.** The seam replaces the
*derivation*, so nothing else here can tell whether `git ls-files -s` reaches anything at all —
and a derivation returning nothing would pass the leg vacuously. `F0` requires a non-zero tracked
count and a silent verdict. Row `C1` records the complement honestly: an empty *swept* set is
silent by construction and is therefore **not** evidence about the real one.

**`Z1` is `DOCTRINE_ENFORCEMENT.md` §9's delete-the-subject probe.** With the mode comparison
neutered in a copy, the `100644` fixture goes silent — so the comparison is what decides. The
copy is **re-rooted** as part of being made and required to still **parse** (`bash -n`), which is
`CI-GATE-HEALTH.21`'s rule and `WORK-UNIT-ID-DOMAIN-GAP.4`'s, applied rather than re-learned.

## Output

11 rows PASS/FAIL + exit status; per-row stdout and stderr and the mutated driver copy under
`.cache/scratch/control-hook-modes/`. A row that fails prints the driver's own stderr indented
beneath it.
