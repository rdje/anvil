---
id: a-portable-standards-local-instance-is-a-collection-and-the-neutral-body-is-proved-untouched
title: A portable standard's local instance is a collection wearing a section too — one record per registered doctrine under docs/doctrines/, the neutral body proved byte-identical, and the Tier-1 read budget at 67.4 %
answers:
  - "where does a registered doctrine's full description live"
  - "what is docs/doctrines/"
  - "how do I register a new doctrine in ANVIL"
  - "why does DOCTRINE_ENFORCEMENT.md section 10 link out"
  - "what holds the doctrine table against the doctrine records"
  - "why is the doctrine id not the link in section 10's table"
  - "did moving section 10 change the portable standard"
  - "why is docs/doctrines/ exempt from NO-BOOT-VOLUME-REFS"
date: 2026-08-20
status: accepted
tags: [live-document-containment, maintained-reference, collections, read-path, portable-standard, honest-limits, measurement]
evidence: "scripts/live_doc_inventory.py --census (the TIER-1 READ BUDGET and READ-PATH BREACHES legs), --partitions, --debt, --authority, --classify, --operations, --axis-liveness; scripts/part_depth_probe.py's COLLECTION legs re-run over section 10 with the member path read from the row's THIRD cell; scripts/check_enumeration_parity.sh pairs 1 and 12 with three negative-control probes; docs/live-doc-registry.json's new `doctrine-records` record and the re-pinned `doctrine-enforcement` transition debt; decisions 0098, 0099 §(g), 0100 (the shape this applies), 0083/0084 and 0100 §(f) (the pin), 0097 §(b) (an empty sample), 0033 (the shadow test), 0031 (the boot-volume exemption's authority)."
reverify: "bash scripts/check_enumeration_parity.sh; echo parity-exit=$?; bash scripts/negative_control.sh probe DOCTRINE_ENFORCEMENT.md 's{docs/doctrines/memory-arch\.md}{docs/doctrines/memory-arch-GONE.md}' fires bash scripts/check_enumeration_parity.sh; echo fires-exit=$?; bash scripts/negative_control.sh probe DOCTRINE_ENFORCEMENT.md 's{## 11\. Anti-patterns}{## 11.  Anti-patterns}' silent bash scripts/check_enumeration_parity.sh; echo silent-exit=$?; python3 scripts/live_doc_inventory.py --census; echo census-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so both probes and the census were unreachable until REVERIFY-EXECUTABILITY.6c5. ALL THREE ESCAPED PATTERNS ALSO CARRIED A DOUBLED BACKSLASH -- correct only under a YAML unescape nothing here performs -- so run as published they matched NOTHING and negative_control exited 9, THE EXPERIMENT DID NOT RUN. That is REVERIFY-EXECUTABILITY.9's class; single backslash now. Expect BOTH pairs DOCTRINE_ENFORCEMENT.md section 10 table <-> the DOCTRINES registry and section 10 <-> docs/doctrines/ at exact parity -- two pairs over one table, against two different authorities -- then PROBE OK twice, then a TIER-1 READ BUDGET line reading within with DOCTRINE_ENFORCEMENT.md ABSENT from READ-PATH BREACHES. THE BYTES AND THE ENTRY COUNT DRIFT: do NOT pin 26,025, 176,598 or 67.4 %. READ THE STABLE CLAIMS: the neutral body is byte-identical to what it was at 6c03f22 (11 sections, 18,970 B, sha256 20c953eaedc40af0ec1fa6f696d07e5069baff6f59518d561a514536fdd9d7c3); the 12 moved cells are word-identical (8,854 words, sha256 70afda092b1045831c4d19272601113f9b1989b456ecbdc21723e8cd6def4ee0); and both pairs hold in both directions. THIS RECORD IS FALSIFIED the day a doctrine record exists that section 10 does not link, or the day a section of the portable body differs from its bytes at that commit without a decision record saying why. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0101 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.65`: the local instance leaves, and the standard is proved untouched

## Context

[`0099`](0099-the-tier-1-read-budget-is-a-bound-nothing-summed-to.md) §(g) apportioned the
Tier-1 read-budget breach three ways. `-4.63b` took the first
([`0100`](0100-the-catalogue-members-leave-the-front-door-and-the-row-that-stays-is-the-index.md))
and brought the tier from **141.8 % to 88.6 %**. This is the second:
`DOCTRINE_ENFORCEMENT.md` is a **portable standard** whose section set answers to the
standard rather than to this repository — so deleting or merging its numbered sections is
inadmissible — and **§10 is ANVIL's own registry instance**, not the neutral body.

## Decision

### (a) The premise was re-confirmed and both figures had moved, by this tree's own hand

`-4.62` registered this leaf quoting **81,098 B** and **59,525 B / 73 %**. Measured at
execution: **81,753 B** and **60,126 B / 73.5 %**. The difference is `-4.63b`, which added
the pair-11 clause to §10's `ENUMERATION-PARITY` row — *the previous leaf grew the section
this leaf is about*. Stated rather than silently corrected, because it is the same fixpoint
`TOOLBOX.md` §10 states in advance and the reason a debt baseline is pinned at the resulting
tree.

### (b) §10 is a collection part by `0098`'s own two legs, and the predicate missed it for one reason

| Leg | Measured on §10 | `0098`'s line |
| --- | ---: | --- |
| **SHARE** — the part's bytes that are member rows | **98.4 %** (59,184 of 60,126) | a strict majority |
| **ADDRESSING** — how the repository cites it | **856 : 159 = 5.4×** by member | more lopsided decides |
| — members cited at least once | **12 of 12** | — |
| — rows whose named path resolves | **12 of 12**, 0 unresolved | derivable, not hand-kept |

`part_depth_probe.collection_parts()` reports §10 as prose, and **the reason is positional,
not substantive**: `ROW_MEMBER_RE` reads the member path out of the row's **first** cell,
and here the first cell is the doctrine **id** while the path is the **third**. The share is
the highest in the class. So this record applies `0098` rather than extending it, and the
predicate's blind spot is recorded rather than patched — widening it is
`-4.73`'s, because a widened predicate re-decides every part in the class and that is a
measurement, not a one-line change.

### (c) The row that stays keeps its FIRST cell byte-identical, and that is load-bearing

`ENUMERATION-PARITY` **pair 1** extracts the doctrine id from the row's first cell as a bare
`` `ID` `` token. Wrapping it in a link would make that extractor match nothing — the floor
would fire, loudly, but the repair would then be two extractors for one set. So the record
link lives at the **end of the `Proves` cell**, and **pair 12** reads it there.

**Two pairs now hold one table against two different authorities, and neither implies the
other**: pair 1 asks *which doctrines exist* (the driver's `DOCTRINES` array), pair 12 asks
*which records exist* (the filesystem). An id with a row but no record passes pair 1; a
record for an unregistered id passes nothing else at all.

### (d) The neutral body is proved BYTE-identical, and the members WORD-identical — two products, never summed

The doctrine's atomic-transition protocol asks for source and destination counts and digests,
and for overlapping products to be declared rather than forced into disjoint arithmetic. Here
they are two:

- **A — the portable standard.** Every `##` section except 10, compared against its bytes at
  `6c03f22`: **11 sections, 18,970 B, byte-identical**, sha256
  `20c953eaedc40af0ec1fa6f696d07e5069baff6f59518d561a514536fdd9d7c3`. That is the property
  that makes this a move rather than an edit to a standard ANVIL does not own alone.
- **B — the moved cells.** **12 members, 8,854 words, word-identical**, sha256
  `70afda092b1045831c4d19272601113f9b1989b456ecbdc21723e8cd6def4ee0`. Byte-identity is
  unavailable because the prose is re-wrapped at 92 columns — which takes the collection's
  widest content line to **110 B** against the 22,257 B one line §10 used to carry — and
  every link is rebased.

**The link comparison masks code spans, and finding out why is the sharpest thing the proof
did.** `BOOK-LINK-TARGETS`' row contains `` `[USER_GUIDE.md](../../USER_GUIDE.md#…)` `` as an
**example of a broken link**. A comparison that resolves every `](…)` against the containing
file's directory calls that a change, because the example's base is the file the example is
*about*. It is not one: the raw string is identical either side. Both probes are
negative-controlled — a one-character word change fires the proof, a doubled space does not.

### (e) What it measured

| | before | after |
| --- | ---: | ---: |
| `DOCTRINE_ENFORCEMENT.md` | 81,753 B | **26,025 B** |
| §10 | 60,126 B | **4,452 B** |
| its worst part, against a frozen **63,488 B** ceiling | §10, 59,525 B | **§9 `Honest limits`, 5,453 B** |
| its worst content line | 22,257 B | **441 B** |
| the Tier-1 read budget (`0049`, 262,144 B) | 88.6 % | **67.4 %** |
| read-path breaches | 3 | **2** |

**The worst part changed FILE, not just size** — `10. The live ANVIL instance` → `9. Honest
limits` — which is why `worst_part` is a name and not one of the monotonic baseline keys.
**The pin moved in this commit**, for the reason `0100` §(f) records: `--debt` leg (g) makes
the two-commit shape unlandable for a reduction larger than one quantum, and this one is
54,072 B against 3,319. Lines did not fall (64 either side) and keep their pin.

### (f) The `NO-BOOT-VOLUME-REFS` exemption FOLLOWS the content; it does not widen

`docs/doctrines/no-boot-volume-refs.md` and `docs/doctrines/evidence-citations.md` quote the
exact strings that check bans, because that is what those doctrines are *about*. Those 4
occurrences were inside the already-exempt `DOCTRINE_ENFORCEMENT.md` the day before. So the
allow-list entry is the same exemption arriving at the file the bytes now live in — measured,
not assumed: every occurrence flagged by the check was exempt before the move.

## Consequences

- **`docs/doctrines/` is a registered `maintained_reference` collection** with its own
  per-part block and transition debt: **8 of 12** records over the 2,048 B contract-derived
  target, **7 of 12** over 32 lines, **0 of 12** over the 384 B content line. Its quantum is
  **0 declared as empty** ([`0097`](0097-an-empty-sample-reaches-the-allowance-not-the-ceiling.md)
  §(b)). Remediation owner `-4.72`, the sibling of `-4.67` rather than a duplicate: a doctrine
  record is a **one**-section contract at 2,048 B where an instrument record is a **two**-section
  contract at 4,096, so the two targets differ for a contract reason.
- **`0099` §(g)'s apportionment is now two-thirds discharged.** The tier is at **67.4 %** of
  its budget and `DOCTRINE_ENFORCEMENT.md` has left the read-path breach set. What remains of
  §(g) is `docs/tasks/` — `-4.64`'s — and the per-file half of `TOOLBOX.md`, `-4.69`'s.
- **`-4.22`'s subject moved with the bytes and its locator is repaired, not its claim.** The
  superseded token-read-ceiling quote it owns is now
  `docs/doctrines/memory-arch.md`; the second instance it names is now
  `docs/toolbox/part-depth-probe.md`. Both are pointer repairs under
  [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md) §(a).
- **Honest limit — the collection's front door is a section of a PORTABLE file, and that is a
  coupling this record does not resolve.** An adopting project copying
  `DOCTRINE_ENFORCEMENT.md` gets §10's prose describing a `docs/doctrines/` it does not have.
  §10 has always been ANVIL-specific and the standard has always said so, so the coupling is
  not new — but it is now a coupling to a *directory* rather than to a table, which is a
  larger thing to strip. Registered as `-4.74` rather than left to be discovered by whoever
  adopts next.
- **Honest limit — `index_depth` is 1 here where `docs/toolbox/` declares 1 too**, and both
  are below the class target of 2 rather than at it. That is the front door being a table
  whose rows link members directly; it is reported, not celebrated, because a shallower index
  is only better while the row stays bounded.

## What this decision does NOT license

1. **It does not license changing a word of the portable body.** §§0–9 and 11 are proved
   byte-identical, and that proof is the reverify's first leg.
2. **It does not license wrapping the doctrine id in the record link.** Pair 1 reads it as a
   bare token; §(c) is why the link is at the other end of the row.
3. **It does not license widening `ROW_MEMBER_RE`.** §(b)'s finding is registered as `-4.73`,
   because the predicate decides the whole class and changing it is a measurement.
4. **It does not license raising or re-deriving any ceiling.** Nothing here moves one; only
   the debt baseline fell, and only on the two axes that fell.
