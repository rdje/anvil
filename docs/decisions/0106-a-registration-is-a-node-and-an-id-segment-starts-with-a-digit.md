---
id: a-registration-is-a-node-and-an-id-segment-starts-with-a-digit
title: A tree registration IS a node — `<TREE>.0` is admitted as the reserved registration segment, every id segment must START WITH A DIGIT so a filename cannot pass as a work-unit id, and a task file declaring no node is non-compliant with a rule that predates this ruling
answers:
  - "what commit subject should a tree-registration commit use"
  - "is TREE.0 a legal task-tree node id"
  - "why does the ID Rules say positive integers if .0 nodes exist"
  - "may a task file declare zero nodes"
  - "why did MEMORY.md pass the commit-msg hook as a work-unit id"
  - "what is the grammar of a task-tree id segment"
  - "how is the authority_grandfathered set supposed to shrink"
  - "should the commit-msg hook accept a bare tree id"
date: 2026-08-27
status: accepted
tags: [task-trees, work-unit-id, doctrine-enforcement, commit-workflow, gate-quality, measurement, honest-limits]
evidence: "docs/tasks/WORK-UNIT-ID-DOMAIN-GAP.md (the tree, its measured three root causes, and `.1a`); scripts/live_doc_inventory.py `era_unresolvable` / `authority_residue` and `--authority` (the only mechanism that reads whether an id RESOLVES); .githooks/commit-msg (the shape gate whose segment class is the class-3 hole); docs/TASK_TREE.md ID Rules and Required Task File Sections; docs/live-doc-registry.json `class_limits.maintained_reference.authority_grandfathered` (17 commits, digest-held)"
reverify: "python3 scripts/reverify_0106.py; echo domain-exit=$?; python3 scripts/reverify_0106.py --self-test; echo self-test-exit=$?; python3 scripts/live_doc_inventory.py --authority; echo authority-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the --authority leg was unreachable until REVERIFY-EXECUTABILITY.6c5 -- but THE FIRST LEG NEVER RAN EITHER, which is the sharper defect. It was held as python3 -c inside ESCAPED DOUBLE QUOTES, correct only under a YAML unescape nothing in this repository performs, so a reader pasting the field got a bash syntax error at exit 2 and this record had never been re-derivable from its own card (REVERIFY-EXECUTABILITY.1's class; it is one of the two remaining --overlap BOTH fields, so this repairs .4's set as well as .6's). PROMOTED to scripts/reverify_0106.py on .6b's rule, because two raw regexes, an em-dash character class and nested single quotes do not fit legibly on a one-line double-quoted scalar. AND THE PINNED PAIR WAS A GIT TALLY OPEN AT HEAD: it said expect 691 / 690 and reads 742 / 741 on 2026-08-28, because both tallies count every commit since the hook era and so grow with the commit that writes them -- REVERIFY-EXECUTABILITY.0's own defect and 0114's rule. THE STABLE CLAIMS ARE PRINTED AS THEIR OWN LINES: delta 1, and the newly-rejected subject is the MEMORY.md filename. The producer FLOORS on an empty governed era, on the old grammar matching nothing, and on the two grammars being one pattern; --self-test is 12 constructed rows. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0106 — `WORK-UNIT-ID-DOMAIN-GAP.1a`: the registration is a node, and a segment starts with a digit

## Context

`WORK-UNIT-ID-DOMAIN-GAP` measured three ways a commit subject can pass `.githooks/commit-msg`
and then resolve against no declared `- ID:` node. Seventeen governed-era commits are pinned as
a historical fact in `docs/live-doc-registry.json`, and the tree's `.1` was registered with
**three directions and none chosen**. This record chooses, on the measurement rather than on
preference, and rules on the two classes the tree left as *"a smaller version of the same
silence"*.

**The live measurement, re-derived rather than quoted.** In the governed era there are **19**
`<TREE>.0` subjects. **Five of them resolve**, because **four** trees declare a `.0` node —
`CLAIM-PROSE-UNMEASURED`, `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`,
`NEGATIVE-CONTROL-MODE-FIDELITY`, `TASK-LEAF-COMMIT-SHADOW`. The practice converged on declaring
the node while the contract said nothing; the fourteen that do not resolve are the trees where
nobody thought to.

## Decision

### (a) `<TREE>.0` is a legal node id — the reserved segment for the registration event

Direction (a) of the three. The *ID Rules* gain one sentence: segment `0` is reserved for the
event that registers the tree, and a commit using it declares that node in the same commit.

**Why this and not the other two, argued from what each costs.**

* **(b) — relax the hook to accept a bare `<TREE>`** is *worse than the defect it fixes*. The
  shape gate's whole content is *"a subject starts with a dotted work-unit id"*; dropping the dot
  requirement makes `README — fix a typo` a passing subject. Class 3 exists because the pattern is
  too permissive, and (b) makes it more permissive. Refused on the widening, which is measurable:
  the surviving pattern would be `^[A-Z][A-Z0-9-]+\s+[—:-]`, and every capitalized first word in
  the repository's vocabulary satisfies it.
* **(c) — require the first leaf to be declared in the registration commit** changes no mechanism
  and is already true in the only sense that binds: since
  [`0089`](0089-a-class-subtraction-must-run-the-owner-it-names.md) made `--authority` a gate leg,
  a subject naming *any* id that does not resolve fails on the commit that mints it, whatever the
  shape. So (c) is not a competing mechanism — it is a workflow preference between two shapes that
  the gate treats identically. It loses on a different ground: the registration commit's own act is
  *registering the tree*, and naming it `.1` labels that act with the id of a leaf whose work has
  not started. `.0` names what happened.
* **(a) is what the practice already does**, and that is a reason *with* a caveat rather than a
  reason on its own — see the honest limits below.

### (b) An id segment must START WITH A DIGIT — the grammar, and the class-3 repair

The *ID Rules* said *"dot-separated positive integers"* while `.githooks/commit-msg` accepted
`(\.[0-9A-Za-z]+)+`. Neither described the ids this repository actually mints — `.1b.6`,
`.3b3c2`, `.66a`, `.4b2a` — and the gap is exactly the class-3 hole: `MEMORY.md` parses as tree
`MEMORY`, segment `md`.

The grammar is therefore stated as it is used: **a segment is a digit followed by zero or more
alphanumerics**, and `<TREE>` is uppercase letters, digits and hyphens. `md` is rejected because
it starts with a letter; `0` is admitted because §(a) reserves it.

**Swept over the whole governed era before it was written down: the tightened pattern accepts
690 subjects where the live one accepts 691, and the single subject it rejects is the class-3
defect itself.** One of one true positive, zero of six hundred and ninety cry-wolf. A
discriminator over prose that measures like that is rare enough here to be worth naming
([`0075`](0075-a-proximity-predicate-is-not-an-endpoint-binding.md) refused one that fired 3
times for 1 defect); this one is not over prose but over a **grammar**, which is why it can be
exact.

### (c) A task file declaring zero `- ID:` nodes is non-compliant — and the rule predates this record

`docs/TASK_TREE.md`'s *Required Task File Sections* has always required *"Task tree: all known
nodes, with status and short result intent."* A file with no `- ID:` line does not have that
section in any usable sense, and `docs/TASK_TREE_INDEX.md` reports it at **0 nodes**. So class 2
is not a new prohibition minted to make a check pass: it is an existing requirement that nothing
read.

The repair is **forward and additive** — declare the nodes the file's own commits already named —
never a forgiveness and never a rewrite. One live instance:
`docs/tasks/RESUME-POINTER-CONTRACT.md`. `WORK-UNIT-ID-DOMAIN-GAP.1b` owns it.

### (d) The pinned set shrinks by repair, and the pin's own stated reason is corrected

`authority_grandfathered`'s `reason` says *"Repairing them would mean rewriting history, which
decision `0031` forbids outright."* **That is false, and the same field already contains its own
correction** — *"a residue that later becomes resolvable fails too — asking for a re-pin rather
than leaving a forgiveness standing for nothing."* A node declared **today** makes a **landed**
subject resolve without touching one byte of history. The forward path was available the whole
time; nothing had taken it because `.0` was not a legal id, which §(a) now fixes.

Corrected additively per [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md): the
sentence stands where it landed, and this record is where the correction lives.

## Consequences

* A tree-registration commit has **one** shape: subject `<TREE>.0 — …`, with the `.0` node
  declared in the same commit. It is documented in `docs/TASK_TREE.md`'s *ID Rules* and in
  `docs/tasks/TEMPLATE.md`, which is where an author meets it at the moment of copying.
* The shape gate stops reading filenames as work-unit ids (`.1c`).
* The grandfathered set becomes repairable downward, which is what the tree's Goal asked for
  (`.1b`).

## Honest limits

* **Admitting `.0` edits the rules to match a practice.** That is the move
  [`0033`](0033-shadow-enumeration-classification.md)'s repair direction warns about —
  *fix the shadow to match the authoritative set, never the set to match the shadow.* It is
  legitimate here only because the practice is not a shadow of the rule: **the rule described a
  domain that could not contain the registration event at all**, so there was no authoritative
  set for the practice to have drifted from. The hook demanded a dot-segment; the grammar admitted
  only positive integers; a registration has no leaf. One of the two had to move, and the one that
  moves is the one that was under-specified.
* **Two landed ids sit outside the new grammar and stay there.**
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8-superseded-goal` and `VOLUME-DATA-LOCALITY.5-ORIG`
  carry descriptive tails. The *ID Rules* forbid renumbering, so a grammar check over declared
  nodes would need those two pinned by exact membership — which is why `.1c` gates the **commit
  subject** and not the node id. Stated rather than discovered: **1,075 of 1,077** declared ids
  match the grammar, and the two that do not are historical.
* **Nothing here reads whether a declared `.0` node describes an event that happened.** The gate
  proves the id resolves; that the node is honest is an author obligation, the same class
  `DOCTRINE_ENFORCEMENT.md` §6.1 calls a self-tick. The oracle leg is that the commit subject the
  node records is in `git log`, which a reader can check and no check does.
