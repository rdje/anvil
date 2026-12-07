# `scripts/part_change_gate.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**what a commit CHANGES in one part** — the reusable per-part harness, and its first
assertion: a task file's `- Last updated:` field may not **grow**. `docs/TASK_TREE.md` asks
Metadata for a *date, overwritten in place*; `0063` §(f) could only write that as prose.
**The basis is the ruling, not a detail** (`0067`): a change-scoped check has three
candidate bases and *they coincide the moment the commit lands*, so the obvious *worktree vs
`HEAD`* is identically empty at every CI checkout and would read green forever at the layer
`0057` says nothing in the repo can observe. It reads the **INDEX against `HEAD`** when
something is staged — the index is what lands, so an unstaged growth is silent — and falls
back to **`HEAD` against `HEAD~1`** on a clean tree. **Grandfathered by construction**: the
baseline is read from git per part, so no pinned set exists to drift. `--replay` re-derives
the class from history **with its population** — **248 of 314 at-risk rewrites, 79.0 %**,
+72,360 B over 44 parts — and **refuses a zero-exposure window**, printing it vacuous rather
than clean; `--since REV` derives a window instead of hand-counting one. Both were added at
`-2.24`, after the bare count let `0067` publish an observance claim over an **empty**
sample; `--census` re-derives the premise (**92** field lines over 91 parts, the two frozen
chains at 33,890 B and 21,782 B — a *smaller* number here is a retro-edit and a failure per
`0063` §(d)). **29 rung-R1 `--self-test` rows**, exit-code discriminated: `S4` fires on
accretion containing no `Previously` at all, `S5` on a **second** field line — the third
syntax, which a per-line predicate is silent on — `S6`/`S8` stay silent on a shrink and on
growth elsewhere in the same part, and `F2`/`F3` are §9's *delete the subject* at exit 2.

For growing parts, the same comparison reads the earlier registry and update
history. Growth must leave the declared rollover reserve. A seal with a reciprocal
successor in the same change can use that reserve. `C1`–`C7` exercise the capacity
boundary, the reciprocal link, and reductions. `R1`–`R4` supply equivalent Git
responses for staged and clean-tip comparisons. Both require the before revision
for history and distinguish low-headroom growth from a reciprocal seal.

## Output

The check reports the basis, number of changed parts, date-field growth, and
insufficient rollover capacity. `MEMORY-ARCH` runs it on commits and in CI.
