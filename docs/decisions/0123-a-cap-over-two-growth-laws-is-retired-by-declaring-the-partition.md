---
id: a-cap-over-two-growth-laws-is-retired-by-declaring-the-partition
title: A cap over two growth laws is retired by declaring the PARTITION, not by moving the number — and where the class cannot express the old cap, the honest aggregate is `unmet`
answers:
  - "why does docs/TASK_TREE.md have no whole-file byte cap any more"
  - "how do I bound a document whose halves grow for different reasons"
  - "why is docs/TASK_TREE.md partitioned_canonical instead of bounded_snapshot"
  - "what bounds docs/TASK_TREE.md now that its fixed_aggregate ceiling is gone"
  - "why are docs/TASK_TREE.md's file_count and aggregate unmet"
  - "how many more task trees can be opened before the index section breaches"
  - "what does 0060's floor require of a per-part limit"
  - "how do I reclassify a live surface without silently deleting a control"
  - "why did control_warning_milestone.py's M1 row change"
  - "when is a debt-sized ceiling honest rather than a fitted one"
date: 2026-08-30
status: accepted
tags: [live-docs, containment, task-tree, registry, owner-directive, growth-law, honest-limits, rejected-alternatives, control-surface]
evidence: "docs/live-doc-registry.json -> the `task-tree-index` record (its `reclassification` block carries the retired whole-file numbers verbatim, and `limits.per_part.part_growth_law` carries 0060's floor); scripts/reverify_0123.py (the derivation and its six-row falsification suite); scripts/live_doc_inventory.py `partitions_report()` / `_derive_part_target()` / `part_state()` / `DEBT_BASELINE_KEYS` (the class arithmetic and the per-part debt dimension); scripts/control_warning_milestone.py row `M1` (the control this reclassification would have shrunk in silence); docs/TASK_TREE_README.md `## Adapting docs/TASK_TREE.md` (the portable contract's 14 kept sections); docs/decisions/0069-a-standard-and-a-view-under-one-cap.md (the mixture, and the decompose-by-growth-law rule this executes); docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md (the floor, and the checker-mode-migration trap); docs/decisions/0083-a-debt-baseline-ratchets-the-declaration-not-the-measurement.md (the ratchet that forbids the raise); docs/decisions/0091-a-part-is-bounded-at-the-depth-its-own-structure-already-has.md and docs/decisions/0093-a-part-is-the-unit-the-surfaces-own-readers-already-cite-it-by.md (the part unit); docs/decisions/0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md (the cap this leaf does not loosen); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.md (`.67` this ruling, `.68` the gap it leaves, `.41` the debt it re-points)"
reverify: "python3 scripts/reverify_0123.py; echo leg-exit=$?; python3 scripts/reverify_0123.py --self-test; echo selftest-exit=$?; python3 scripts/live_doc_inventory.py --partitions; echo partitions-exit=$?; python3 scripts/live_doc_inventory.py --debt; echo debt-exit=$?; python3 scripts/control_warning_milestone.py; echo control-exit=$?; python3 scripts/check_live_doc_containment.py; echo containment-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, which is the defect REVERIFY-EXECUTABILITY.6a measured on 0069 and .6c5 on 0104. THE PROGRAM IS A TRACKED SCRIPT rather than inline Python, for that record's reason -- no quoting of a heredoc or an escaped double quote survives a one-line YAML scalar (.1's finding). EXPECT: leg-exit 0 with the ruling's load-bearing claim HOLDS and the debt flag EARNED; selftest-exit 0 with 6 of 6, of which S5 FALSIFIES the load-bearing claim on a constructed one-section contract so HOLDS is a measurement and not a constant; then partitions, debt, control and containment all 0. DATED OBSERVATIONS, never expectations (0114), all measured 2026-08-30 on the resulting tree of the commit that landed this record: 17 parts, 2 over target, worst part `Active Task Trees` 7,273 B, per-part ceiling 10,240 B, 14 kept sections, 28,672 B smallest honest aggregate against a retired 20,480 B ceiling, 2,967 B = 7 further rows of headroom. THE STABLE CLAIMS ARE THE TWO VERDICTS AND THE DIRECTION -- the byte counts move every time a tree opens or closes."
---

# 0123 — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.67`: the cap the class cannot express

- Date: `2026-08-30`
- Status: accepted
- Owning tree: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.67`
- Executes: [`0069`](0069-a-standard-and-a-view-under-one-cap.md) §(a)'s transferable rule,
  on the axis [`-2.27`](../tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md) did not reach

## Context

**Owner ruling, `2026-08-30`.** `docs/TASK_TREE.md` measured **20,445 B** against a
**20,480 B** inclusive ceiling — **35 bytes**, less than one 235 B index row. The whole-file
verdict was published as *"the next tree that opens breaches it"*, and the owner rejected the
framing rather than the number:

> a cap justified by readability is not justified here. `docs/TASK_TREE.md` is **28.7 %** of
> the measured **71,227 B** token read ceiling and **7.8 %** of the 262,144 B byte ceiling.
> `ROADMAP.md`, at 109,487 B and **5.4×** larger, is compliant — because its limits are
> declared **per part**. The difference is a declaration, not anything a reader experiences.

That is [`0069`](0069-a-standard-and-a-view-under-one-cap.md) §(a) arriving a second time on
the same surface. `0069` measured the mixture — a **normative standard**, invariant of how
many task trees exist, sharing one byte cap with a **view that grows one row per open tree** —
and its transferable rule is *"decompose the file by GROWTH LAW before reaching for a bigger
number, a rollover, or a trim."* `-2.27` executed the **cell** half of that repair and left
the **declaration** untouched: the surface stayed `bounded_snapshot` / `fixed_aggregate`, one
number over two growth laws. Ten days later the number bound again, and **86 %** of the
overage (2,743 of 3,171 B) was rule-section prose while every row complied at a mean 235 B.
**One aggregate cannot name which half moved.**

## Decision

### (a) The class is `partitioned_canonical`, and the partition is the document's own

`bounded_snapshot` was the wrong class from the start: it requires *no embedded chronology*
and an **overwrite** bound, and this file is neither overwritten nor chronological. It is
unique maintained workflow prose in stable semantic sections — `partitioned_canonical`'s own
sentence, *"finite or contract-bounded canonical material whose full content remains directly
browsable."*

The part unit is **not chosen**. [`0091`](0091-a-part-is-bounded-at-the-depth-its-own-structure-already-has.md)
(the depth the structure already has) and [`0093`](0093-a-part-is-the-unit-the-surfaces-own-readers-already-cite-it-by.md)
(the unit its readers already cite) both select the **17 top-level sections**, and readers do
cite them by name — `ANVIL Adoption Scope`, `Node Rules`, `PNT Selection Rules` resolve across
this repository. The per-part target is then the class's reviewed constant and nothing else:
1 × 26 lines, 26 × 65 = 1,690 B to the nearest KiB = **2,048 B**, widest content line **384 B**
— the same three numbers eleven other level-2 singletons already carry.

**An earlier two-part proposal — rule sections versus the table — was this author's first idea
and is refused by those two records.** It is a unit nothing addresses, invented so that one
number would come out. Recorded because the next author will have the same idea.

### (b) The whole-file numbers are RETIRED — and the class *cannot* express them, which is why the aggregate is `unmet`

The deliverable was *"the whole-file `fixed_aggregate` numbers **gone** rather than raised —
raising them is the one repair [`0083`](0083-a-debt-baseline-ratchets-the-declaration-not-the-measurement.md)'s
ratchet forbids."* The obvious execution is a **derived** aggregate, which on this class is
arithmetic rather than judgement: `file_count × per_part`. Run it and it settles itself:

| input | value | source |
| --- | ---: | --- |
| sections the portable contract says to **keep** | **14** | `docs/TASK_TREE_README.md` §*Adapting `docs/TASK_TREE.md`* |
| per-part byte target | **2,048** | the class's reviewed constant, above |
| ⇒ smallest honest derived aggregate **target** | **28,672** | arithmetic |
| the whole-file ceiling being retired | **20,480** | the record's own `reclassification` block |

**Every derived aggregate ceiling this class can mint sits above the number `0083` forbids
raising** — the target alone is already 8,192 B over it, and a ceiling must exceed its target.
So *"gone rather than raised"* is satisfiable **only** by `unmet`, and the record says so with
the arithmetic in the declaration rather than as an assertion. `file_count` is `unmet` on the
doctrine's own rule — *a member count is bounded by the operation that **removes** members* —
and no operation removes a section from this file; the one concrete candidate is `0069` §(b)'s
**decided and unexecuted** separation of the view onto its own surface. Both name
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.68`, registered here, because an `unmet` limit is a
missing *mechanism* that must carry an owner.

### (c) `0060`'s floor is answered with a number, not with a reassurance

[`0060`](0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) forbids capping an
aggregate that **is** the work performed, and sixteen of the seventeen parts are exempt by
construction — workflow prose has no growth law. `## Active Task Trees` has one, and it is the
table's own contract: **one row per open tree**, 384 B budget, a row leaving at terminal
status. Measured on the resulting tree: 1,817 B of fixed contract prose + 42 B of header and
separator + **23** rows at a mean 235 B = **7,273 B**.

| | headroom on the growing part | rows it buys |
| --- | ---: | ---: |
| before, under the whole-file 20,480 B cap | **35 B** | **0** |
| after, under the 10,240 B per-part ceiling | **2,967 B** | **7** at budget, 12 at the measured mean |

**Honest limit, stated rather than discovered.** A per-part ceiling **is** still a cap on how
many trees may be open — about 22 rows. What changes is that registering a tree is no longer
priced against prose about ID rules, and that reaching the ceiling triggers `0069` §(b)'s
already-decided operation instead of closing work to fit a budget. The zero was not
hypothetical: `CAPABILITY-BREADTH-EXPANSION.5c` found a live ANVIL crash whose owning tree
could not be reopened for want of row.

### (d) The debt flag is EARNED, and the leaf's own prediction was falsified

`.67`'s acceptance predicted *"target + transaction quantum should reproduce without a debt
flag"* and instructed *"if it does not, say so."* It does not. A healthy per-part ceiling here
is `roundup(2,048 + 26 × 65)` = **4,096 B**; the worst part is **7,273 B**, **1.78×** it. The
prediction was made about the **file** — 20,445 B, comfortably readable — and the flag is a
property of its worst **part**, which is precisely the distinction this reclassification exists
to make visible. The ceiling is therefore frozen at the class's reviewed arithmetic,
`roundup(worst + quantum)` = **10,240 B**, with the quantum **re-measured** at this pin rather
than carried: `--update-profile` reads 535 growth commits at p90 **1,641 B**, so `.4b1`'s
composite (p90 + one 384 B row) gives **2,025** where the stale declaration said 2,273. Lowering
needs no new authority.

The widest-content-line axis is **unchanged at 384 B target / 768 B ceiling**, now per part.
That axis is what actually caught [`0042`](0042-task-tree-index-is-a-mixed-surface.md)'s
39,591 B row; the aggregate never did and could not.

### (e) The reclassification is a checker-mode migration, and one control would have shrunk in silence

`0060` §(c)'s trap, run **before** the edit: *"ask which assertions ran on it yesterday and will
not run tomorrow — nothing else will ask."*

| stops running | starts running |
| --- | --- |
| `--axis-liveness`'s implied density, two milestones and target+quantum ceiling re-derivation | `--partitions`' per-part contract arithmetic, implied density, `inapplicable` milestone verdict, frozen debt basis, front-door membership, and the `file_count`/`aggregate` declarations |
| four `fixed_aggregate` loops in `scripts/control_warning_milestone.py` | `--debt` on the `per_part` dimension, with its own baseline key set |
| **the whole-file ceiling re-derivation — genuinely lost, and not replaced** | — |

`control_warning_milestone.py`'s row `M1` hardcoded the three records `-3.59` measured the
pre-repair expression disagreeing on. `task-tree-index` is one of them, so the row would have
gone **3 → 2** — RED for a correct reason, and re-typing the constant as `2` would have shrunk
its subject in silence, which is the one thing that row exists to prevent. It is rewritten
against the invariant that survives a departure: the historical set partitions **exactly** into
members still in the class, every one of which must still disagree, and members whose absence is
read from the registry. This is [`0069`](0069-a-standard-and-a-view-under-one-cap.md)'s own
amendment — *a control row written against a SHAPE expires when the shape moves* — arriving on
`0069`'s own subject.

## Consequences

- `docs/live-doc-registry.json`'s `task-tree-index` record: `bounded_snapshot`/`fixed_aggregate`
  → `partitioned_canonical`/`partitioned`; the retired target, milestones, ceiling and quantum
  are kept **verbatim** in a `reclassification` block so the ratchet stays auditable.
- The transition debt moves `aggregate_axes` → `per_part`. The prior baseline
  (`{lines 331, bytes 17,402, max_line_bytes 338}`, `-3.48`) is **not** carried: the dimensions
  measure different objects and no monotonic comparison between them would mean anything, which
  is why `DEBT_BASELINE_KEYS` gives each dimension its own key set.
- `-5.41`'s subject moves with the dimension. Its *rollover on lines and bytes* half is
  discharged by declaration; its *own the next reduction* half is the new per-part debt. Its node
  record is **not** reworded ([`0033`](0033-shadow-enumeration-classification.md),
  [`0104`](0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md) §(b));
  the change of subject is recorded in the registry's own `transition_debt.note`.
- `partitioned` records go **1 → 2**. `ROADMAP.md` is no longer the class's only instance, and
  the two now differ on exactly one axis: `ROADMAP.md` derives its aggregate because its own text
  declares the numbered phase set complete, and this surface declares no such closure.
- **`0104`'s cap is untouched.** `.67` and `.68` are owner-directed and side-effect registrations
  under [`0041`](0041-owner-standing-directives-recorded-in-layer-c.md); neither promotes one of
  the 62 deferred findings, which is the only act §(c) governs.

## Honest limits

- **Nothing bounds this file's total size any more, and nothing bounds its section count.**
  Seventeen parts each held at 10,240 B is 174,080 B by arithmetic and by nothing by
  declaration. Section **proliferation** is now unobserved; `-5.68` owns it, and it is `deferred`
  under `0104`'s cap with that consequence written into its acceptance.
- **The per-part ceiling is a cap on open trees.** §(c) states the number rather than implying
  the problem is gone. It is a 7×–12× improvement on zero, not an exemption.
- **`0069` §(b) is still not executed.** The separation it decided remains the only concrete
  bounding operation either `unmet` block can name, and naming an unexecuted decision as the
  missing mechanism is exactly what `unmet` means — not a promise that it will be executed.
- **The debt is not waived by the classification**, in the doctrine's own words: *"classification
  alone never waives a monolith's existing debt."* Two of seventeen parts are over target and the
  `transition_debt` block records both.
