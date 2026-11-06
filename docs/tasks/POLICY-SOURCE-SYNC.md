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
  Status: `done`
  Goal: `Bring CLAIM_VERIFICATION.md's body back to byte-identity with its source, and rehome the two local bullets.`
  Acceptance: `The body outside the fence hashes equal to the source file. The two bullets, on stating a basis and on refusing a prose gate, move to a decision record with their measurements intact, and the fence points at it. The fence states the revision adopted and that its earlier byte-identity claim was false from 2026-08-18. Containment checks stay green with no baseline raised, or the leaf says exactly why not.`
  Verification: `DONE 2026-11-06. THE BODY OUTSIDE THE FENCE NOW HASHES EQUAL TO THE SOURCE: SHA-256 9f99df25209c43af, pgen revision 178251cce, checked by a script that strips the fence and compares against the source file. WHAT THE SOURCE ADDED AND ANVIL NOW CARRIES: state every rule in domain-free terms first; the per-X fact checked against per-Y data row; ask what you are re-deriving, and attribute a red check by revert-and-re-apply; a claim about a set carries its enumeration both ways; the project's own history as the cheapest oracle; section 4.1 on how a published claim is graded when challenged; and the adoption step to read the standard in your own domain. THE TWO LOCAL BULLETS MOVED VERBATIM to decision 0130, 4,947 bytes, so nothing they said is lost; 0130's reverify shows each present in the old body and the record and absent from the standard. THE FENCE NOW STATES THE REVISION AND THAT ITS EARLIER CLAIM WAS FALSE from 2026-08-18. scripts/claim_assertions.py's comment cited the moved bullet and now cites 0130. CONTAINMENT STAYS GREEN WITH NO BASELINE RAISED: check_live_doc_containment.py exit 0; --debt reads this surface's worst part 6,020 B against its pinned 5,911 B and a 9,216 B ceiling, inside its allowance; the worst part is now the fence and no longer section 4. Checks: the hash comparison; reverify_run.py on 0130; claim_assertions.py and verify_reported_claim.py --self-test; live_doc_inventory.py --debt and --partitions; check_doctrines.sh via the hook. Docs only.`
  Commit: `POLICY-SOURCE-SYNC.1 — the body matches its source again, and two local rulings get their own record`

- ID: `POLICY-SOURCE-SYNC.2`
  Status: `pending`
  Goal: `Bring LIVE_DOCUMENT_SIZE_CONTAINMENT.md's body to its source, apply the book exception, and own the new obligations.`
  Acceptance: `The body hashes equal to the source's body at a named revision. The owner's instruction that the book carries no size limits is reflected in the book's registry record. The derived-state classification and the task-narration bound are each met or owned by a named leaf, with the reason recorded.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `POLICY-SOURCE-SYNC.2` | `pending` | Same merge, plus the obligations the update adds. |
| — | `POLICY-SOURCE-SYNC.1` | `done` | **Hash-equal to source `178251cce`.** Two local rulings moved to `0130` verbatim. |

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
| `2026-11-06` | `POLICY-SOURCE-SYNC.1` | hash comparison of the body against the source; `scripts/reverify_run.py` on `0130`; two `--self-test`s; `live_doc_inventory.py --debt` and `--partitions`; `check_live_doc_containment.py`. | Body hash `9f99df25209c43af` equals the source. Worst part 6,020 B against a 9,216 B ceiling. No baseline raised. |
| `2026-11-06` | `POLICY-SOURCE-SYNC.0` | `diff` of each body against its source with the fences removed; `git log` on both sources, read only. | Both have moved. `CLAIM_VERIFICATION.md`'s byte-identity claim is false. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `POLICY-SOURCE-SYNC.1` | `POLICY-SOURCE-SYNC.1 — the body matches its source again, and two local rulings get their own record` | Decision `0130`. Docs only. |
| `POLICY-SOURCE-SYNC.0` | `POLICY-SOURCE-SYNC.0 — two adopted standards moved at their source` | Registration only. |

## Changelog

- `2026-11-06`: Created on the owner's session-start directive.
