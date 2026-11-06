# POLICY-SOURCE-SYNC: two adopted standards have moved at their source, and one local copy no longer matches its own claim

## Metadata

- Tree ID: `POLICY-SOURCE-SYNC`
- Status: `active`
- Roadmap lane: `Workflow / doctrine adoption — claim verification and live-document containment`
- Created: `2026-11-06`
- Last updated: `2026-11-06`
- Owner: repo-local workflow (opened on the owner's session-start directive)

## Goal

The owner's session-start directive names two standards whose sources live in other repositories and
asks that any update there be applied here. Both have moved since ANVIL adopted them:

| adopted copy | source | last adopted | source last changed |
| --- | --- | --- | --- |
| `CLAIM_VERIFICATION.md` | `pgen/docs/CLAIM_VERIFICATION.md` | `2026-08-15` | `2026-08-30` |
| `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` | `fsmgen/LIVE_DOCUMENT_SIZE_CONTAINMENT.md` | `2026-08-08` | `2026-11-04` |

Each local adoption note says later revisions are adopted only by deliberate local review, so this
tree is that review. Sources are read only and nothing here writes to those repositories.

`README_POLICY.md` is out of scope: the same directive asks only that it be adopted, which it is, and
an owner ruling of `2026-07-31` records its origin as a template and not an upstream.

**A local defect turned up on the way in.** `CLAIM_VERIFICATION.md`'s adoption note says its neutral body
is unedited and byte-identical to the source. That has been false since `2026-08-18`, when two
ANVIL-specific bullets were written into the body's section 4.

## Non-Goals

- **Not building new containment machinery ahead of product work.** Where the updated doctrine adds an
  obligation ANVIL's checker does not yet meet, this tree records it and owns it, and the owner's
  standing product-first order decides when it runs.
- **Not rewriting a source's wording to suit ANVIL's vocabulary.** The source says *director* where ANVIL
  says *owner*. The body stays byte-identical, and the fenced note says what maps to what.

## Acceptance Criteria

- Each adopted copy's neutral body is byte-identical to its source at a named revision, proved by hash.
- ANVIL-specific content lives in the fence or in a decision record, and nothing it said is lost.
- Each new obligation in a source is either met here or owned by a named leaf.

## Task Tree

- ID: `POLICY-SOURCE-SYNC`
  Status: `active`
  Goal: `Apply the source updates to both adopted standards and own what they newly oblige.`
  Children: `POLICY-SOURCE-SYNC.0`, `POLICY-SOURCE-SYNC.1`, `POLICY-SOURCE-SYNC.2`

- ID: `POLICY-SOURCE-SYNC.0`
  Status: `done`
  Goal: `Register the review with what moved.`
  Acceptance: `The tree exists and each source's movement is stated by revision.`
  Verification: `DONE 2026-11-06. Read-only comparison of each body against its source, with the adoption fences removed. CLAIM_VERIFICATION.md: 89 lines only in the source and 52 only here, the 52 being mostly the two local bullets. LIVE_DOCUMENT_SIZE_CONTAINMENT.md: 89 lines only in the source and 12 only here, all 12 of them lines the source reworded.`
  Commit: `this POLICY-SOURCE-SYNC.0 commit`

- ID: `POLICY-SOURCE-SYNC.1`
  Status: `pending`
  Goal: `Bring CLAIM_VERIFICATION.md's body back to byte-identity with its source, and rehome the two local bullets.`
  Acceptance: `The body outside the fence hashes equal to the source file. The two bullets, on stating a basis and on refusing a prose gate, move to a decision record with their measurements intact, and the fence points at it. The fence states the revision adopted and that its earlier byte-identity claim was false from 2026-08-18. Containment checks stay green with no baseline raised, or the leaf says exactly why not.`
  Verification: `pending`
  Commit: `pending`

- ID: `POLICY-SOURCE-SYNC.2`
  Status: `pending`
  Goal: `Bring LIVE_DOCUMENT_SIZE_CONTAINMENT.md's body to its source, apply the book exception, and own the new obligations.`
  Acceptance: `The body hashes equal to the source's body at a named revision. The owner's instruction that the book carries no size limits is reflected in the book's registry record. The derived-state classification and the task-narration bound are each met or owned by a named leaf, with the reason recorded.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `POLICY-SOURCE-SYNC.1` | `pending` | Direct merge, and it removes a false claim. |
| 2 | `POLICY-SOURCE-SYNC.2` | `pending` | Same, plus the obligations the update adds. |

## Decisions

- `2026-11-06` (`.0`): **Byte-identity is the merge method, and the local content moves out.** It keeps
  the neutrality claim checkable by hash, instead of relying on anyone's memory of what was edited.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-11-06` | `POLICY-SOURCE-SYNC.0` | `diff` of each body against its source with the fences removed; `git log` on both sources, read only. | Both have moved. `CLAIM_VERIFICATION.md`'s byte-identity claim is false. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `POLICY-SOURCE-SYNC.0` | `POLICY-SOURCE-SYNC.0 — two adopted standards moved at their source` | Registration only. |

## Changelog

- `2026-11-06`: Created on the owner's session-start directive.
