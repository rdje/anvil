# `ARCHIVE-RETRIEVAL`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is
`scripts/verify_changes_archive.sh`.

## What it proves

every `docs/archive/` descriptor's retired content is still **retrievable**: the locator
resolves, `git show <locator>:<former_path>` succeeds, and the retrieved bytes reproduce the
declared line count, byte count and SHA-256 — decision `0053`
(`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b`). **Why it exists at all:** retiring
`CHANGES.md` left 2.6 MB of history retained by the git version object, which
`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` calls *"a conditional retention mechanism, not a
self-proving archive"* — conditional on the objects being reachable, on the history never
being rewritten (decision `0031` forbids it, which is what makes them stable), and on a
clone being deep enough. *"It's in git history"* is an assumption; a descriptor naming a
retention owner, a reachability guarantee and a recovery procedure is a contract. **The
digest leg is what makes this an ORACLE rather than a presence check** (§6.1): a descriptor
can be edited, a digest cannot be made to match content that is not there —
negative-controlled both ways at `.8b` (corrupt the digest ⇒ fires; break the locator ⇒
fires; edit unrelated prose ⇒ silent). **Count-floored, and the floor is the §9 acceptance
test made permanent**: an empty `docs/archive/` FAILS, because every other path here is a
per-descriptor assertion, so a tree with no descriptor would pass forever while proving
nothing — probed by removing the descriptor and re-running (exit 1), then restoring (exit
0). **Not scope-aware, deliberately** — like `README-GROWTH` and `BOOK-LINK-TARGETS`: a
shallow re-clone, a partial clone, a graft or a force-push breaks retrievability without
touching `docs/archive/` at all. **A doctrine rather than an assertion inside an existing
one**, and the `feedback_full_factorization` test was applied rather than waved through:
`MEMORY-ARCH` owns the resume pointer, `README-GROWTH` the landing page,
`EVIDENCE-CITATIONS` gate-evidence banks, `TASK-TREE-OWNERSHIP` co-staging,
`ENUMERATION-PARITY` declared list pairs, `BOOK-LINK-TARGETS` book links,
`TABLE-RENDER-FIDELITY` table shape, `NO-BOOT-VOLUME-REFS` paths — none has an opinion about
whether a *retired* document is still there, so the subject is unowned and this is the first
mechanism, not a second. **Honest limit, stated rather than implied** (§9): it proves
retrievability *from this clone*. It cannot prove the remote still holds the objects and it
cannot prevent a rewrite — it can only fail loudly after one, which is why the descriptor
must ALSO carry the contract in prose. **NOT absorbed by the containment control plane** —
settled at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6a` (decision `0053`, `2026-08-08`
amendment). That leaf's registry must NAME this check as `docs/archive/`'s retrieval
control, which is what the doctrine's *generation or retrieval checks* field is for, and
must not re-implement it. **The count floor decides it:** standalone the floor is a fact
about the filesystem — `docs/archive/` is non-empty or this fails — while absorbed it would
necessarily become *"the registry declares an archive record"*, a declaration under the
author's own hand, so deleting the record would delete the assertion with it. That is the
self-authorizing check the containment doctrine forbids everywhere else, and the §9 vacuity
failure the floor exists to prevent. If `.6` ever re-implements digest verification
internally, **that** is the duplicate to delete, not this doctrine
