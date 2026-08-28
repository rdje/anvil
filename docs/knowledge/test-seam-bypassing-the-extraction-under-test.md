---
id: test-seam-bypassing-the-extraction-under-test
title: A test seam that bypasses the extraction under test converts an oracle into a tautology — use a seam when the bypassed thing is INPUT, refuse one when it is the SUBJECT
answers:
  - "should my check script have an env seam for its self-test"
  - "how do I negative-control a doctrine check"
  - "can I reuse DOCTRINE_STAGED_OVERRIDE in a new check"
  - "why do the CHANGES-ENTRY-PLACEMENT controls run in a throwaway git repo"
  - "how do I test a script that reads git diff --cached"
  - "my control passes but proves nothing"
  - "where do I put a scratch git repo for a shell control"
  - "does a gate made only of exemptions need a floor"
  - "why does an untracked CHANGES.md fail the placement check"
date: 2026-08-01
status: current
tags: [doctrine, enforcement, testing, negative-control, vacuity, gotcha, shell, git]
reverify: "grep -ln 'DOCTRINE_STAGED_OVERRIDE' scripts/check_*.sh; echo seam-exit=$?; git show 614ad7e:scripts/check_changes_entry_placement.sh | grep -n 'git ls-files --error-unmatch'; echo floor-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the archive leg was unreachable until REVERIFY-EXECUTABILITY.6c2. LEG 1: ONE check carries the seam today, scripts/check_task_tree_ownership.sh, where the staged list is INPUT to the assertion. LEG 2 IS READ AT A COMMIT AND NOT IN THE TREE: its former co-holder check_diagnosis_evidence.sh and the counter-example check_changes_entry_placement.sh were BOTH deleted at decision 0053 when CHANGES.md was retired, so this card original 2-vs-1 census is no longer re-derivable from the worktree and the anti-vacuity floor is preserved as the worked example at 614ad7e. That deleted subject is why .6c named this LOOSE-not-STRICT card in scope explicitly: no tree-resolving predicate can reach it. Note 928817f, the census commit, PREDATES the check -- the file was added at 1cd46c3. THE PRINCIPLE IS UNAFFECTED and is the stable claim: the seam is admissible where the bypassed thing is INPUT, refused where it is the SUBJECT. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c2 per 0056; this card prose is UNTOUCHED."
evidence: scripts/check_changes_entry_placement.sh (retired at 0053 with the live-doc it asserted; read it at git show 614ad7e:scripts/check_changes_entry_placement.sh); scripts/check_diagnosis_evidence.sh (retired the same way; read it at git show 614ad7e:scripts/check_diagnosis_evidence.sh); scripts/check_task_tree_ownership.sh; docs/decisions/0045-changes-entry-placement-authoring-path-check.md; docs/tasks/CHANGES-ENTRY-PLACEMENT.md; DEVELOPMENT_NOTES.md
---

When negative-controlling a check, ask what the seam **bypasses**.

- If it bypasses an **input** to the assertion, a seam is fine.
  `check_diagnosis_evidence.sh` and `check_task_tree_ownership.sh` assert *"does this
  list contain `CHANGES.md`"*; a synthetic list via `DOCTRINE_STAGED_OVERRIDE` exercises
  that faithfully.
- If it bypasses the **subject** of the assertion, the control becomes a tautology.
  `check_changes_entry_placement.sh` (`CHANGES-ENTRY-PLACEMENT`, decision `0045`) *is*
  a relation between two git extractions — `git diff --cached -U0 -- CHANGES.md` and
  `git show :CHANGES.md`. Those two commands are the only places it can be wrong, so a
  seam supplying their answers tests one line of `grep -qxF` and skips the `-U0` choice,
  the `+++ b/…` header, and the deliberate read of the **index** rather than the worktree.

The repair is cheap: run the controls in a throwaway git repository under
`.cache/anvil-sandbox/` holding a copy of the script (untracked by design —
[[reference-cache-stays-untracked-public-repo]], decisions `0031`/`0043`), so the real
plumbing executes.

**Corollary — a gate whose every path is an exemption needs a floor.** The placement
check is *correctly* silent on a provenance backfill, a typo fix, and any commit that
does not stage `CHANGES.md` (99 of 768 commits in history). That same shape means it
would go green forever, reporting `ok`, the instant its subject stopped existing — hence
the untracked-`CHANGES.md` hard failure, on the same reasoning as the count floors in
[[extractor-charset-narrower-than-source]] and `check_enumeration_parity.sh`.

Full story: decision `0045`, `docs/tasks/CHANGES-ENTRY-PLACEMENT.md` `.5`, and the
`2026-08-01` `DEVELOPMENT_NOTES.md` entry of the same name. See also
[[doctrine-enforcement]] for the registry+driver a new check plugs into.
