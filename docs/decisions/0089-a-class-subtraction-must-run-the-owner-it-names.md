---
id: a-class-subtraction-must-run-the-owner-it-names
title: A class subtraction that routes to an owner nobody runs is a dangling promise — one level below the registry the driver meta-checks
answers:
  - "what makes a check's class subtraction enforceable"
  - "why does check_live_doc_containment run live_doc_inventory modes"
  - "who runs the live-doc inventory's declaration re-derivation modes"
  - "is a doctrine bullet routed out of a check still enforced"
  - "what does the delegated leg D check"
  - "how long was live_doc_inventory --authority red"
  - "why is a delegated declaration re-derivation not duplicated inside the checker"
  - "why are --update-profile and --census not in the delegated set"
date: 2026-08-19
status: accepted
tags: [doctrine-enforcement, live-document-containment, class-subtraction, dangling-promise, feedback-full-factorization, honest-limits]
evidence: "DOCTRINE_ENFORCEMENT.md §5 (the driver meta-checks that every registered check exists and is executable, `so a registry entry can never be a dangling promise`) and §11; scripts/check_live_doc_containment.py's class-subtraction table and its new leg `D`; scripts/check_doctrines.sh's DOCTRINES array, which registers only `check_*` scripts; a git worktree at each of the last 40 landed commits re-running all six delegated modes; scripts/negative_control.sh probe, four probes on docs/live-doc-registry.json."
reverify: "mkdir -p .cache/scratch; python3 scripts/check_live_doc_containment.py > .cache/scratch/0089-containment.txt; echo containment-exit=$?; grep delegated .cache/scratch/0089-containment.txt; echo delegated-exit=$?; rm -f .cache/scratch/0089-containment.txt; bash scripts/negative_control.sh probe docs/live-doc-registry.json 's/(.)index_entries(.): [0-9]*,/${1}index_entries${2}: 0,/' fires bash scripts/check_doctrines.sh; echo probe-exit=$?; git show 5176f6d^:scripts/check_live_doc_containment.py > .cache/scratch/0089-pre.py; PYTHONPATH=scripts bash scripts/negative_control.sh probe docs/live-doc-registry.json 's/(.)index_entries(.): [0-9]*,/${1}index_entries${2}: 0,/' silent python3 .cache/scratch/0089-pre.py; echo silent-exit=$?; rm -f .cache/scratch/0089-pre.py   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the negative control was unreachable until REVERIFY-EXECUTABILITY.6c4 -- and IT STILL DID NOT RUN, which .6c5 found and .10 repaired. .6c4 rewrote the mutation to capture the quote characters by BACKREFERENCE and published it as value-agnostic; it was written in BRE, and negative_control.sh applies the expression with PERL, where a backslashed paren is a LITERAL paren. So apply refused with exit 9, SUBSTITUTION MATCHED NOTHING -- correctly and loudly -- while the FIELD still exited 0, because only the last echo decides. Perl dialect now. THE SILENT DIRECTION IS NO LONGER A READER STEP: .6c4 could not hoist it because it named git show HEAD~1, a SLIDING WINDOW (.6c5's class) -- this record landed at 5176f6d, so the version it means is 5176f6d^, while HEAD~1 today is three later revisions of that file. With a fixed locator it runs, so BOTH directions are legs and the control is finally a control. LEG 1 also stopped piping its producer into grep, which reports grep's status; the producer is redirected and its exit read on its own line. EXPECT containment-exit=0, then one delegated line naming six modes with an exit code EACH -- a count alone could not distinguish ran six, all green from ran six, read none -- then PROBE OK expected fires observed fires (check exit 1), then PROBE OK expected silent observed silent (check exit 0). The pair IS the record: the current driver catches the mutation and the pre-0089 checker does not. Scratch is repo-relative under .cache/scratch per 0031 and removed on its own statement. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 and 2026-08-29 by .10, per 0056; this record prose is UNTOUCHED."
---

# 0089 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.60`: a subtraction is only a subtraction if something runs the owner

## Context

[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md) §5 makes the driver **meta-check**
that every registered check exists and is executable, *"so a registry entry can never be a
dangling promise."* That closes the promise at the registry level.

A check's own **class-subtraction table** is a second registry one level down, and nothing
meta-checks it. `scripts/check_live_doc_containment.py` opens with one: the doctrine's *At
minimum, fail on* list has eleven bullets, and the file names, for each, either a leg it
keeps or the owner it routes to — because re-asserting an owned predicate is the second
mechanism `feedback_full_factorization` forbids.

**The routing was right and the enforcement was missing.** Four of the eleven bullets route to
a `live_doc_inventory.py` mode. The driver runs registered `check_*` scripts, so **no gate has
ever invoked any of them.**

**[CORRECTED AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.64`, `2026-08-19`, ADDITIVELY
([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)) — THE CONCLUSION HOLDS AND THE
STATED REASON IS FALSE.]** *"The driver runs registered `check_*` scripts"* is not true of this
driver: of its twelve registry entries, **`scripts/verify_changes_archive.sh` does not match
`check_*` at all**, and `knowledge-map/scripts/check_knowledge_map.sh` sits outside `scripts/`.
The driver runs **exactly the paths its `DOCTRINES` array names** — a naming convention has never
been the mechanism. As published the sentence invites a rule that is false in both directions:
naming a script `check_*` does not get it run, and not naming it that does not keep it out.
**What survives is the fact, re-derived rather than re-read:** no `live_doc_inventory.py` mode
appears anywhere in the `DOCTRINES` array, so no gate invoked one — which is what (a) repairs.
The precision of *"four of the eleven"* is also worth stating: four bullets **name** an inventory
mode, and **two of those four also name another owner** (`ARCHIVE-RETRIEVAL` alongside
`--operations`; leg `L5` alongside `--debt`), while the modes named across them number **five** —
`DELEGATED_MODES` carries a sixth, `--axis-liveness`, which the table does not name. That gap is
`-3.61`'s subject and it is wider than that leaf's own acceptance says.

Measured before it was closed, by re-running every delegated mode in a `git worktree` at each
of the **last 40 landed commits**:

| mode | RED commits in the window |
| --- | --- |
| `--authority` | **12** — one unbroken run, `5b03ad16`…`f947dda8` |
| `--classify` · `--axis-liveness` · `--debt` · `--partitions` · `--operations` | 0 |

All **twelve** registered doctrines PASSED on every one of those twelve commits. The drift was
a `docs/decisions/` declaration going stale as decision records landed — a fixpoint the record
itself states in its own text, and which had already failed once before over two commits.

## Decision

### (a) The delegating check RUNS the owner it names. Leg `D`

`check_live_doc_containment.py` gains a leg that executes each mode its subtraction table
routes to and adopts that mode's exit code. The table stops being a promise without changing
what it says.

**Run, never duplicate.** The leg re-implements no predicate: the mode's verdict *is* its exit
code (§4(1)), so the leg spawns it and reads that. This keeps `feedback_full_factorization`
satisfied by *scope* — one predicate, one owner, one execution — rather than by omission.

**Subprocess rather than an in-process call**, on the contract rather than on taste: several
modes raise `SystemExit` on their own derived floors, and each expects a fresh read of the
tree. Importing them would bind this leg to their internals instead of to the interface they
publish.

### (b) The three states are preserved, not flattened

`0` holds · `1` is a named breach · **`≥2` is an instrument fault**, raised as a `Fault` so the
check reports *no verdict was reached*. A mode that fell over and a repository that is
non-compliant must not print the same word — the conflation this checker already guards
against inside its own breach message.

### (c) A mode that re-derives no DECLARATION is deliberately excluded

`--update-profile` and `--census` are not in the set. Neither can disagree with the registry:
the first measures this repository's history to *produce* a quantum, the second reports a
five-axis census. Including them would spend **4.4 s** of every commit on a number nobody
declared. The criterion is *can this mode contradict a declaration?*, not *is this mode useful?*

### (d) The set is printed with every exit code, never as a count

`delegated: 6 declaration re-derivation(s) … --classify=0 --axis-liveness=0 …`. A count would
let *"ran six, all green"* and *"ran six, read none of them"* print the same line, which is
`DOCTRINE_ENFORCEMENT.md` §9's vacuous pass arriving through the report rather than the
predicate.

## Consequences

- **The general test this record exists to install:** for every row of a class-subtraction
  table, ask **what runs the owner?** If the answer is a doctrine, the driver runs it. If it is
  a mode, a flag, or a procedure, the subtracting check runs it or the bullet is unenforced.
- **Cost, measured and stated:** six interpreter starts, **~4 s** against a **~28 s** driver
  (+14 %). It runs *after* the registry and compliance legs, so a tree the cheap legs already
  rejected never pays it.
- **Proved in both directions, live.** Four `negative_control.sh probe` runs: a seeded stale
  declaration makes both the check **and the driver** exit 1; the **same** mutation against the
  pre-leg checker is **silent**; a length-preserving innocuous prose edit is silent. So the leg
  is load-bearing and it — not something pre-existing — is what catches the class.
- **Honest limit on the measurement:** the 40-commit probe reads **landed** revisions, so a
  declaration drifted and repaired inside one commit is invisible to it. `-3.1`'s Verification
  records exactly such a `--partitions` event. **12 is a floor, not a total.**
- **Honest limit on the leg:** nothing asserts that `DELEGATED_MODES` matches the subtraction
  table it implements — the table's rows are authored prose naming doctrine bullets, and a
  coverage check over prose is what §9 measures as vacuous. An `ENUMERATION-PARITY` fence over
  the mode names alone is the candidate repair, and it is registered as `-3.61` rather than
  asserted here.
