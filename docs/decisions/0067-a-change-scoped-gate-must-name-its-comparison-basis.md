---
id: a-change-scoped-gate-must-name-its-comparison-basis
title: A gate that asserts a property of a CHANGE must name its comparison basis — and *the worktree against HEAD*, the obvious choice, is identically empty at the one enforcement layer that cannot be bypassed
answers:
  - "how do I gate a property of a change rather than a property of the tree"
  - "should a pre-commit check read the worktree, the index, or git diff --cached"
  - "why does my change-scoped check pass vacuously in CI"
  - "is a task tree's Last updated field's growth gated, or still only prose"
  - "may I append a Previously link to a task tree's Last updated field"
  - "how do I write a one-sided size assertion without firing on compliance"
  - "what does a task file's Last updated field cost across the collection"
date: 2026-08-14
status: accepted
evidence: scripts/part_change_gate.py (the harness, the assertion, the 18-row rung-R1 control, and `--replay` / `--census`); scripts/check_memory_architecture.sh (the host — a fourth assertion, not a twelfth doctrine); docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md §(b)/(c) (the binding this leaf executes, and the harness `UNGATED-PRACTICE-AUDIT.10` attaches to); docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md §(a)/(d)/(f) (the contract, the additive operation, and the gap named as `.16b3d`); docs/TASK_TREE.md *Required Task File Sections* (the amended Metadata clause this gate mechanizes); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (rung R1); TOOLBOX.md §6 (exit-code discrimination, and the saturated-instrument trap); DOCTRINE_ENFORCEMENT.md §9 (the *delete the subject* probe, and the E4 blindness this basis ruling routes around)
reverify: "python3 scripts/part_change_gate.py --self-test; echo selftest-exit=$?; python3 scripts/part_change_gate.py --census; echo census-exit=$?; python3 scripts/part_change_gate.py --replay; echo replay-exit=$?; python3 scripts/part_change_gate.py --replay --since 16b3ab5; echo window-exit=$?; bash scripts/check_doctrines.sh; echo registry-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 through 5 were unreachable until REVERIFY-EXECUTABILITY.6c3. LEG 1: S0 asserts the REAL repository silent BEFORE any row runs, S4 fires on accretion that contains no Previously at all, S5 fires on a SECOND field line, S6 is SILENT on a shrink, and F2/F3 are the two anti-vacuity floors at exit 2. LEG 2 expects the two frozen chains still at 33,890 B and 21,782 B -- a SMALLER number is a retro-edit and a failure per 0063 (d) -- and DIFFERENTIAL-SIMULATION reported as MULTI-LINE; the part and byte totals are dated observations per 0114 and grow. LEG 3: READ THE RATE, NOT THE COUNT. The denominator was added by the 2026-08-14 amendment below, after its absence let this record own Consequences section read an EMPTY window as a clean one; the growth figures are HISTORY and cannot move, while the shrink count can only rise if someone retro-edits, which 0038/0031 forbid. LEG 4 carries that amendment and expects the instrument to REFUSE the reading with EXPOSURE TO THE PREDICATE IS ZERO; if it ever reports a nonzero at-risk count the window has finally been exercised and the amendment claim that E1 has not been tested can be revisited on evidence. LEG 5 RUNS THE REGISTRY AND PRINTS EVERY DOCTRINE ID; READ THE IDS, NOT THE COUNT. The stable claim is that no registered id carries THIS subject, which would falsify 0065 rather than implement it. THE COUNT IS A DATED OBSERVATION AND IT HAS ALREADY MOVED (0114): 11 when this record landed, 12 on 2026-08-28 because CI-GATE-HEALTH.7 registered WORKFLOW-PARSE, whose subject is whether a tracked workflow file PARSES and is not this one. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0067 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3: gating a property of a change

## Context

[`0063`](0063-a-one-value-field-is-not-a-completion-journal.md) established that a task
file's `- Last updated:` field holds a **date, overwritten in place and never grown**, and
§(f) then stated its own gap in full: *"There is no gate… the next author who appends a
`Previously` link gets a green commit."* It registered `.16b3d` rather than widening itself.
[`0065`](0065-a-shared-host-is-not-a-shared-leaf.md) §(b) bound the resulting leaf — adopted
as `-2.3` — to run **inside `MEMORY-ARCH`**, to mint **no twelfth doctrine**, and to run
*before* `UNGATED-PRACTICE-AUDIT.10`, because the per-part change harness is its by-product.

Every doctrine already registered here asserts a property of **the tree**: `README-GROWTH`
weighs a file, `BOOK-LINK-TARGETS` resolves a link, `WORKFLOW-PARSE` parses a document. This
is the repository's first assertion about a **change** — and that difference turns out to
carry a failure mode none of the others can have.

## Decision

### (a) The premise was re-confirmed first, and corrected in three particulars

The adopted acceptance requires it — *"every predecessor leaf that ran its own acceptance's
first measurement step falsified something"* — and this is the fourth in a row to do so:

1. **A third syntax exists, and it defeats the predicate as specified.** `.16b3d` says to
   compare *"the byte length of its `- Last updated:` line"*. `docs/tasks/DIFFERENTIAL-SIMULATION.md`
   carries **two** such lines, so the singular is undefined there — and a per-line predicate
   is escapable by appending a **new line** instead of growing an existing one. The two
   syntaxes `0063` knew were `+`/`;` accretion inside one parenthetical (the widest field,
   33,890 B, with no `Previously` in it) and the `Previously …` chain (2 of 92 fields).
   **This is `0063` §(a)'s own rule arriving one turn later:** *write against the CONTRACT,
   never against the syntax the worst instance happens to use.* §(a) applied it to a word;
   the same reasoning applies to a **line**, so the subject is the field **region** — the sum
   over every `- Last updated:` line in the part.

2. **The assertion must be ONE-SIDED, and that is measured rather than assumed.** History
   holds **66 shrink events across 27 parts, −4,511 B**, and reading them shows what they
   are: the contract's own *overwrite in place* producing a shorter value (`0882141` replaces
   a 135 B field with a 127 B one). A two-sided predicate would fire on **compliance** —
   which is how a gate earns being argued with instead of obeyed. `0063` §(d)'s *"a shrinking
   number is a failure"* is a claim about the **aggregate** `## metadata` figure, where a
   shrink means something was deleted; it does not transfer to one part's field.

3. **The census is 92 field lines over 91 parts, 72,716 B, median 77 B** — not the 90 fields
   the acceptance quotes, which moved with two rollovers and was already off by two when
   written. Nothing in the predicate depends on it.

### (b) THE COMPARISON BASIS IS THE RULING, and the obvious choice is the vacuous one

`.16b3d` demanded the trap be answered rather than discovered: *"it must decide what it reads
at pre-commit (the worktree, the index, or `git diff --cached`) and say which, since the three
differ on a partially-staged commit."* Answered, and the second half is the load-bearing one:

| Basis | before | after | When |
| --- | --- | --- | --- |
| `staged` | `HEAD` | the **INDEX** | the index differs from HEAD |
| `tip` | `HEAD~1` | `HEAD` | the index matches HEAD |
| `none` | — | — | no `HEAD~1` and a clean index; every part exempt |

**The index, never the worktree**, because the index is what lands: an unstaged growth is not
in the commit, so failing on it would block a commit for a change it does not contain. Proved
both directions live — a staged growth fails the host at exit 1, the *same* growth left
unstaged is silent.

**The `tip` fallback is not a convenience; it is what stops the check reading green forever at
E4.** After the commit — which is every CI checkout and every clean tree — worktree, index and
HEAD are one object, so *worktree vs HEAD* is **identically empty for every part** and the
check would pass vacuously precisely at the un-bypassable layer. That is
`DOCTRINE_ENFORCEMENT.md` §9's vacuity failure meeting
[`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md)'s blindness: the layer
that cannot be bypassed is also the layer nothing in the repository can read, so nobody would
have found out. Comparing HEAD against HEAD~1 there asks the same question about the same
change, one commit later.

**Generalised, because this is the transferable half:** a tree-scoped check has one possible
basis and cannot get it wrong. A change-scoped check has three, they **coincide after the
commit**, and the coincidence is silent — so such a check must name its basis and must carry a
post-commit basis, or its CI leg proves nothing.

### (c) Two exemptions, one of them deliberately refused

A **new part** is exempt: it has no `before` blob, and a gate that fired there would fail the
commit that registers a tree — `.16b3d`'s second named trap.

A part that exists in `before` and carries **no field** is **not** exempt, and the refusal is
argued rather than defaulted: that class is measured empty (91 of 91 parts carry one),
reaching it requires the retro-edit [`0038`](0038-changes-md-position-repair-by-pointer.md) /
[`0031`](0031-ssd-volume-exclusivity.md) already forbid, and exempting it would open a
two-commit laundering path — delete the field, then re-grow from zero.

### (d) Grandfathered by construction — which is why there is no pinned set

The baseline is **read from git per part**, so whatever landed is legal by definition and the
two frozen chains can never be a breach. `EVIDENCE-CITATIONS` §1 needs a pinned count and
membership SHA-256 because its grandfathered set is a *historical claim* that could otherwise
grow; here the set is not stored anywhere, so there is nothing to pin and nothing to drift.
The gate also **defends its own baseline**: earning headroom by shrinking a landed field would
be a retro-edit, and while this leg is silent on it (§(a)2), the shrink is visible in
`--replay` and in `--census` against the numbers `0063`'s `reverify` pins.

### (e) The harness is separated from the assertion, executing `0065` §(c)

`resolve_basis()`, `pairs_between()` and `part_pairs()` answer *"what did this change do to
this part?"* for **any** predicate; `last_updated_growth()` is one predicate over that pair.
`UNGATED-PRACTICE-AUDIT.10` attaches its own leg — whether crossing a declared rollover
trigger should fail, and the exemption for the commit that performs the rollover — and does
not rebuild the harness. That split is the whole reason `0065` ordered these two leaves rather
than merging them.

### (f) The control is rung R1 throughout, and its two floors are the §9 probe

18 rows, every carrier a constructed pair or an injected parameter held in memory, so there is
no substitution to mis-type and `negative_control.sh`'s `exit 9` — *the experiment did not
run* — cannot occur ([`0047`](0047-negative-control-carrier-is-the-mutation.md)). Each row
declares an **exit code** and the observed code is discriminated against it: `0` silent, `1`
fired, `2` instrument, anything else the check being broken (`TOOLBOX.md` §6, where conflating
a crash with a verdict cost another control four unearned PASSes). Row **S0** asserts the real
repository silent *before* any row runs, against §7's saturated-instrument trap.

The rows that matter are not the ones that fire on the defect that was noticed first:

- **S4** fires on `+`/`;` accretion containing **no `Previously` anywhere** — the syntax the
  widest field in the collection actually uses, and the one a rule aimed at the other would
  have missed while reporting the class closed.
- **S5** fires on a **second field line**, where a per-line predicate is silent (§(a)1).
- **S6** stays silent on a shrink, and **S8** stays silent on a part that grows 4 KB
  *elsewhere* — the subject is the field, not the file.
- **F2** is `DOCTRINE_ENFORCEMENT.md` §9's *delete the subject*: a universe where no part
  carries the field **floors at exit 2** instead of reading clean. **F3** floors a basis whose
  own diff is empty — the exact path a worktree-vs-HEAD comparison would take at CI, refused
  by name rather than tolerated.

## Consequences

- `0063` §(f)'s gap is closed: the prose rule now fails a commit. The class it closes is
  **248 growth events over 44 parts, +72,360 B**, re-derivable with `--replay`.
- **The rule had in fact been observed on discovery alone** — the last growth event is the
  commit *immediately before* the one that landed the prose rule, and every commit since is
  clean. That is E1 working, with E1's measured ceiling: `0047` established a helper cannot
  compel its own use, so observance is not evidence and the leg exists anyway.
- The registry stays at **11 doctrines**. A twelfth carrying this subject falsifies `0065`.
- `UNGATED-PRACTICE-AUDIT.10` is unblocked on its only dependency and inherits a tested
  harness; what remains is genuinely its own, which was `0065`'s point.

**Honest limits, stated rather than left to be discovered:**

- **The `tip` basis reads the TIP commit only.** A growth in an earlier commit of a
  multi-commit push is caught by that commit's own pre-commit run; if the hook was bypassed it
  is not re-examined. Narrowing that needs a range, and a range needs a remote ref a check may
  not depend on (§4(3): deterministic, network-free). On a merge commit `HEAD~1` is the first
  parent, so the basis widens to the whole merged branch — wider than one commit, never
  narrower, so it cannot hide a growth.
- **This freezes the two long chains; it does not repair them.** `0063` §(d) accepted that
  wart deliberately, and a repair would be the retro-edit `0038`/`0031` forbid.
- **The host wiring has no permanent control.** The 18 rows exercise `check()`; that
  `check_memory_architecture.sh` branches on its exit code was proved live, once, in both
  directions. This matches the `.26` frontier-integrity leg, which is wired the same way and
  controlled the same way.

**Transferable rule: a check that asserts a property of a CHANGE must name its comparison
basis and carry a post-commit one — the three candidate bases coincide the moment the commit
lands, so the obvious choice is silently vacuous at exactly the layer that cannot be
bypassed.**

---

## Amendment, `2026-08-14` (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.24`)

**Additive, per [`0038`](0038-changes-md-position-repair-by-pointer.md) /
[`0031`](0031-ssd-volume-exclusivity.md) — not one byte above is rewritten**, the same
treatment [`0064`](0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(f) used.

### The Consequences bullet claiming E1 had been working does not hold

It reads: *"the last growth event is the commit immediately before the one that landed the
prose rule, and every commit since is clean. That is E1 working."* Every clause of that is
literally true and the inference is **wrong**, because the window had **no exposure**.

Re-measured with this record's own instrument (`--replay --since 16b3ab5`): **7 commits, 9
part-touches, 2 field edits — both bare `YYYY-MM-DD` token swaps.** A date token is fixed
width, so those two edits are byte-neutral **by construction** and could not have violated a
growth predicate however they were written. **At-risk rewrites in the window: zero.** The
window was not clean; it was **empty**, and reading an empty window as a pass is
`DOCTRINE_ENFORCEMENT.md` §9's vacuous pass — committed **inside the record that cites §9**,
about a gate built to avoid one.

### The root cause was the instrument, which is why the repair is there and not here

`--replay` printed **248 growth events** and no population, so *"clean since X"* had nothing
to be divided by and was unfalsifiable by construction. It now reports the denominator it had
always walked past:

| | over all history | since `16b3ab5` |
| --- | --- | --- |
| part-touches | 587 | 9 |
| field edits (**exposure**) | 332 | 2 |
| — date-only (contract-prescribed, byte-neutral) | 13 | 2 |
| — equal-length rewrites (byte-neutral) | 5 | 0 |
| — **at-risk rewrites** | **314** | **0** |
| growth events | **248 — 79.0 % of at-risk** | 0 (vacuous) |

An all-neutral window now prints `EXPOSURE TO THE PREDICATE IS ZERO … a clean result here is
VACUOUS` instead of a clean bill, so the reading that produced this amendment cannot be taken
again silently. `--since` was added for the same reason the basis ruling exists: §(b)'s
*"every commit since"* was published as **five** and was **seven** before the slice ended,
because writing the sentence added two — [`0051`](0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)'s
stale-on-arrival failure arriving in prose rather than in a field.

### What replaces the withdrawn claim — and it is stronger

The justification for this leg was never the observance; it is the **rate**. **Four times in
five (248 of 314), an author who rewrote that field's narrative grew it.** The corrected
reading of the post-rule window is not *"E1 was working"* but *"E1 has not been tested"* —
which leaves `0047`'s ceiling exactly where §(f) put it, and removes a supporting claim the
record did not need and had not earned.

**Transferable rule added by this amendment: publish a rate, never a count — a numerator with
no population lets its own author read an empty window as a clean one.**
