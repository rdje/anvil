---
id: publish-a-clean-copy-of-the-unpublished-history
title: Publish a clean copy of the unpublished history
answers:
  - "how can ANVIL publish its local commits without publishing generated artifacts"
  - "did the owner approve a clean replay of the unpublished commits"
date: 2026-12-05
status: accepted
tags: [git, publication, artifacts, provenance, owner-directive]
evidence: docs/tasks/ARTIFACT-CLEANUP.md (.4a and .4b1)
reverify: 'git merge-base --is-ancestor cb147a83e334ed477c773497cb5f6f1021c52467 HEAD'
---

# 0137 — Publish a clean copy of the unpublished history

## Decision

On 2026-12-05 the owner selected **Approve clean replay (Recommended)**
in response to a request to prepare a clean copy of the unpublished
commits on the current remote base, keep the originals locally and
publish the copy after verification.

This is a one-time publication decision within
[`ARTIFACT-CLEANUP.4`](../tasks/ARTIFACT-CLEANUP.md). The published base
was verified at `cb147a83e334ed477c773497cb5f6f1021c52467`. Preserve the
original local commits on a local ref. Prepare a separate linear range
above that base. Omit the regenerated outputs, preserve authored
sources and commit attribution, and update live Git references that
must resolve on the published line. Restore the nine missing Codex
trailers owned by `TRUST-HARDENING.63`.

Audit every candidate tree and the outgoing object set. Verify the
candidate's authored content against the originals and record any
historical replay that depends on an omitted output. Run the pre-push
checks in `COMMIT.md`, confirm the remote base again and publish by
ordinary fast-forward. Read the resulting hosted CI verdict.

[`0031`](0031-ssd-volume-exclusivity.md) remains the
append-only policy for the preserved originals and published history.

## Basis

The audit at the 300-commit checkpoint found 613 generated blobs in
the outgoing range. Some paths also held authored content at other
revisions. Identifying generated versions by their provenance preserves
the authored versions. `ARTIFACT-CLEANUP.3` migrates the seven generated
outputs that still had active citations at that checkpoint.
