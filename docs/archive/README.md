# Archive descriptors (`archive_terminal` retention contracts)

Content that **leaves the working set** must stay retrievable. This directory holds one
small tracked **descriptor** per departure, satisfying the *"Archive descriptor contract"*
of [`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../../LIVE_DOCUMENT_SIZE_CONTAINMENT.md).

A departure is not always a whole file. `changes-md` retired one; `task-tree-index-closed-rows`
sealed a **subset of a file that stays live**. Both declare the identity of the content **as
the repository actually held it** at a locator — never a synthesized extract, since the
doctrine's transition protocol forbids altering record order or identity on the way out.

A descriptor is **not** the content, and this directory is **not** a dump. It is the
answer to one question: *the file is gone from the tree — where is it, is it still
there, and how do I get it back?*

## What completeness means here

**A literal table of contents, proving every member.** The doctrine requires a
collection front door to state this (*"Presence of an index file alone proves none
of these"*). Each tracked Markdown descriptor in this directory has exactly one
linked row. `ENUMERATION-PARITY` checks the catalogue against those files.

<!--enum:archive-descriptors-->

| Descriptor | Retired surface | Retired at | Covered range |
| --- | --- | --- | --- |
| [`changes-md.md`](changes-md.md) | `CHANGES.md` — the per-commit change log | `2026-08-08`, `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b` | `2026-04-15` … `2026-08-08`, 718 entries |
| [`task-tree-index-closed-rows.md`](task-tree-index-closed-rows.md) | `docs/TASK_TREE.md` — its 70 terminal-status index rows (the file itself stays live) | `2026-08-12`, `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b` | `2026-05-14` … `2026-08-12`, 70 rows / 186,666 B |

<!--/enum:archive-descriptors-->

## The contract every descriptor here carries

Each declares, as machine-readable `- \`field\`: \`value\`` lines:

`schema` · `surface_id` · `former_path` · `locator` · `lines` · `bytes` · `sha256`

…and, in prose, the four things a version object cannot supply on its own — a
**retention owner**, a **reachability guarantee**, a **recovery procedure**, and the
**sealing reason, date and verifier**.

## Why the prose fields are not optional

> *"A version object is a conditional retention mechanism, not a self-proving
> archive."* — `LIVE_DOCUMENT_SIZE_CONTAINMENT.md`

"It's in git history" is an assumption, not a contract. It is conditional on the
objects being reachable, on the history not being rewritten, and on a clone being
deep enough to hold them. A descriptor names who owns each condition.

## The proof is re-executed, not asserted

[`scripts/verify_changes_archive.sh`](../../scripts/verify_changes_archive.sh)
re-runs each descriptor's own retrieval command and compares the result against the
declared line count, byte count and SHA-256. It is registered as the
**`ARCHIVE-RETRIEVAL`** doctrine, so `.githooks/pre-commit` (E3) and CI (E4) run it on
every commit — unconditionally, because a rewrite or a shallow re-clone can break
retrievability without touching this directory.

It is **count-floored**: an empty `docs/archive/` is a hard failure, not a quiet pass.

## What may and may not be routed here

- **May:** an exact historical terminal whose live copy has been proved unnecessary.
- **May not:** new appendable prose. A descriptor is a controlled terminal, never
  permission to route live content into an opaque dump — and a `frozen`/archived
  surface *"cannot accept new content or act as an overflow destination."*

Sealed units are immutable. A correction is a **superseding** descriptor recording
what actually happened, never an edit to a digest so it matches.
