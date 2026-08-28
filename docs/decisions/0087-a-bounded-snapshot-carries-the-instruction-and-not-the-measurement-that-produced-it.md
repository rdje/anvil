---
id: a-bounded-snapshot-carries-the-instruction-and-not-the-measurement-that-produced-it
title: A `bounded_snapshot` carries the instruction and the pointer, never the measurement that produced the instruction — "no embedded chronology" is a content class, not a style note, and it selects dated figures, incident narratives and notes about past edits to the file itself
answers:
  - "what may a bounded_snapshot contain and what must leave it"
  - "what does no embedded chronology mean in the containment doctrine"
  - "may I put a measured figure in SESSION_BOOTSTRAP.md"
  - "how do I decide what leaves a Tier-1 mandatory read"
  - "is removing content from a bounded snapshot a retro-edit"
  - "why is a section that argues for its own presence still reducible"
  - "how do I answer a section that says why it lives in this file"
  - "why did SESSION_BOOTSTRAP.md publish a superseded Tier-1 byte total"
  - "is a low word-residue enough to license removing prose"
  - "can an edit script introduce an invisible character into a tracked file"
date: 2026-08-18
status: accepted
tags: [live-document-containment, bounded-snapshot, session-bootstrap, chronology, layer-a, editorial-rule]
reverify: "mkdir -p .cache/scratch; echo owner-directive-dates=$(grep -cE '20[0-9]{2}-[0-9]{2}-[0-9]{2}' SESSION_BOOTSTRAP.md); echo dates-exit=$?; grep -nE 'measured|[0-9]{1,3},[0-9]{3} B|[0-9]+ of [0-9]+|[0-9]+\.[0-9] ?%' SESSION_BOOTSTRAP.md > .cache/scratch/0087-figures.txt; echo figure-shaped-lines=$(wc -l < .cache/scratch/0087-figures.txt); cat .cache/scratch/0087-figures.txt; python3 scripts/readme_section_residue_probe.py --subject SESSION_BOOTSTRAP.md > .cache/scratch/0087-residue.txt; echo residue-exit=$?; awk '/^RESIDUE/{f=1;next} f&&NF>=7&&$NF ~ /^[0-9]+$/{n++; if($NF+0>m)m=$NF+0} END{print "blocks=" n " max-tracked-residue=" m}' .cache/scratch/0087-residue.txt; rm -f .cache/scratch/0087-figures.txt .cache/scratch/0087-residue.txt   # EVERY LEG IS BEFORE THIS COMMENT. owner-directive-dates=3 and every one is an OWNER DIRECTIVE date, which 0041 requires — provenance cited by owner + date. figure-shaped-lines is printed WITH ITS LINES because the claim is about what they ARE, not how many: no published figure survives, only citations naming the record that holds one. max-tracked-residue stays at or near 0 across every block, which is what makes the removal a pointer repair and not a deletion. DATED OBSERVATIONS per 0114, read 2026-08-29: 3, 4 lines, 11 blocks at max 2. REPAIRED at REVERIFY-EXECUTABILITY.9: the percentage alternative doubled its backslash inside '...', where the shell does no escape processing, so that branch matched a literal backslash and could never fire — MEASURED on a constructed positive, where the corrected branch returns 1 and the published one 0. The count did not move, because the `measured` alternative beside it matched anyway: a dead branch inside a live alternation, which is the quietest form of this class. All three legs also sat behind bare arrows in the COMMAND region, and their unquoted parens are what made bash refuse the line."
evidence: LIVE_DOCUMENT_SIZE_CONTAINMENT.md lifecycle table, `bounded_snapshot` row ("Overwrite semantics, no embedded chronology, line/byte limits"); docs/live-doc-registry.json surface `session-bootstrap` (lifecycle bounded_snapshot; the debt record re-pinned by this leaf); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md leaf `-3.8b` (the measured before/after); docs/tasks/BOOTSTRAP-READ-CONTRACT.md node `.4` (Verification field: holds the collision narrative verbatim, and the 120,178 -> 121,931 B supersession); docs/decisions/0054 §(d) (the `0 of 10` scratch census and its table); docs/decisions/0049 (every Tier-1/Tier-2/Tier-3 figure the file used to publish). Measured 2026-08-18 at HEAD 853ba4d + this commit.
---

# 0087 - A bounded snapshot carries the instruction, not the measurement that produced it

- Date: 2026-08-18
- Status: accepted
- Tree: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8b`
- Provenance: derived from `LIVE_DOCUMENT_SIZE_CONTAINMENT.md`'s own lifecycle table
  (owner-adopted `2026-08-08`, decision
  [`0052`](0052-live-document-size-containment-adoption.md)). No new owner directive.

## Context

`SESSION_BOOTSTRAP.md` is classified `bounded_snapshot` and had been at its **warning**
milestone on lines and bytes for a week, with `-3.8b` registered to decide *what leaves a
Tier-1 mandatory read*. Its acceptance made the bar explicit: **argued, not measured into**,
and it named two sections that argue in their own words for living in this file rather than
in a decision record — so a leaf that routes either "must answer that argument rather than
not notice it."

Two measurements framed the problem and neither answered it.

- The rule-5 duplicate probe (`readme_section_residue_probe.py --subject SESSION_BOOTSTRAP.md`)
  reads **~0 distinct words surviving** against the tracked corpus for all eleven blocks, and
  **0 of 14 linked targets** have no other tracked custodian. Nothing here is unique *as
  vocabulary* and no route depends on it. **That licenses nothing**, and the probe says so in
  its own footer: `-2.27` read 0.0 % residue over a table that still held its ORDER. A read
  protocol's value is *sequence and selection*, which is a property of no word.
- Size alone selects nothing either. Choosing by byte count is the bulk normalization this
  repository has already measured and refused.

## Decision

**The lifecycle class already names the content that must leave, and it is not a size rule.**
`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`'s lifecycle table gives `bounded_snapshot` the containment
requirement *"Overwrite semantics, **no embedded chronology**, line/byte limits, and a
stale-state check where derivable."* Read as a content class rather than as a style note,
*embedded chronology* selects exactly three things:

1. **a dated measurement** — a figure with a date, published in the snapshot;
2. **an incident narrative** — what went wrong once, and to whom;
3. **a note about a past edit to the file itself** — what a previous commit moved and why.

Each is layer-B or layer-C content, each already cites the record that holds it, and each
was proved held there before it was removed. What stays is the **instruction**, the
**pointer**, and any **ruling** that binds a future author.

`MEMORY.md`, the other `bounded_snapshot`, has had this rule applied since
`MEMORY_ARCHITECTURE.md` §6 (*"No history — that's git (D) and the task-tree logs (B)"*).
`SESSION_BOOTSTRAP.md` is in the same class and had never had it applied.

### (a) A section that argues for its own presence argues for its INSTRUCTION, and the arguments are self-limiting

This is the half `-3.8b`'s acceptance demanded an answer to, and the answer is in the two
sections' own words rather than against them.

| Section | What it argues, verbatim | What that licenses |
| --- | --- | --- |
| the settled-adjudication clause | *"the repository cannot reconcile them by changing them — only by **pointing**, from the surface a session reads at the moment it forms its read plan. This one."* | the **ruling sentence** must be here. It says nothing about the collision narrative, which its own next sentence attributes to `BOOTSTRAP-READ-CONTRACT.4` |
| the scratch-path section | *"What is new here is only the **default path**, in the surface you are reading now."* | the **path** must be here — in the section's own words, and nothing else. Its honest claim is likewise about the path: *"a session that reads this finds an on-volume default where it used to find nothing"* |

Neither argument reaches its own provenance. `BOOTSTRAP-READ-CONTRACT.4`'s Acceptance field
is sharper still: it specifies the mandated block as **three** components — the disagreement
is expected and adjudicated, disclose which tiers rather than ask whether, and why the
reconciliation is by pointing — and the measured instance is not among them.

**So the rule survives the strongest case against it, and that is why it is recorded rather
than applied silently.**

### (b) Removing chronology from a bounded snapshot is not the retro-edit `0038`/`0031` forbid

Those records protect **append-only** layers — landed task-file history, `DEVELOPMENT_NOTES.md`,
archived evidence. A `bounded_snapshot` is the opposite lifecycle by declaration: *overwrite
semantics*. Removing chronology from it is the class's own containment requirement being met,
not history being rewritten — and every removed run stays retrievable from the record it cited
and from `git log`.

### (c) A dated figure in a mandatory read goes stale where nothing looks

`SESSION_BOOTSTRAP.md` published its own Tier-1 cost as **120,178 B / 45.8 %** of the derived
budget. `BOOTSTRAP-READ-CONTRACT.4` **superseded that number to 121,931 B / 46.5 % in the very
commit that added the block sitting three sections above it** — and recorded, in its own
Verification field, that its first draft had been wrong in both terms for the same reason:
*"A number carried forward from a record is as stale as the record."* The stale figure then
rode in a Tier-1 mandatory read, re-injected verbatim on every compaction, for as long as the
block that superseded it. Nothing in the repository could see it: no registered doctrine reads
a claim published in prose (`DOCTRINE_ENFORCEMENT.md` §9's last honest limit).

**A figure published in a bounded snapshot has no owner, no reverify, and no gate.** The same
figure in a decision record has all three. That is an independent reason for the rule, and it
is about correctness rather than size.

### Amendment `2026-08-18` (`-3.54`) — one incidental in §(c) is wrong, and the duration is now measured

Added on an owner challenge that sent all four of this record's parent findings back through
`CLAIM_VERIFICATION.md`'s legs. §(c)'s sentence is **left exactly as written**
([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md): the pointer is repaired
additively, the claim is not rewritten) and corrected here:

- **"the block sitting three sections above it" is wrong — it is ONE section above.** Re-derived
  at `853ba4d`: the block heading is line 32, the figure line 58, and exactly one heading
  (`## Tier 1`, line 55) lies between them. The error is incidental — it changes no part of the
  argument, since the load-bearing fact is that **one commit** both superseded the figure and left
  it standing — but a wrong locator in a decision record is a wrong locator.
- **What §(c) asserted without measuring, now measured:** the superseded figure stood **161 commits
  across 10 days** (`80d5930`, `2026-08-08` → `0f00f9a`, `2026-08-18`). The record previously said
  only *"for as long as the block that superseded it"*, which is true and unquantified.
- **The rest of §(c) reproduces exactly:** `git show 853ba4d:SESSION_BOOTSTRAP.md` carries
  `120,178 B` / `45.8 %`; `BOOTSTRAP-READ-CONTRACT.4` records `120,178 -> 121,931` and
  `46.5 %, up from 45.8 %`; commit `80d5930` is **+23/−0** on that file and the figure is present
  both before and after it.

**And the honest note this amendment owes about itself:** the sibling finding published in the same
breath as §(c) — that correcting the surface's transaction quantum would *discharge* its transition
debt — **was false**, caught by the same challenge and recorded at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.54`. It is named here because a reader of this record
will meet that claim in the registry note and in `-3.52`, and because it failed the way this record's
own §(c) warns about: a figure computed rather than a function called.

## Consequences

- **Measured, on the surface this record was derived from:** `SESSION_BOOTSTRAP.md` goes
  **211 → 189 lines**, **15,256 → 12,944 B (−15.2 %)**, widest line **489 → 479 B**, across 14
  substitutions each asserted to have matched exactly once. Every instruction, every pointer
  and every ruling is unchanged; the three remaining dates are all **owner-directive** dates,
  which `0041` requires.
- **The reduction does not reach `ok` and that is reported rather than closed over.** The
  surface is still **1,416 B / 17 lines** above its warning milestone, so the transition debt
  is **re-pinned downward** (13,843 → 12,944 B, the doctrine's ratchet) rather than retired,
  and keeps a live owner. The operation is *exhausted*, not *stopped early*: after it, no
  published figure and no narrative remains to remove, and going further would remove
  instruction.
- **This is a class rule, not a fact about one file.** It binds every `bounded_snapshot` in the
  registry. The other members are `MEMORY.md` (already compliant by `MEMORY_ARCHITECTURE.md`
  §6), `README.md`, `docs/coverage-baseline.md` and the six harness bootstrap pointers.
  Applying it to them is each surface's own leaf, not this record's.
- **A near-miss worth carrying:** the edit script that performed the removal introduced a
  **U+200B zero-width space** into the file, invisible in every diff view, caught only by an
  ad-hoc non-ASCII scan run afterwards. A tree-wide census then found **2 further tracked
  sites** (one a deliberate normalizer-table entry, one in landed layer-B prose) and **none of
  the twelve registered doctrines reads for invisible characters**. Owned at
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.53`; the class is stated here because the
  mechanism that introduces it is *"an author automating a bulk prose edit"*, which is exactly
  what this record's rule asks authors to do.

## What this decision does NOT license

1. **It is not a licence to shorten prose.** A lift or a removal moves or drops a *classified
   run*; compressing wording is a different operation with a different acceptance
   (`-3.8a` drew the same line).
2. **It does not make a low word-residue sufficient.** The residue is an upper bound and is
   blind to order and selection; the class is what selects, and the residue only proves the
   removal loses nothing from the repository.
3. **It does not authorize touching a target, milestone or ceiling.** `.17`,
   [`0036`](0036-readme-landing-page-restoration.md) §(c) and
   [`0040`](0040-overflow-destination-classification-and-the-unmeasured-axis.md) §(c) stand;
   this record moves content, never a number.
4. **It does not reach an append-only layer.** `rolling_ledger`, `archive_terminal`,
   `frozen_legacy` and landed layer-B records are outside it by construction.
