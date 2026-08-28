---
id: a-first-match-classifier-loses-every-category-but-the-first
title: A first-match classifier gives the right CLASS and the wrong EVIDENCE — over an ordered token table it silently attributes every member to whichever token the author listed first
answers:
  - "why does my census report the wrong reason for the right file"
  - "a classifier returns on its first match and I need all the matches"
  - "how do I tell which section of a file a consumer actually reads"
  - "my consumer census says nothing machine-reads the thing I am about to delete"
  - "should a classify function return one category or a set"
  - "why did a green census fail to answer the question it was built for"
  - "precedence order in a classifier hid a member I needed"
  - "how do I scope a blast radius when one file reads two sections"
  - "what is scripts/km_consumer_census.py"
  - "a category label and its evidence have different arities"
date: 2026-08-16
status: current
tags: [measurement, census, gate-quality, vacuity, classifier, blast-radius, gotcha, knowledge-map]
evidence: scripts/km_consumer_census.py (`classify()` returns on its first hit over `STRUCTURE_TOKENS`; `sections_read()` is the repair, and rows `S2c`/`S2d`/`S2g` hold it in both directions); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md `-2.5c` (the leaf that needed the answer and could not get it, and `-2.5c2`, which inherits the four repairs); scripts/km_catalog_duplication_probe.py (the sibling proof the census was gating); DEVELOPMENT_NOTES.md `2026-08-16` (the general form, and the table of the two readings); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (rule 5, whose *proved duplicate* the census was the precondition for); DOCTRINE_ENFORCEMENT.md §9 (a check that passes with its subject deleted — the same failure reached through evidence rather than through coverage)
reverify: "python3 scripts/km_consumer_census.py; echo census-exit=$?; python3 scripts/km_consumer_census.py --self-test; echo selftest-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the --self-test leg was unreachable until REVERIFY-EXECUTABILITY.6c2. READ LEG 1 TWO BLOCKS AGAINST EACH OTHER: the flat class listing, then THE SAME CLASS, RESOLVED BY SECTION. The catalog line must show materially MORE readers than the flat listing does, and some of them machine-read. DO NOT PIN THE COUNTS -- they move with every card and every record added; 3 to 10 readers and 0 to 4 machine when this was found, a DATED OBSERVATION per 0114. THE STABLE CLAIM IS THAT THE TWO VIEWS DISAGREE and that the flat one is the OPTIMISTIC direction. IN LEG 2, read S2c and S2d as a PAIR: one text naming both sections must report BOTH, while the class evidence stays exactly what first-match produced -- the repair adds a set, it does not change the class. S2g is the anti-conflation row, a root-view entry and a question row being different shapes since -2.5b2, and S0 comes first. THIS CARD IS FALSIFIED if a classifier over an ordered token table is shown to publish per-member evidence that does not depend on table order. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c2 per 0056; this card prose is UNTOUCHED."
---

A classifier that returns on its **first** match answers *"which category?"* correctly and
answers *"on what evidence?"* only by accident — the evidence it reports is whichever pattern
the author happened to list first. The two questions have different **arities**: precedence
must pick one class, but membership can legitimately be plural, and a downstream decision that
keys on *which* pattern matched rather than on *that one did* is then reading an artifact of
table order.

The failure is quiet because the member list is correct. Only the attribution is wrong, and it
is wrong in the **optimistic** direction for whatever sits last in the table.

Measured instance, at `163c789` and by direct execution in a worktree at that commit rather than
by inference: `km_consumer_census.py` reported `KNOWLEDGE_MAP.md`'s `Facts (by id)` catalog as
having **3 readers, none machine-read**, because its token is last and every member naming both
sections was absorbed by `## Questions`. Resolved per section, the same tree gives **10 readers,
4 of them machine**, two parsing the heading structurally. The third section — the question-row
grammar — moved **1 → 7** for the same reason. `root_view` was **11 either way**, because it is
the section the token order happened to favour. The leaf about to delete the catalog (`-2.5c`)
was required by its own acceptance to run this census **before a byte moves**, and would have
read its own evidence as saying nothing machine-read the subject.

Those are dated readings of a past tree, not live counts: the write-up of this very card joined
both classes, so the same census run afterwards reports more. What is durable is the **gap
between the two views**, and its direction.

**Repair:** keep the class first-match — precedence is load-bearing, or the generator becomes the
loudest reader in its own census — and make the *sections* a set, reported overlapping and never
summed. See [[a-clean-residual-only-covers-its-own-universe]] for the sibling shape (a correct
number over the wrong universe) and [[an-exact-token-residue-cannot-see-its-own-prefix]] for the
tokenization form of the same optimism.
