---
id: a-clean-residual-only-covers-its-own-universe
title: A residual of **0** proves an extractor covered **its** universe — never that the universe was the right one; two instruments have now reported a clean zero while missing real members
answers:
  - "my inventory says residual 0, is it complete"
  - "how can a census be complete and still miss files"
  - "what does a zero residual actually prove"
  - "why did my extractor miss a file that obviously exists"
  - "is glob *.md a safe universe for live documents"
  - "how do I choose the universe for a census"
  - "my denominator was measured over the wrong set"
  - "how do I prove an inventory is complete"
  - "why is a count floor not enough for a census"
  - "does .cursorrules count as a live document"
date: 2026-08-08
status: current
tags: [measurement, gate-quality, vacuity, census, gotcha, doctrine-enforcement, honest-limits]
evidence: docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md §(a) (instance 1 — a denominator of 80 taken over `docs/knowledge` alone where the governed set is 133 across two directories, and the record's own `reverify:` leg reproduced the error faithfully); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.2` (instance 2 — `residual 0` over tracked `*.md` while two tracked bootstrap pointers carry no extension); scripts/live_doc_inventory.py (the repaired universe, derived from `scripts/check_memory_architecture.sh`'s own `BOOTSTRAP_FILES` array rather than hand-listed); scripts/measure_km_evidence.py (instance 1's instrument); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the doctrine whose checklist says *inventory every live document*, not every `*.md`)
reverify: "python3 scripts/live_doc_inventory.py | grep -E 'tracked live docs|residual'; echo live-grep-exit=$?; mkdir -p .cache/scratch; git show f91fcf9^:scripts/live_doc_inventory.py > scripts/.baseline.py; python3 scripts/.baseline.py > .cache/scratch/pre-repair-inventory.txt; echo baseline-exit=$?; grep -E 'tracked \*\.md|residual' .cache/scratch/pre-repair-inventory.txt; rm -f scripts/.baseline.py   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the pre-repair comparison was unreachable until REVERIFY-EXECUTABILITY.6c2. THREE REPAIRS, TWO OF THEM DEFECTS THE UNREACHABILITY HID. Leg 1 selected with tail -3, right when written and not now: the producer grew a trailing block, so tail -3 read PAST the summary and the leg exited 0 showing something else. It NAMES its two lines now. Leg 2 held a PLACEHOLDER -- the commit before this card -- so it was an instruction, not a leg; resolved to f91fcf9^. The copy is removed on its own statement, not chained, so an interrupted run leaves no scripts/ residue. COPY IT INTO scripts/, NOT INTO .cache/scratch/: that script resolves its repository root from its own __file__, so run from a scratch directory it reports 0 surfaces and 0 bytes and the control passes VACUOUSLY. That happened on the first attempt at this very probe. THE STABLE CLAIM IS THE RESIDUAL 0 AND THE +2 -- the two extension-less bootstrap pointers a *.md-only extractor cannot see -- never the denominator, which grows with the repository. DATED OBSERVATIONS, not expectations (0114): 289 = 287 + 2 on 2026-08-08 when this card landed; 881 = 879 + 2 on 2026-08-28, residual still 0. The pre-repair extractor run against TODAY tree reads 879 *.md and residual 0 -- A CLEAN ZERO WITH TWO LIVE DOCUMENTS MISSING, which is the whole point: its universe cannot contain them, so its zero is vacuous rather than wrong. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c2 per 0056; this card prose is UNTOUCHED and its published figures are KEPT and re-labelled."
---

Two independent instruments in this repository have printed a **clean residual** while
their subject was incomplete. Neither was a coding error: both extractors correctly and
exhaustively covered the set they were pointed at.

| Instance | Instrument | The clean number | What it could not see |
| --- | --- | --- | --- |
| `UNGATED-PRACTICE-AUDIT.5` ([`0055`](../decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) §(a)) | `scripts/measure_km_evidence.py`'s predecessor | *"22 of **80** fact cards"* | the **53** fact cards in `docs/decisions/`, half the governed set — `KM_SCAN_DIRS` is *two* directories |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.2` | `scripts/live_doc_inventory.py` | *"residual (tracked `*.md` not inventoried): **0**"* | `.cursorrules` and `.windsurfrules` — live prose documents that carry no extension |

**The failure is upstream of the extraction.** A count floor catches an extractor that
matched *nothing*; a residual catches a member the extractor *dropped*. Neither can see a
member the extractor was never offered, because the universe is chosen before either
mechanism runs. So *"residual 0"* is a true statement of the form **"I covered what I was
given"**, and it is routinely read as **"nothing is missing"**.

**The tell, in both cases, was a mismatch between the prose requirement and the glob.**
The doctrine says *"inventory every live **document**"*; the script globbed `*.md`. The
Knowledge Map check declares `KM_SCAN_DIRS="docs/knowledge docs/decisions"`; the census
walked one of them. In each case the authority for the universe **already existed in the
repository, mechanically readable**, and the extractor had quietly substituted a
convenient approximation for it.

**The repair is to derive the universe from the same authority the rule names**, never to
widen a glob by hand. `live_doc_inventory.py` now reads the bootstrap set out of
`scripts/check_memory_architecture.sh`'s own `BOOTSTRAP_FILES` array — the list
`MEMORY-ARCH` enforces — so a seventh pointer file needs no edit to the inventory, and a
hand-widened list (the [[shadow-enumeration-classification]] shape) never appears.

**What to do before trusting any census:** state the universe out loud, name the artifact
that is *authoritative* for it, and check that the two are the same thing. If the
authority is prose, quote the sentence and show the predicate that implements it. A
residual is worth exactly as much as that one sentence.

Related: [[km-evidence-citations-measured-and-the-blind-universe]] for instance 1 and the
sharper form for `reverify:` legs — *a leg re-runs the author's extractor and inherits its
blind spot.* [[coverage-check-vacuity]] and [[extractor-charset-narrower-than-source]] are
the two adjacent failures: a predicate that matches everything, and one whose character
class is narrower than its source. This card is the third and it is the one no floor
detects.
