# Archive descriptor — `CHANGES.md`

The per-commit change log ANVIL kept from its first commit until `2026-08-08`. It was
**retired and deleted** at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b`; this file is
its retention contract. Rationale:
[`0053`](../decisions/0053-changes-md-retirement.md).

## Declared identity

The fields [`scripts/verify_changes_archive.sh`](../../scripts/verify_changes_archive.sh)
re-derives on every commit. They are declarations, not evidence — the evidence is that
re-derivation reproducing them.

- `schema`: `archive-descriptor/1`
- `surface_id`: `changes-md`
- `former_path`: `CHANGES.md`
- `locator`: `614ad7e203520de45635395cfb2488235be6b6c0`
- `lines`: `49640`
- `bytes`: `2691675`
- `sha256`: `8568c8c65c1071d72c7bb098745ee6b67db77f96ae253fe7a316c8c2f3963490`
- `blob`: `912ff9a9e1391fcb49a26803f4797b4c8c0401e1`

**Covered range:** `2026-04-15` … `2026-08-08` — **718** entries, written across **838**
commits, from `5f6022f` (*Initial scaffold + Phase 1 cone-adapter hardening*) to the
locator commit itself. The locator is the **last commit that contained the file**; the
commit that removed it is the locator's child.

Ordering note, so a retriever is not surprised: the file is newest-first, but its final
two entries are **not** the oldest. They are the additive pointer stubs that decision
[`0038`](../decisions/0038-landed-changes-entries-are-immutable.md) prescribed as the
repair for historically misplaced entries — position being itself a record, the repair
was never a relocation.

## Retrieval procedure

Tool-neutral, repository-root-relative, and needing no AI agent, editor or harness:

```bash
git show 614ad7e203520de45635395cfb2488235be6b6c0:CHANGES.md              # read it
git show 614ad7e203520de45635395cfb2488235be6b6c0:CHANGES.md | shasum -a 256   # prove it
git log --all --oneline -- CHANGES.md                                    # every revision
git log -S'<phrase>' --oneline -- CHANGES.md                             # find an entry
```

To search the retired content for a leaf id or a phrase — the two access patterns
`SESSION_BOOTSTRAP.md` used to name — pipe the retrieval:

```bash
git show 614ad7e203520de45635395cfb2488235be6b6c0:CHANGES.md | grep -n 'HIERARCHY-AWARE-IDENTITY.1'
```

The measuring instrument survives its subject too:
`scripts/changes_recoverability_probe.py` reads the content from this descriptor's
locator once the working file is gone, so the measurement that justified the retirement
stays re-runnable. It takes the locator from **this file** rather than carrying a copy.

## Retention contract

The doctrine is explicit that a version object is *conditional* retention and not a
self-proving archive, so each condition is named with its owner.

| Condition | Owner | Guarantee |
| --- | --- | --- |
| The objects exist locally | the repository volume | the repository's own `.git`, which decision [`0031`](../decisions/0031-ssd-volume-exclusivity.md) confines to the project volume. Named repo-root-relative so a moved clone stays correct |
| The objects exist off-machine | `origin` — `git@github.com:rdje/anvil.git` | the locator commit is contained in `origin/main`, pushed `2026-08-08` under the exceptional-push grant of [`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(d.1) |
| The history is never rewritten | ANVIL's owner, standing directive | decision [`0031`](../decisions/0031-ssd-volume-exclusivity.md) — *never rewrite history*. This is what makes the objects stable rather than merely present today |
| Clones are deep enough to hold it | whoever clones | a default `git clone` is full-depth. A `--depth` or `--filter=blob:none` clone will not have it |

**Reachability guarantee.** The locator commit is on `origin/main`, so retrieval works
from any full clone, not only from this machine. That guarantee is *why* this leaf
waited: with every object on one disk, the sentence above could not be written truthfully,
and the doctrine requires it to be written truthfully rather than optimistically.

**Recovery procedure if retrieval fails.** The failure modes are enumerated, each with
its remedy, because "restore it from git" is not actionable when git is the thing that
broke:

| Symptom | Cause | Remedy |
| --- | --- | --- |
| `fatal: invalid object name` | shallow clone | `git fetch --unshallow` |
| commit resolves, `git show` fails | partial clone (`--filter=blob:none`) | `git fetch --refetch --filter=blob:none@none`, or re-clone without a filter |
| locator absent everywhere | history rewritten (forbidden by `0031`) | recover from any other full clone, or from `origin`'s reflog inside its retention window |
| digest mismatch | the object is not the declared content | **do not edit the digest.** Write a superseding descriptor recording what was actually found |

The first three are detected by `ARCHIVE-RETRIEVAL` at pre-commit and in CI; the fourth
is what makes that check an oracle rather than a presence test.

## Sealing record

- `sealed_on`: `2026-08-08`
- `sealed_by`: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b`
- `verifier`: `scripts/verify_changes_archive.sh` (registered doctrine `ARCHIVE-RETRIEVAL`)

**Sealing reason.** Owner directive `2026-08-08`: *"CHANGES.md should go, I mean retired.
CHANGES.md is replaceable by git log+task-trees."* The manner was decided by measurement
rather than by preference, and the measurement **reversed once** before it settled —
recorded here because the reversal is the load-bearing part:

- `.8a` scored each entry against its own commit message and its own task file, found
  **37.1 %** of content words apparently unique to `CHANGES.md`, and concluded *seal, do
  not delete*.
- `.8a2`, on an owner challenge asking *what that residue actually is*, found the figure
  had **measured the matcher**: 162 entries with date-slug headings resolved to no source
  at all and therefore scored 100 % unique **by construction**. Against every durable
  layer, only **918 of 5,958** pre-task-tree words were uncovered — 356 numeric tokens,
  295 ordinary English words (`okay`, `mainly`, `slower`), and ~15 code identifiers.
- `.8b` closed the hole `.8a2` had stated in its own conclusion (*"`src/` was NOT in the
  coverage set"*) by scoring against **every tracked file**, and checked the 15
  identifiers by hand. All of them live in the tree today.

## Replacement pointers

Where a reader now goes for what this file used to answer:

| Question it answered | Where now |
| --- | --- |
| what changed in this commit, and why | `git log`, `git show` — the commit message |
| what a task leaf built, verified and landed | `docs/tasks/<TREE>.md` — Verification Log + Commit Log |
| why a design went the way it did | `docs/decisions/`, `DEVELOPMENT_NOTES.md` |
| what the codebase looks like now | `CODEBASE_ANALYSIS.md` |
| where the work stopped | `MEMORY.md` |
