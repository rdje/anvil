---
id: a-one-value-field-is-not-a-completion-journal
title: A field whose contract holds ONE value is not a completion journal — stop the accretion by writing the rule against the CONTRACT, never against the syntax the worst instance happens to use
answers:
  - "what does the Last updated field in a task tree hold"
  - "may I append a Previously entry to a task tree's Last updated field"
  - "how do I stop a one-value field from growing into a journal"
  - "how do I prove content is duplicate before changing the rule that produces it"
  - "why write a containment rule against the contract instead of the offending syntax"
  - "is a residue word that survives the widest corpus really unrecoverable"
  - "why is the Changelog exempt when the Last updated field is not"
  - "what is the exact-token bias in a recoverability residue figure"
date: 2026-08-13
status: accepted
tags: [containment, task-tree, measurement, registry, honest-limits, doctrine-enforcement]
evidence: scripts/last_updated_field_recoverability_probe.py (the five-layer residue measurement and its anatomy); scripts/task_part_pressure_probe.py (the ANATOMY leg — `## metadata` 161,776 B / 3.9 %, and the widest content line attributed to its section); docs/TASK_TREE.md (*Required Task File Sections* — the amended Metadata clause); docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md §(d) (which already attributed the 33,890 B line to a `- Last updated:` field); docs/decisions/0038-changes-md-position-repair-by-pointer.md and docs/decisions/0031-ssd-volume-exclusivity.md (a landed layer-B record is not retro-edited); docs/decisions/0042-task-tree-index-is-a-mixed-surface.md (the same defect one layer up, in the index row's frontier cell); MEMORY_ARCHITECTURE.md §12 (re-narrating git history into prose docs); COMMIT.md step 2 and docs/decisions/0053-changes-md-retirement.md (the evidence surface this field was restating)
reverify: "python3 scripts/last_updated_field_recoverability_probe.py   # expect a MONOTONE five-layer sweep 100.0 % -> ~22.6 % -> ~5.1 % -> ~4.2 % -> 0.0 %, and an ANATOMY of 0 identifier / 0 numeric at the tracked corpus. READ THE PROSE COUNT WITH ITS OBSERVER EFFECT, which is stated here in advance per 0055/0056 rather than left to falsify this record on its first re-run: the LICENSING reading, taken before this commit's own prose entered the tree, was 654 / 147 / 123 / ONE prose survivor -- the bare plural `magnitudes`, which occurs in exactly two places repo-wide and fails to be covered by the second ONLY because words() matches [a-z0-9_]+ so `pinned_magnitudes` in scripts/pinned_git_tally_census.py tokenizes WHOLE. Re-derive that with `python3 -c \"import sys; sys.path.insert(0,'scripts'); from changes_recoverability_probe import words; print(sorted(w for w in words(open('scripts/pinned_git_tally_census.py').read()) if 'magnitude' in w))\"`, which prints magnitude, magnitude_floor and pinned_magnitudes. POST-COMMIT THE SURVIVOR READS 0, because documenting it wrote the bare plural into the corpus -- the residue tracked the write-up, not the field, which is why the STABLE claims are the layer ORDERING, the zero identifier/numeric anatomy, and the `evidence` row near 22.6 %, never the last cell's exact integer. The sweep endpoints are the rung-R1 control (0047): `--corpus none` MUST report 100 % and a floor fails the run at exit 2 if it does not, so a probe stuck at either end is measuring nothing. Then: python3 scripts/task_part_pressure_probe.py   # expect `## metadata` FLAT rather than smaller across following slices, and the widest content line still 33,890 B at SEMANTIC-INTROSPECTION-EXPANSION:9 — a SHRINKING number here means something was deleted and is a failure of .16b3b, not a success."
---

# 0063 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3b: stopping an accretion in a one-value field

## Context

[`0061`](0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) §(d)
found, while repairing a misattributed registry claim, that `docs/tasks/`'s widest content
line — **33,890 B** — is not an `Acceptance:` line but a `- Last updated:` field in
`## Metadata`. `.16b3b` was registered on that finding as *"bound the growth no contract
asks for"*: `docs/TASK_TREE.md`'s *Required Task File Sections* asks Metadata for a **last
updated date**, and what 90 files carry in that cell is a completion journal. It is
[`MEMORY_ARCHITECTURE.md`](../../MEMORY_ARCHITECTURE.md) §12's *re-narrating git history
into prose docs*, one layer below where [`0042`](0042-task-tree-index-is-a-mixed-surface.md)
and `.10c2` already found and repaired the same defect in `docs/TASK_TREE.md`'s index rows.

The operation available is narrow and was fixed in advance: a landed field is layer B and
may not be deleted or rewritten ([`0038`](0038-changes-md-position-repair-by-pointer.md),
[`0031`](0031-ssd-volume-exclusivity.md)), so the only thing this leaf can change is what
the **next** commit writes. That is still an operation on information, and rule 5 of
[`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../../LIVE_DOCUMENT_SIZE_CONTAINMENT.md) still asks
for the duplicate to be **proved** before the rule producing it changes.

## Decision

### (a) The leaf's own premise was two facts glued into one, and the correction changes what the rule must say

`.16b3b`'s acceptance describes the subject as *"an append-only `Previously … Previously …`
chain that holds the collection's WIDEST CONTENT LINE at 33,890 B"*. Measured, that is two
different files:

- the **widest** field, 33,890 B, is `SEMANTIC-INTROSPECTION-EXPANSION`'s — and it contains
  **no `Previously` at all**. It is one dated entry that grew into a journal by `+` and `;`
  accretion inside a single parenthetical;
- the `Previously … Previously …` **chain** is this adoption tree's own field: 21,782 B
  over **27** links.

Only **2 of 90** fields carry a chain. Both shapes are the same defect wearing two
syntaxes, which is exactly why the distinction is load-bearing rather than pedantic: **a
rule written against the word `Previously` would have left the widest instance in the
collection untouched while reporting the class closed.** So the amended clause is written
against the *contract* — the field is a date, overwritten in place, never grown — and says
nothing about how a violation happens to be punctuated.

### (b) The prize is smaller than the acceptance implies, and the difference is a section the contract DOES ask for

The acceptance cites *"651,096 B, 16.3 percent of the aggregate"*. That figure is
`## Metadata` **plus `## Changelog`**, and the Changelog is contract-named — *"dated edits
to the tree itself"* — so it is not growth no contract asks for and is out of scope here.
The subject alone is **71,152 B across 90 fields, 1.7 %** of the 4,115,270 B collection,
of which **two files hold 78 %** and the median field is **77 B** and already compliant.

Stated because a leaf that quietly inherits a 16.3 % framing for a 1.7 % subject is
over-claiming, and because the ranking matters: this is a *shape* repair on a contract
being ignored, not a size repair. It repays nothing — `0061` (a) applies unchanged.

### (c) The duplicate is PROVED, and the one survivor is a tokenization artifact rather than a fact

`scripts/last_updated_field_recoverability_probe.py` normalizes each field to a content-word
set and subtracts every word available in its canonical sources, cumulatively over five
widening layers ordered by *where the contract says the content belongs*:

| Layer | Words left | Of total |
| --- | --- | --- |
| `none` | 2,880 | 100.0 % |
| `evidence` — the file's own `## Verification Log` + `## Commit Log` | 654 | 22.7 % |
| `own_tree` — the rest of the same file | 147 | 5.1 % |
| `git_log` — commit bodies matching the tree id | 123 | 4.3 % |
| `tracked` — every tracked file, subject excised | **1** | **0.0 %** |

The anatomy at the widest corpus is **0 identifier · 0 numeric · 1 prose**, and the leaf
required every non-prose survivor be hand-checked as a substring. There were none, so the
single prose survivor was checked instead: `magnitudes` appears in exactly two places in the
repository, this tree's own field and `scripts/pinned_git_tally_census.py` — and the second
one **does not count as coverage only because `words()` matches `[a-z0-9_]+`**, so
`pinned_magnitudes` tokenizes whole and the bare plural never matches. The singular
`magnitude` appears in ten files. **Effective residue: zero.** This is the exact-token bias
`TOOLBOX.md` records, live and measured rather than cited, and it is why a residue figure is
an **upper bound** on what would be lost.

**The table above is the LICENSING reading, taken before this commit's own prose entered the
corpus, and the difference is itself a caution worth keeping.** Re-run after this commit and
the last cell reads **0** rather than 1, with the other rows a word or two lower (651 / 146 /
122) — because *documenting* the survivor wrote the bare plural into a tracked file, and the
probe cannot tell a word recovered from the repository apart from a word the write-up just
put there. The residue tracked the write-up, not the field. So the durable claims are the
**layer ordering**, the **zero identifier/numeric anatomy**, and the `evidence` row near
22.6 % — never the last cell's exact integer, which is why the `reverify:` above says so
instead of pinning a number this record's own landing would falsify (`0051`'s failure mode
in a second guise).

The `evidence` row is the one that decides the operation: **77.3 % of this field's content is
already in the two sections `COMMIT.md` step 2 and [`0053`](0053-changes-md-retirement.md)
make the sole live-doc evidence surface.** The field was restating the evidence leg, not
holding it — so stopping the restatement costs no evidence, which is the objection
`.16b3b`'s acceptance demanded be argued rather than asserted.

### (d) The operation is additive by construction: the chain stops, it does not shrink

No landed byte moves. A future commit updates the **date token in place**; the field may not
**grow**. That predicate is chosen over *"write only a date"* because it is decidable and
because it permits the one edit the contract requires while forbidding every append. The
trailing chains stay where they are, frozen, and remain retrievable as ordinary layer-B
content.

**One wart is accepted rather than hidden.** A landed chain's head parenthetical describes
the commit that wrote it, so once the date above it is overwritten the two disagree: the
field will read a current date beside older narrative. That is the price of *"landed bytes
stay"*, and the alternative — relocating or trimming the chain — is the retro-edit `0038`
and `0031` forbid. It is tolerable because nothing reads that parenthetical for state: the
authoritative next step is `## Current Frontier`, which `MEMORY-ARCH` has gated as
single-valued and node-agreeing since `.26`. **This commit is the rule's own first
observance** — the field was left untouched, its date already being correct, which is the
rule executing rather than a step skipped.

Consequently the verification is forward-looking and its sign is specified in advance:
`## metadata` must read **flat, not smaller**, across the following slices, and the widest
content line must stay 33,890 B at `SEMANTIC-INTROSPECTION-EXPANSION:9`. A shrinking number
there means something was deleted and is a **failure** of this leaf.

### (e) The rule text is a pointer because the document that must carry it had 558 B of room

`docs/TASK_TREE.md` sits under a frozen 20,480 B ceiling that may not be raised. A first
draft of the clause — six lines stating the rule, the reason and the probe — cost **371 B**
and left **187 B**, less than a tenth of that file's own 2,273 B transaction quantum. That
is the state `.12a` had just repaired by rewriting 19 File cells specifically to reopen the
tree-registration path, so spending two thirds of the headroom it freed on prose would have
re-created the blocker one commit later. The clause was cut to a single sentence plus a link
to this record: **185 B**. The file lands at 20,096 B — **headroom 558 → 384 B**, the clause's 185 B offset by 11 B the same commit saves in the index row's frontier cell. The reasoning lives in layer C, which is
where it belonged anyway.

### (f) What this does NOT do, stated rather than left to be discovered

**There is no gate.** A prose rule is `DOCTRINE_ENFORCEMENT.md` §11's first anti-pattern,
and nothing here re-checks that a field stopped growing — the next author who appends a
`Previously` link gets a green commit. The check is buildable and cheap (compare each task
file's field length against `git show HEAD:` and fail on an increase; it is grandfathered by
construction, since landed bytes are the baseline and never a breach), but `.16b3b`'s
acceptance does not ask for one and a leaf that silently widens is the failure `.27` had to
back out of hours earlier. It is registered as **`.16b3d`** instead, because
[`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) makes *a defect is only
handled if a task-tree owns it* the standing rule for exactly this situation.

## Consequences

- `docs/TASK_TREE.md`'s Metadata clause now states the field's contract; every task file is
  bound by it from the next commit onward.
- `scripts/last_updated_field_recoverability_probe.py` is tracked, so the measurement that
  licensed the rule is re-runnable rather than a recollection (`.28`'s lesson).
- The 2 chained and 88 unchained landed fields are untouched and stay untouched.
- `.16b3d` owns the gate; until it lands, this rule is discovery (E1) only, with E1's
  measured ceiling — [`0047`](0047-negative-control-carrier-is-the-mutation.md) established
  that a helper cannot compel its own use.

**Transferable rule: write a containment rule against the CONTRACT the field has, never
against the syntax the worst instance happens to use — the widest violation in this
collection used a different syntax and would have escaped a rule aimed at the one that was
noticed first.**
