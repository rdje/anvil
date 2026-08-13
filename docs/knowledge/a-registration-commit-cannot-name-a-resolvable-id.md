---
id: a-registration-commit-cannot-name-a-resolvable-id
title: A tree-**registration** commit can only name `<TREE>.0`, and the ID Rules guarantee that id resolves against nothing
answers:
  - "why does my commit subject FOO.0 resolve against no task-tree node"
  - "what work-unit id do I use when registering a NEW task tree"
  - "why does live_doc_inventory --authority fail on a registration commit"
  - "what is the pinned grandfathered authority residue and may I add to it"
  - "can a task file declare zero nodes"
  - "does .githooks/commit-msg prove a work-unit id exists"
  - "why did a commit subject starting with MEMORY.md pass the commit hook"
date: 2026-08-13
status: current
tags: [gotcha, task-tree, doctrine-enforcement, commit-workflow, registry]
evidence: ".githooks/commit-msg (the shape pattern `^[A-Z][A-Z0-9-]+(\\.[0-9A-Za-z]+)+`); docs/TASK_TREE.md `ID Rules` (\"Child IDs append dot-separated POSITIVE integers\"); docs/live-doc-registry.json `class_limits.maintained_reference.authority_grandfathered` (17 commits, pinned by count + SHA-256); scripts/live_doc_inventory.py `era_unresolvable()`; docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md §(e); docs/tasks/WORK-UNIT-ID-DOMAIN-GAP.md"
reverify: "python3 scripts/live_doc_inventory.py --authority   # green, and its summary line reports the 17 PINNED historical commits beside a residue of 0. To see the set itself and prove it is derived rather than asserted, delete `authority_grandfathered` from docs/live-doc-registry.json and re-run: 13 live residue events return, named by commit."
---

Two mechanisms this repository already trusts contradict each other, and neither is wrong
on its own:

- **`.githooks/commit-msg` requires at least one dot-segment** —
  `^[A-Z][A-Z0-9-]+(\.[0-9A-Za-z]+)+[[:space:]]+[—:-]`. A bare `<TREE>` subject is
  rejected.
- **`docs/TASK_TREE.md`'s *ID Rules* admit only *positive* integers** as child segments,
  so `<TREE>.0` is not a node and can never be declared.

A commit that **registers a new tree has no leaf yet**. The only subject that satisfies
the hook is therefore one the id domain can never contain — which is why 14 governed-era
commits over 7 trees name `<TREE>.0`, every named tree exists, and not one of those ids
resolves.

**The hook proves SHAPE, never existence.** That an id resolves is asserted by
`scripts/live_doc_inventory.py --authority` and by nothing else — and until
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2` moved `docs/tasks/` into the class that mode
governs, the leg looked at 14 surfaces none of these commits had touched, so it reported a
clean `residue 0` for months.

Two smaller shapes fail the same way: a task file that declares **no `- ID:` node at all**
(`RESUME-POINTER-CONTRACT.md`, `0` nodes in the index) makes its own subjects unresolvable,
and the shape pattern reads `MEMORY.md — …` as tree `MEMORY`, segment `.md`.

**What to do.** The 17 historical commits are **pinned**, not forgiven — count plus
SHA-256, and the declared set is held **equal** to what git derives, so a new unresolvable
id fails on the commit that mints it and a repaired one fails too, asking for a re-pin.
Do not hand-edit the digest to make a run go green. The forward repair — which id a
registration commit should carry — is [[work-unit-id-domain-gap]]'s `.1`; until it lands,
**register a new tree inside a commit that already carries a resolving leaf id**, which is
what `.16b2` did and why that registration cost no eighteenth entry.

Related: [[an-exact-token-residue-cannot-see-its-own-prefix]].
