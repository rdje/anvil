---
id: a-discovery-stub-that-enumerates-becomes-a-read-contract
title: A harness bootstrap pointer must ROUTE, never enumerate — the moment it names files with an imperative it is a second mandatory-read contract, read BEFORE the real one and maintained by nobody
answers:
  - "what should a harness bootstrap file like CLAUDE.md or AGENTS.md contain"
  - "why do the harness bootstrap pointers and SESSION_BOOTSTRAP.md name different files"
  - "may I add a file to the list in CLAUDE.md"
  - "should the bootstrap pointer tell the agent what to read"
  - "why does AGENTS.md not list the docs to read"
  - "how do I keep six harness pointer files from drifting"
  - "what is the second read contract in this repository"
  - "where is the one read contract for a session"
date: 2026-08-28
status: current
tags: [bootstrap, session-recovery, doctrine-enforcement, shadow-enumeration, read-path, workflow]
evidence: "DOCTRINE_ENFORCEMENT.md §8 Group C (the amended instruction and the paragraph recording why); docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md §(c) and its 2026-08-28 discharge block (the measurement, and the three figures that had moved before the repair); docs/tasks/BOOTSTRAP-READ-CONTRACT.md `.3` (the repair, its body-parity proof and its four negative-control rows); scripts/check_memory_architecture.sh (the assertion that fixes the two destinations a pointer may not drop)"
reverify: "python3 -c 'P=["AGENTS.md","CLAUDE.md","GEMINI.md",".cursorrules",".windsurfrules",".github/copilot-instructions.md"]; t=[open(p).read() for p in P]; assert all("Start at" in x for x in t), "FLOOR: a pointer lost its body anchor"; b=[x.split("Start at",1)[1] for x in t]; print("bodies-identical", len(set(b))==1); print("pointers-still-mandating-a-reading-list", sum("take no reading list" not in x for x in b), "of", len(P))'; echo pointers-exit=$?   # AMENDED 2026-08-29 by REVERIFY-EXECUTABILITY.4b, replacing this field outright on the 0030 precedent and non-silently per 0056. WHAT WAS BROKEN: the published text opened the program with a BACKSLASH-ESCAPED QUOTE after -c, which is only a delimiter if something applies YAML double-quoted-scalar unescaping first — and NOTHING in this repository does, so a reader pasting it got a bash syntax error at the first parenthesis and the command never ran. The program is unchanged; only its quoting is, single quotes outside and double quotes inside, and the one printed line is split in two so a reader is not parsing a pipe character out of it. EVERY LEG IS BEFORE THIS COMMENT, because a reverify: is ONE LINE and a shell comment runs to end of line. THE FLOOR IS THE POINT OF THE ASSERT AND MUST NOT BE REMOVED: if a pointer ever loses its Start at anchor the comparison silently compares whole files instead of bodies, so the leg refuses rather than reporting a comfortable True. THE STABLE CLAIMS, which are what an annotation is for (0114): the six bodies are IDENTICAL, and the count of pointers still mandating a reading list is ZERO — that second one is BOOTSTRAP-READ-CONTRACT.3's residue and it is the number that must not move off 0. The denominator 6 moves only if a harness is added or dropped, which is a reviewed edit. DATED OBSERVATION, never an expectation: on 2026-08-29 this reads bodies-identical True and 0 of 6."
---

A harness bootstrap file (`CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, `.cursorrules`,
`.windsurfrules`, `.github/copilot-instructions.md`) is a **discovery stub**: it names the
entrypoint pair — `README.md` + `MEMORY_ARCHITECTURE.md` — and the project's **one read
contract**, `SESSION_BOOTSTRAP.md`, and stops. It must **not** name a set of documents to
read. Three properties make that the rule rather than a preference:

- **A stub is one verb away from a mandate.** `Read A, B, C` is a read contract, however
  short. ANVIL's six bodies grew a seven-item one and nobody decided to; it accreted a file
  at a time.
- **It is read BEFORE the contract it competes with**, so on a disagreement the stub wins and
  the maintained contract loses. `SESSION_BOOTSTRAP.md` is tiered and scoped to the change in
  hand; a flat list in a stub is neither, and no mechanism holds the two in parity.
- **Six identical bodies propagate the mandate to every harness at once**, and the
  identical-body contract that makes them consistent is exactly what makes a mistake
  six-fold.

**Two destinations are load-bearing and the rest are not.**
`scripts/check_memory_architecture.sh` asserts every pointer names `README.md` **and**
`MEMORY_ARCHITECTURE.md`, so those cannot be dropped. Anything beyond them survives through
the entrypoint — prove that destination by destination before removing it
(`MEMORY_ARCHITECTURE.md` §6), which is what turns a deletion into a repair rather than a
loss.

**Editing them is one write, never six.** Build the body once and regenerate all six files
from it, then re-prove the bodies byte-identical; six hand-edits is precisely how the set
silently forks. See [[a-clean-residual-only-covers-its-own-universe]] for why the set is
`AGENTS.md`-through-`.windsurfrules` and not `*.md` — two of the six carry no extension.

Full account: `DOCTRINE_ENFORCEMENT.md` §8 Group C, and
`docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md` §(c) for the measurement.
The rule this repair applied is `0033`'s R1 — remove the duplicate, do not maintain it.
