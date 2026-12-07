---
id: retain-historical-task-commit-references
title: Retain historical task commit references
answers:
  - "can a leaf's completing commit always be found by its own id"
  - "what if the completing commit names another task leaf"
  - "should the task record keep its historical completion reference"
date: 2026-12-07
status: accepted
tags: [task-trees, git-history, claim-verification]
evidence: docs/tasks/TASK-LEAF-COMMIT-SHADOW.md, commits 4aad8403 and 997b0a62
reverify: "git merge-base --is-ancestor 997b0a62 2d01e8eb && git show -s --format=%s 4aad8403 && git show --format= 4aad8403 -- docs/tasks/TRUST-HARDENING.md | rg -F -A2 'ID: `TRUST-HARDENING.8b`' && ! git log 849fcea6 --fixed-strings --grep=TRUST-HARDENING.8b --format=%h | rg -q ."
---

# 0145 — Retain historical task commit references

## Context

The commit hook checks the shape of the subject. One commit can still
complete several leaves. The leaf record for `TRUST-HARDENING.8b` points
to `4aad8403`, whose subject starts with `TRUST-HARDENING.49`. The commit's
diff marks `.8b` done. A literal search for its full ID in the history through
`849fcea6` returns no commit. An earlier Phase 8 commit, `997b0a62`, uses
the phase name before its leaf ID and predates the hook.

The [task audit](../tasks/TASK-LEAF-COMMIT-SHADOW.md) counts exact subject
prefixes after filtering subjects ending in `backfill the landed commit
hash`. Of 1109 completed leaf records carrying a `Commit:` field, 69 have
no such subject and 66 have multiple. The count measures candidates.
Inspect the diff to confirm which candidate completed the work.

## Decision

Keep the historical `Commit:` field and Commit Log references. A field can
name an alias or an older subject that the default search would miss. A
Commit Log may also group several slices on one row. Deleting the fields
in bulk would remove some links from the canonical task records.

Repair the stale mutable fields individually using the commit's diff and
the task's recorded acceptance. Identify the completing subject when
writing the task record. Preserve the original wording of sealed records
and record any subsequent clarification in their owning review.
