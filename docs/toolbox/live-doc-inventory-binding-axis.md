# `scripts/live_doc_inventory.py --binding-axis`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md)
Part 1, which carries this mode's one-line summary and its invocation.

## What it pinpoints

**which per-part axis will block an author FIRST, and whether any reported mode tracks it.**
`--debt` holds a per-part debt baseline **monotonic on all three axes**
(`DEBT_MONOTONIC_KEYS["per_part"]` names `worst_lines`, `worst_bytes` and
`worst_max_line_bytes`) and then reports headroom on **one**: `_debt_row`'s `per_part` branch
reads `worst_bytes` against `ceiling["bytes"]`. So the other two are **ratcheted but never
printed** — a part can reach zero on the axis that binds it while the row beside it reads
comfortable, and the next author to add one line pays a compression detour before their own
subject can land.

**THE CLASS IS 13 COLLECTIONS, NOT 2 RECORDS**, which is why `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.69`
required the distribution before any remedy. Measured `2026-08-31` over **20** partitioned
collections: **13 bind on an axis `--debt` does not report**. The registered instance is
`docs/toolbox/` at **0 lines of 160**, with **2** parts at the ceiling and **4** within 10 %,
while `--debt` calls the collection comfortable at 12,295 of 13,312 bytes. It is not the
tightest: `docs/tasks/` sits at **223 B of 585,728** (0.04 %), `docs/doctrines/` at **47 B**,
and `docs/decisions/` and `docs/knowledge/` at **10** and **11** bytes of max-content-line
headroom — the last two on an axis nothing reports either.

**THE COMPARISON IS RELATIVE, AND THAT IS A DECISION RATHER THAN A CONVENIENCE.** Lines, bytes
and max-content-line bytes are incommensurable, so *which binds first* cannot be answered in
absolute headroom: `0 lines of 160` and `223 B of 585,728` are both at the wall, and the byte
figure is numerically the larger by three orders of magnitude. Each axis's worst part is
scored `headroom / ceiling` and the smallest wins; the absolute figure is printed beside it so
the reading stays checkable.

**IT MINTS NO LIMIT AND CHANGES NO VERDICT.** `-5.69` ruled that surfacing the axis is the
whole treatment, and **refused** a per-part warning milestone on a measurement rather than on
taste: the aggregate derivation is `warning = target − T`, `T` is the transaction quantum, and
the quantum is measured in **bytes by construction** — `docs/TASK_TREE.md`'s row contract makes
one whole task tree **one line**, so a line-delta distribution reports a median update of 1
where the real update is several KB. The axis that binds most often is therefore the one with
no `T` to subtract.

**TWO FLOORS, AND THE FIRST IS THE PREMISE ITSELF.** The reported axis is **re-derived** from
`DEBT_BASELINE_KEYS["per_part"]` rather than trusted: if that branch ever stops pinning at
least two `worst_<axis>` keys, this mode's whole reason for existing ("three ratchet, one is
reported") is false and it refuses at exit **2** instead of publishing. The second refuses an
empty walk, since zero partitioned collections reads exactly like a healthy repository.

**NO DEDICATED CONTROL, STATED RATHER THAN LEFT TO BE FOUND** — the footing `--axis-liveness`
and `--update-profile` already have. Both floors were fired in-process at `-5.69` (rebinding
the key map; an empty registry) and both fired by name; nothing re-runs that.

## Output

one row per partitioned collection, ordered by how close its binding axis is to the wall:
parts, the binding axis, its worst headroom in absolute and relative terms, how many parts sit
**at or past** the ceiling on it, how many within 10 %, whether `--debt` tracks that axis, and
the worst part's name. Then the two counts — tracked against untracked — and the note that the
untracked axes are ratcheted rather than unwatched. `--json` emits every axis of every
collection, with the 10 % and 25 % buckets the table summarises. **NOT a gate**.
