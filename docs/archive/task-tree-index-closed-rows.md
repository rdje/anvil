# Archive descriptor — `docs/TASK_TREE.md`, the closed-tree index rows

The cross-tree index accumulated one row per task tree from `2026-05-14` and **never
removed one**, so by `2026-08-12` it carried 88 rows of which 70 described trees that had
reached a terminal status. Those 70 rows were removed at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b`; this file is their retention contract.

**The surface was not retired — its closed rows were.** `docs/TASK_TREE.md` is still a live
document and still the Tier-1 index. What this descriptor retains is the **exact pre-seal
form of the whole file** at the locator below, of which the removed rows are a subset; a
descriptor over "70 rows" alone would be a synthesized artifact nothing in the repository
ever contained, and the doctrine's step 3 forbids altering record order or identity.

## Declared identity

The fields [`scripts/verify_changes_archive.sh`](../../scripts/verify_changes_archive.sh)
re-derives on every commit. They are declarations, not evidence — the evidence is that
re-derivation reproducing them.

- `schema`: `archive-descriptor/1`
- `surface_id`: `task-tree-index-closed-rows`
- `former_path`: `docs/TASK_TREE.md`
- `locator`: `8928e055f585aa1025008a0523b985a9c51d0322`
- `lines`: `395`
- `bytes`: `337138`
- `sha256`: `2c353b4ab3c2ba8d98e2b36e405725609d96e55bb0397fc0f38644bcf6ccf067`
- `blob`: `b68de07caf65aa2745310b7560705a7bd9d5a34b`

**Covered range:** `2026-05-14` … `2026-08-12` — **70** terminal-status rows
(**61** `done`, **9** `closed`) totalling **186,666** content bytes, accumulated across
**459** revisions of the file from `f2b95f7` (the first revision carrying the table, one
row) to the locator commit itself. The locator is the **last commit that contained the
rows**; the commit that removed them is the locator's child.

**The seal boundary is TERMINAL status, and one row diverges from the measurement that
justified the seal.** `.10a`'s probe grouped `deferred` with the closed set
(`CLOSED_STATUSES` in `scripts/task_tree_index_recoverability_probe.py`), which is a
reasonable grouping for *scoring recoverability* and the wrong one for *deciding what
leaves*: a `deferred` tree is "deliberately postponed with an explicit consequence"
(`docs/TASK_TREE.md`, Status Vocabulary), i.e. unfinished work that a reader scanning for
open trees must still see. `OVERFLOW-DESTINATION-INSTRUMENTATION` therefore **stayed**, and
the probe's constant was **not** edited to match — `.10a`'s figures are pinned with
`--subject-rev cb39d71` and changing the grouping would silently invalidate a recorded
measurement. 70 rows left where the probe's grouping would have removed 71.

## Retrieval procedure

Tool-neutral, repository-root-relative, and needing no AI agent, editor or harness:

```bash
git show 8928e055f585aa1025008a0523b985a9c51d0322:docs/TASK_TREE.md            # read it
git show 8928e055f585aa1025008a0523b985a9c51d0322:docs/TASK_TREE.md | shasum -a 256
git log --all --oneline -- docs/TASK_TREE.md                            # every revision
git log -S'<phrase>' --oneline -- docs/TASK_TREE.md                     # find a row's edit
```

To recover one tree's removed row rather than the whole index:

```bash
git show 8928e055f585aa1025008a0523b985a9c51d0322:docs/TASK_TREE.md \
  | grep -n '^| `PHASE-4-HIERARCHY`'
```

The measuring instrument survives its subject:
`scripts/task_tree_index_recoverability_probe.py --subject-rev 8928e05` re-reads the
pre-seal table from git, so the measurement that justified the removal stays re-runnable
against the rows themselves and not only against what remains.

## Retention contract

The doctrine is explicit that a version object is *conditional* retention and not a
self-proving archive, so each condition is named with its owner.

| Condition | Owner | Guarantee |
| --- | --- | --- |
| The objects exist locally | the repository volume | the repository's own `.git`, which decision [`0031`](../decisions/0031-ssd-volume-exclusivity.md) confines to the project volume. Named repo-root-relative so a moved clone stays correct |
| The objects exist off-machine | `origin` — `git@github.com:rdje/anvil.git` | **not yet, and this is stated rather than glossed.** The locator was **37 commits ahead** of `origin/main` when sealed, below the 250-commit cadence of [`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(d.2); §(d) directs an agent below the threshold to *neither push nor re-raise it*, and §(d.1)'s one-off grant is explicitly *"not a standing exemption for migrations"*. It reaches `origin` at the next cadence push |
| The history is never rewritten | ANVIL's owner, standing directive | decision [`0031`](../decisions/0031-ssd-volume-exclusivity.md) — *never rewrite history*. This is what makes the objects stable rather than merely present today |
| Clones are deep enough to hold it | whoever clones | a default `git clone` is full-depth. A `--depth` or `--filter=blob:none` clone will not have it |

**Reachability guarantee, and why it is weaker here than for `changes-md` without weakening
the seal.** [`changes-md.md`](changes-md.md) had to wait for a push, because deleting
`CHANGES.md` outright made the git object the **only** copy of 2.6 MB — the descriptor could
not truthfully claim off-machine reachability, and `0041` §(d.1) records the owner grant that
made the sentence writable. This seal is a different shape: `.10a` **proved** the removed rows
a duplicate before a byte moved — 12 distinct content words survive against every tracked
file, 0.1 %, of which one is a token-boundary artifact and two are re-derivable historical
measurements — so the rows' *information* is independently held by the tracked, live
`docs/tasks/<TREE>.md` files each row links to. The version object retains the exact
historical **form**, not the last copy of the content. That is what makes an unpushed locator
an honest gap to record rather than a precondition to buy, and it is why no exceptional push
was requested.

**Recovery procedure if retrieval fails.** The failure modes are enumerated, each with
its remedy, because "restore it from git" is not actionable when git is the thing that
broke:

| Symptom | Cause | Remedy |
| --- | --- | --- |
| `fatal: invalid object name` | shallow clone | `git fetch --unshallow` |
| commit resolves, `git show` fails | partial clone (`--filter=blob:none`) | `git fetch --refetch --filter=blob:none@none`, or re-clone without a filter |
| locator absent everywhere | history rewritten (forbidden by `0031`) | recover from any other full clone; failing that, the rows' content is recoverable from `docs/tasks/*.md` at 99.9 % per `.10a`, and the exact form is not |
| digest mismatch | the object is not the declared content | **do not edit the digest.** Write a superseding descriptor recording what was actually found |

The first three are detected by `ARCHIVE-RETRIEVAL` at pre-commit and in CI; the fourth
is what makes that check an oracle rather than a presence test.

## Sealing record

- `sealed_on`: `2026-08-12`
- `sealed_by`: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b`
- `verifier`: `scripts/verify_changes_archive.sh` (registered doctrine `ARCHIVE-RETRIEVAL`)

**Sealing reason.** The index breached its own inclusive ceiling — 337,138 B against the
327,680 B `.4b1` froze — and had already failed a Tier-1 read path three times by exceeding
a 262,144 B file-read limit, growing ~41 KB between the three observations while the tree
meant to contain it was being built. The **operation** was decided by measurement rather than
preference, and by the doctrine's rule 5 rather than by taste: content already present in a
richer canonical source is *"removed with a link rather than copied into another store"*, so
the rows were removed and **no `docs/TASK_TREE_CLOSED.md` was minted** — copying a proved
duplicate into a second index is the one move that clause forbids by name. Each removed row
carried its own link to the tree file that owns its content, and that link is the replacement
pointer.

**What the seal did not fix**, recorded here so the next reader does not have to re-derive
it: the file's worst content line is still **39,591 B**, carried by a *live* row, and
152,682 B still exceeds the ~25,000-token read ceiling that truncates silently. The seal
removed closed history; restoring the one-row-one-frontier contract on the rows that remain
is `.10c`.

## Replacement pointers

Where a reader now goes for what the removed rows used to answer:

| Question a closed row answered | Where now |
| --- | --- |
| what this tree set out to do, and whether it closed | `docs/tasks/<TREE>.md` — Metadata, Goal, Acceptance |
| what each of its leaves built, verified and landed | `docs/tasks/<TREE>.md` — Verification Log + Commit Log |
| which trees are closed | **derive it**, never a kept list — the runnable one-liner reading each tree file's own `Status:` metadata is in [`docs/TASK_TREE.md`](../TASK_TREE.md), immediately above its table |
| the exact index text as it stood before the seal | this descriptor's locator |
