---
id: a-fixpoint-converges-for-content-not-for-history
title: A "measure, write, re-measure" fixpoint converges for a size and never for a commit count
answers:
  - "why is my declared commit tally wrong the moment it lands"
  - "can I pin a number that counts commits"
  - "the check went red in the commit that recorded it green"
  - "live-doc-authority: FAIL: declares governed_commits N, git measures N+1"
date: 2026-08-12
status: current
tags: [doctrine, measurement, gotcha, live-doc-containment]
evidence: docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md (.20); TOOLBOX.md §10; docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md
reverify: python3 scripts/live_doc_inventory.py --authority; git log --format=%h 2d01e8e..HEAD -- TOOLBOX.md | wc -l
---

A declared number that must match the resulting tree is pinned by a **fixpoint**: measure,
write, re-measure, until the drift is 0. That loop terminates only when the quantity is a
property of **content** — a byte count, a line count, a widest line — because content is
fully known before the commit lands.

It does **not** terminate for a property of **history**. A tally of *commits that touched X*
counts the commit that writes the tally, so every written value is stale on arrival, and
bumping it by one just moves the same error into the next commit.

Measured at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b2a`: it declared `governed_commits:
31` for `TOOLBOX.md`, and its own commit (`b86a14d`) edited `TOOLBOX.md` to document the
mode whose tally it was pinning — 31 at `HEAD~1`, 32 at `HEAD`. `--authority` was red from
the moment the leaf recorded it green, and the leaf's own control then refused to run at
all, its saturated-instrument guard reporting the subject already nonzero.

This is [`0051`](../decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)'s
ruling on a hand-copied hash — *"it can only name the commit before the one that writes
it"* — in a second instrument, and [`0033`](../decisions/0033-shadow-enumeration-classification.md)'s
shadow test passes on the stored tally on all three counts: derivable, growth-coupled,
silent. **The repair is deletion, not a bigger number:** let the mode report what git
measures. Owned by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.20`.

Related: [[an-anti-vacuity-floor-must-be-scoped-to-its-construct]],
[[a-delegated-bound-expires-when-its-owner-closes]].
