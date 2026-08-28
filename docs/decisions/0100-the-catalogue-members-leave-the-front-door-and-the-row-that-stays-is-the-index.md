---
id: the-catalogue-members-leave-the-front-door-and-the-row-that-stays-is-the-index
title: The catalogue's members leave the front door and the row that stays IS the index — one record per instrument under docs/toolbox/, a bounded row per member in TOOLBOX.md, and the Tier-1 read budget back inside itself in one act
answers:
  - "where does an ANVIL instrument's full description live"
  - "why is TOOLBOX.md a front door rather than the whole catalogue"
  - "what is docs/toolbox/"
  - "how do I add a new instrument to the toolbox"
  - "which TOOLBOX.md sections keep their full rows and why"
  - "what holds TOOLBOX.md's catalogue rows against the member records"
  - "may a transition-debt pin move in the same commit as the reduction that earned it"
  - "did the catalogue move change any words"
  - "is the Tier-1 read budget still over"
date: 2026-08-20
status: accepted
tags: [live-document-containment, maintained-reference, collections, read-path, front-door, honest-limits, measurement]
evidence: "scripts/live_doc_inventory.py --census (the TIER-1 READ BUDGET leg), --partitions, --debt, --authority, --classify, --operations, --axis-liveness; scripts/part_depth_probe.py's COLLECTION leg (the six parts this ruling reaches, derived not chosen); scripts/check_enumeration_parity.sh pair 11 with its two negative-control probes; docs/live-doc-registry.json's new `toolbox-members` record and the re-pinned `toolbox` transition debt; decisions 0098 (the part is bounded at the member), 0099 §(g) (the members leave the file), 0083/0084 (which quantity a debt baseline ratchets), 0097 (b) (an empty sample declares itself), 0068 and 0036 §(c) (a bound is never fitted to what exists), 0033 (the shadow test applied to the front-door row)."
reverify: "bash scripts/check_enumeration_parity.sh; echo parity-exit=$?; bash scripts/negative_control.sh probe TOOLBOX.md 's{docs/toolbox/part-depth-probe\.md}{docs/toolbox/part-depth-probe-GONE.md}' fires bash scripts/check_enumeration_parity.sh; echo fires-exit=$?; bash scripts/negative_control.sh probe TOOLBOX.md 's{ANVIL Toolbox}{ANVIL Toolbox }' silent bash scripts/check_enumeration_parity.sh; echo silent-exit=$?; python3 scripts/live_doc_inventory.py --census; echo census-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so both probes and the census were unreachable until REVERIFY-EXECUTABILITY.6c5. BOTH PROBES ALSO CARRIED A DOUBLED BACKSLASH -- correct only under a YAML unescape nothing in this repository performs -- so run as published they matched NOTHING and negative_control exited 9, SUBSTITUTION MATCHED NOTHING, THE EXPERIMENT DID NOT RUN. That is REVERIFY-EXECUTABILITY.9's class, and the loud refusal was already there, sitting behind a comment where nothing could reach it. Single backslash now. Expect parity ok, PROBE OK twice, and a TIER-1 READ BUDGET line reading within with TOOLBOX.md still listed as a READ-PATH BREACH -- the breach narrows and does not close. THE COUNTS DRIFT AND ARE DATED OBSERVATIONS (0114): this field pinned 82 catalogue entries and the pair reads 98 on 2026-08-28, because every new instrument moves it; do NOT pin 78,225, 232,194 or 88.6 % either. READ THE STABLE CLAIMS: the tier is inside its budget; the member set and the row set are equal in BOTH directions; the per-part ceiling is 138,240 and was not touched. THIS RECORD IS FALSIFIED the day a member record exists that no catalogue row links, or the day TOOLBOX.md's worst part exceeds that ceiling. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0100 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.63b`: the members leave, and the row that stays is the index

## Context

[`0098`](0098-a-part-whose-contract-is-one-row-per-member-is-bounded-at-the-member.md) ruled
that `TOOLBOX.md`'s instrument catalogue is a **collection wearing a section**, bounded per
member rather than by a frozen per-part total, and deliberately did **not** say where the
members live. [`0099`](0099-the-tier-1-read-budget-is-a-bound-nothing-summed-to.md) §(g) said
it: **they leave the file** — `TOOLBOX.md` was **83.4 %** of a Tier-1 read budget measured at
**141.8 %** of itself, and a mandatory-in-full read cannot carry a 136 KB member list whose
growth law is one row per instrument.

This record is the **execution**. It mints no ruling those two did not already make; what it
adds is where the members went, what the surviving row is, and four things the act measured
that neither predecessor could know in advance.

## Decision

### (a) One record per instrument under `docs/toolbox/`; the row that stays is the index entry

A member's record is `docs/toolbox/<slug>.md` — the instrument as its title, a pointer back
to its catalogue section, `## What it pinpoints` and `## Output`. The catalogue row keeps
**the instrument (linked to its record), a one-line summary, and the invocation**, in that
order, and nothing else.

**No cell is written twice, and that is the constraint that fixed the column set.** The
`Pinpoints` and `Output` cells — **128,904 B** and **26,150 B** of the **165,641 B** the six
parts' rows held — are the record's and appear nowhere else. `Invocation` is the front
door's and appears nowhere else. A second copy of either would be
[`0033`](0033-shadow-enumeration-classification.md)'s shadow: derivable, growth-coupled and
silent. The one-line summary is a **prefix of the member's own opening**, cut at a sentence,
clause or bold-run boundary — derived from the text that moved, never composed about it.

### (b) The member set is DERIVED, not chosen, and the refusals are the evidence it is a rule

`0098` §(e) fixed which parts are collections by measurement
(`part_depth_probe.collection_parts()`), and this act reaches **exactly those six** —
sections **5, 6, 7, 9, 10 and 11**. Sections **4** and **8** keep their full rows because
the same predicate refuses them, at **33.7 %** and on an unresolvable member row; sections
**1–3** were never candidates. A rule that only ever descends is a fit wearing a derivation,
and this one declines on five of eleven sections.

Inside those six, a member is a row whose instrument names a **tracked repository file** —
**82 rows**. That is `0098`'s own resolution leg widened by exactly one shape: `ROW_MEMBER_RE`
requires the path to close its code span, so it counts **72** and misses ten rows that name a
tracked file with a **mode suffix** (`… --debt`, `… --allow-move`). The suffix is the
instrument, not a parse failure. The **one** row of a collection part that is not a member —
`--max-rss-mb` / `--ram-abort-pct` — is a product CLI flag naming no repository file, and it
stays inline with its `Output` folded into its cell.

### (c) What it measured, against a ceiling this act did not touch

| | before | after |
| --- | ---: | ---: |
| `TOOLBOX.md` | 218,571 B | **78,225 B** |
| its worst part (§10), against a frozen **138,240 B** ceiling | 137,157 B | **36,011 B** |
| its worst content line, against a **384 B** health target | 12,237 B | **2,469 B** |
| the Tier-1 read budget (`0049`, 262,144 B) | 141.8 % — **over** | **88.6 % — within** |

**`0099`'s set breach is discharged by this one act**, which is more than its own
apportionment claimed: §(g) split the repair three ways and this is one of the three.
`DOCTRINE_ENFORCEMENT.md` is now the tier's largest member at 31.2 %, which is `-4.65`'s.

### (d) The move is word-identical, and that is proved rather than asserted

The moved prose is re-wrapped at 92 columns — which is what takes the widest content line in
the collection to **101 B**, against the 12,237 B one line the catalogue used to carry — and
every link is rebased two levels down. So byte-identity is not available and **word-identity
is the honest promise**: both sides normalized to a single whitespace run, the member's link
targets mapped back through the inverse rebase, compared per member. **82 members, 23,909
words, identical**, at normalized SHA-256 `caba1e81aa2c2c854d15d78678efa4d9337188f922957d91c4f4f44e008141f1`.
The proof is negative-controlled in both directions: a one-character word change fires it, a
doubled space does not.

### (e) NO ROW BUDGET IS MINTED, and `0098` explicitly left the door open for one

`0098`'s consequences say *"whether 384 B is the right budget for a four-column catalogue row
is that leaf's to derive"*. **It is not derived, and the refusal is the answer.** 384 B is
the class's reviewed content line, read from `README.md`'s landed `.4b1` record; a bespoke
number for this surface's rows would be fitted to the rows that exist, which
[`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) and
[`0036`](0036-readme-landing-page-restoration.md) §(c) both refuse. Measured against the
unchanged constant: **77 of 82** rows are inside it, median **289 B**, worst **510 B**. The
five over it are over because their *invocation* is long, not their summary.

### (f) The pin moved in the SAME commit, which is not `0084` §(a)'s shape, and the GATE is why

[`0084`](0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md) §(a)
states a **two-commit** shape as a rule — *"the reduction lands and is measured against the
standing pin; the pin moves afterwards"* — on the ground that *"nothing is lost by doing it
now"*. **That ground does not survive a reduction larger than one transaction quantum.**
`live_doc_inventory._debt_row`'s stale-headroom leg fails a surface measuring
`actual + quantum < baseline`, and it has done since `.5a` (`2026-08-11`), which **predates
`0084` by six days**. `0084`'s own instance was **755 B** against a **1,810 B** quantum and
never reached that leg; this one is **98,687 B** against **3,376**. So the two-commit shape is
not merely unattractive here — the commit performing the reduction **cannot land** while its
pin stands.

The evidence `0084` §(a) ground 4 protects — the drift measured against the standing pin —
is preserved where the record can hold it: in the owning leaf's Verification Log and in §(c)
above. **The class question stays where it already lives**: `-4.36` owns *"which shape binds,
and where the answer is written"* and had recorded two divergences; this is a **third, on a
new ground** — the first where a gate, rather than an author, refuses the shape.

### (g) Completeness is a LITERAL table of contents, not a generated index

The doctrine names three proofs and `0099` §(g) pointed at
[`0080`](0080-a-monotone-front-door-sheds-its-lookup-set-first.md)'s **generated** one. The
literal one is adopted instead, on the same `feedback_full_factorization` test `0080` §(e)
applied: a generator would have to read the summary and the invocation from the member files
to emit the rows, which puts both cells in two places and re-creates the duplicate §(a)
removed. The rows are authored, they *are* the table of contents, and
`ENUMERATION-PARITY` **pair 11** holds them against `git ls-files docs/toolbox` at exact
parity in **both** directions — a member with no row and a row naming a departed member both
fail the commit, proved by probe rather than by reading.

## Consequences

- **`docs/toolbox/` is a registered `maintained_reference` collection** with its own
  per-part block and its own transition debt: **7 of 82** members over the 4,096 B
  contract-derived target, **4 of 82** over 58 lines, **0 of 82** over the 384 B content
  line. Its quantum is **0 declared as empty**
  ([`0097`](0097-an-empty-sample-reaches-the-allowance-not-the-ceiling.md) §(b)) — the
  collection is created by the commit that pins it — so its ceiling's only headroom is the
  KiB rounding's 1,017 B. Remediation owner `-4.59`, which already owns this class of target
  question at frontier position 54.
- **The read-path breach narrows 2.8× and does NOT close.** `TOOLBOX.md` is **78,225 B**
  against an estimated **60,609 B** truncation ceiling, so `--census` still lists it. That is
  stated as the act's limit rather than rounded off: what closed is the **set** breach
  `0099` §(a) is about, not the per-file one, and `0099`'s own honest limit already says the
  estimate is not conservative for every read path.
- **`index_entries` is 83 over 82 members, and the record says why.** `index_shape()` counts
  every index-entry-shaped line of the front door, and one wrapped prose line of §10 is
  exactly one markdown link. Recorded rather than repaired: re-wrapping a line to make a
  measurement tidier is fitting the tree to the number.
- **One pre-existing broken link is repaired by the move rather than by an edit.** A row
  carried `](../../USER_GUIDE.md)`, which from a repository-root file resolves *outside the
  repository*. The member record lives two levels down, so the same string now resolves. The
  string did not change; the file it lives in did.
- **`TOOLBOX.md`'s per-part ceiling is untouched at 138,240 B** and its `ceiling_basis` stays
  frozen at the `-4.3b3c2` reading. Only the debt **baseline** moved, and only downwards, on
  the two axes that fell: bytes and max content line. **Lines did not fall** — the worst part
  measures 311 against a pinned 310 — so that axis keeps its pin, because a baseline may
  never rise ([`0083`](0083-a-debt-baseline-ratchets-the-declaration-not-the-measurement.md)).

## What this decision does NOT license

1. **It does not license raising, re-deriving or unfreezing any ceiling.** Nothing here moves
   one. The relief came from paying the debt, which is the only move `-4.63b`'s acceptance
   admitted.
2. **It does not license dropping a catalogue row.** Every one of the 82 members still has a
   row, and pair 11 makes losing one a failing commit rather than a quiet omission — which is
   also why this act does not touch `-4.50`'s question, whether the *universe* of instruments
   is fully catalogued.
3. **It does not license moving sections 1–4 or 8.** The predicate refuses them, and moving
   them anyway would make the descent a preference rather than a rule.
4. **It does not license reading the same-commit re-pin as `0084` §(a) being wrong.** It is
   narrow to a reduction under one quantum, and `-4.36` owns the narrowing.
