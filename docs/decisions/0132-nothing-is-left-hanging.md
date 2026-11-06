---
id: nothing-is-left-hanging
title: Nothing is left hanging — a finding gets a leaf when it is found, and an idea stays alive in a tree until it is adopted or declined
answers:
  - "what happens to an issue noticed during other work"
  - "may a record say not done without naming an owner"
  - "does a repair to a closed leaf need its own leaf"
  - "where do feature ideas go"
  - "what does the proposed status mean for a leaf"
  - "does owning an item mean doing it now"
date: 2026-11-06
status: accepted
tags: [decision, owner-directive, task-tree, findings, proposals, honest-limits]
evidence: docs/tasks/NOTHING-LEFT-HANGING.md (the measured scale of the class); docs/tasks/TRUST-HARDENING.md; docs/tasks/CAPABILITY-PROPOSALS.md; docs/tasks/MCP-COMPLETENESS.md; docs/tasks/AGENT-APP-INTEGRATION.md; docs/tasks/SIGNOFF-AUTOMATION-EXPANSION.md (.4e, whose leaf states it was registered after its code)
reverify: "python3 scripts/frontier_integrity.py; for t in NOTHING-LEFT-HANGING TRUST-HARDENING CAPABILITY-PROPOSALS MCP-COMPLETENESS AGENT-APP-INTEGRATION; do test -f docs/tasks/$t.md && echo present=$t; done   # EVERY LEG IS BEFORE THIS COMMENT. Expect frontier-integrity ok and five present lines. This proves the trees exist. Whether every item in the records has an owner is NOTHING-LEFT-HANGING's census, and this field does not stand in for it."
---

# 0132 — Nothing is left hanging

- Date: `2026-11-06`
- Status: accepted
- Owning tree: `NOTHING-LEFT-HANGING`
- Extends: the repository's rule that no change happens without an owning leaf

## Context

The owner, across one exchange: *"Every cases need to be handled properly and not left hanging."*
*"We need to be proactive here. Identify issue, task-tree owning them in order to address them later."*
*"task-trees are there for you to track anything worth working on. do not lose anything, any idea,
issues, task-tree own them to keep alive until you address them in a sota, signoff and production-grade
way, be serious and thorough!"*

This was not abstract. In the same session I had planned to register `SIGNOFF-AUTOMATION-EXPANSION.4e`
after writing its fix, because correcting a closed leaf felt like continuing it. A `NOT DONE` clause in
a Verification field had no owner. An off-volume temp directory, a default ruling and a 62-day tool
outage sat in prose or in my head.

## Decision

**A finding gets a leaf when it is found, before any code.** That includes a repair to a leaf already
`done`, a side finding from another check, and a question raised in a summary.

**A sentence announcing unfinished work names an owner or gives a reason.** *"Not done"*, *"untouched"*
and *"residue"* are the usual tells. A stated residue with its reason is handled. A bare one is not.

**An idea gets a leaf with status `proposed`.** That status already means captured and not accepted. It
keeps the idea alive and promises nothing. Each states the experiment that would decide it.

**Owning is not doing.** A leaf can wait. The order stays as `0041` §(i) set it, product before
governance. An audit that finds product defects counts as product work, and the gate that stops new
items hanging counts as governance.

**Outward-facing steps stay with the owner.** Filing upstream, listing in a directory and running a
public service get a leaf, and do not happen without the owner's word.

## Rejected alternatives

- **One backlog file.** A flat list has no status vocabulary, no frontier and nothing the integrity
  checks can read, so it would hang in its own way.
- **A leaf for every hit in the records.** About 1,700 loose matches would bury real items. The census
  comes first, and many items resolve by pointing at work already landed.
- **Register only what has been verified.** That loses exactly the half-formed findings this directive
  is about. A leaf can say what is unconfirmed, and several of these do.

## Consequences

- Five trees are created: `NOTHING-LEFT-HANGING`, `TRUST-HARDENING`, `CAPABILITY-PROPOSALS`,
  `MCP-COMPLETENESS` and `AGENT-APP-INTEGRATION`.
- `CAPABILITY-BREADTH-EXPANSION.6` walks the whole construct space, as the owner asked.
- Existing trees gain owners for what was in prose: Xor's bound, the temp directory, the default ruling.

## Honest limits

- **This registers work and fixes nothing by itself.** On the day it landed, every item it names is still
  open except the corrected record.
- **Nothing enforces it yet.** It is a rule I can break again until `NOTHING-LEFT-HANGING.3` lands, and I
  broke its nearest ancestor on the day it was written.
- **The keyword checks behind *absent* can miss a differently worded record.** Each affected leaf starts
  by confirming the absence.
