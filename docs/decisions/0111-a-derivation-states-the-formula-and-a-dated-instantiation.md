---
id: a-derivation-states-the-formula-and-a-dated-instantiation
title: A derivation states the FORMULA and a DATED instantiation — a live number restated in prose beside the declaration that holds it is a `0033` shadow, and a lexical gate over that prose is refused on a measured 6 fires / 0 real
answers:
  - "may a registry derivation field restate the number it derives"
  - "why does prose in the live-doc registry go stale without any gate seeing it"
  - "should a check compare a derivation's prose against the value beside it"
  - "how do i write a derivation so it cannot go stale"
  - "what is the difference between correcting a derivation in place and amending it additively"
  - "how many registry derivations disagreed with their own declaration"
  - "why is a measured p90 restated in prose a shadow"
date: 2026-08-28
status: accepted
tags: [live-docs, registry, doctrine-enforcement, honest-limits, measurement, rejected-alternatives]
evidence: "docs/tasks/WORK-UNIT-ID-DOMAIN-GAP.md `.3` (this ruling) and `.1a` (the re-measurement that stranded the prose); docs/live-doc-registry.json `surfaces[knowledge-map].limits.containment.root_view.per_fact.derivation` and `.multiplicand_derivation`, `surfaces[task-trees].limits.per_part.multiplicand_derivation`; scripts/live_doc_inventory.py `--operations` / `--partitions` (which re-derive the numbers and never read the prose); DOCTRINE_ENFORCEMENT.md §9 (the named blind spot); docs/decisions/0033 (the shadow test), 0056 (additive correction), 0075 (a proximity predicate refused on measurement)"
reverify: "python3 -c 'import sys; sys.path.insert(0,sys.argv[1]); import live_doc_inventory as L; ks=L._answer_key_counts(); print(sys.argv[2],len(ks),sys.argv[3],L._percentile(ks,0.9))' scripts facts p90; echo multiplicand-exit=$?; python3 scripts/live_doc_inventory.py --operations; echo operations-exit=$?; python3 scripts/live_doc_inventory.py --partitions; echo partitions-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the two declaration legs were unreachable until REVERIFY-EXECUTABILITY.6c5 -- but LEG 1 NEVER RAN EITHER, which is the sharper defect and the reason this record could not be re-derived from its own card. It was held as python3 -c inside ESCAPED DOUBLE QUOTES, correct only under a YAML unescape nothing in this repository performs, so a reader pasting the field got a bash syntax error at exit 2 (REVERIFY-EXECUTABILITY.1's class; one of the two remaining --overlap BOTH fields, so this repairs .4's set as well as .6's). EVERY STRING NOW ARRIVES THROUGH argv, which is .6c3's already-ruled shape for 0063 and needs no escape layer at all. Leg 1 re-derives the KNOWLEDGE_MAP multiplicand and PINS NOTHING -- the facts count and the p90 both move with the corpus and are printed, not asserted. Then both declaration modes exit 0: THE DECLARATIONS WERE ALWAYS RIGHT; it was the prose beside them that was wrong, which is this record's whole ruling. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0111 — `WORK-UNIT-ID-DOMAIN-GAP.3`: the declaration was right and the sentence beside it was wrong

- Date: 2026-08-28
- Status: accepted
- Tree: `WORK-UNIT-ID-DOMAIN-GAP.3`

## Context

`WORK-UNIT-ID-DOMAIN-GAP.1a` re-measured `KNOWLEDGE_MAP.md`'s answer-key p90 from **14 to 13**.
It correctly moved `multiplicand` and `health_target`, and `--operations` re-derives both on every
run, so the *declarations* have been right ever since. Two fields **beside** them went on stating
the old arithmetic — `Target lines = 1 x 14 = 14; bytes = 14 x 384 = 5,376` against a declared
`13` / `4,992`, and a multiplicand derivation reading `146 facts … p90 14` against a declared
`13`. `DOCTRINE_ENFORCEMENT.md` §9's named blind spot, arriving inside the registry: **the mode
re-derives the number and never reads the sentence**, so the wrong sentence sits under a fully
green driver, indefinitely.

## Decision

### (a) The census came first, and it found an instance the leaf did not know about

**Population: 47** derivation fields sitting beside a declared target, ceiling or multiplicand.
**Verified disagreements: 4, in 2 surfaces** — the two the leaf named in `KNOWLEDGE_MAP.md`'s
per-fact block, **plus `docs/tasks/`'s own `multiplicand_derivation`**, still reading *"p90… 14,
measured over the 88 parts"* against a declared **18** over **97** parts. Its sibling
`derivation` was *correct*, because that one had been amended additively four times; the
multiplicand field beside it had never been touched. That fourth instance is the whole reason the
acceptance demanded a census before a repair.

### (b) A derivation states the FORMULA and a DATED instantiation — never a live number

The repair is not "write 13 instead of 14", because 13 will be wrong too. A sentence carrying a
copy of a number some mode re-derives passes [`0033`](0033-shadow-enumeration-classification.md)'s
three-part test outright — derivable, growth-coupled, silent — so the number is removed from the
prose and the sentence keeps the **formula**, plus a **dated instantiation** which cannot become
false because it is history rather than a claim about now
([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)). The class is reduced **by
construction** at the repaired sites rather than watched.

The two shapes the leaf distinguished held up: a **present-tense** derivation of a live number is
corrected in place; a **dated** account of a past measurement is amended additively or not at all.
`transition_debt.note`'s *"After -2.5a, 0 of 158 facts exceed the 5,376 B per-fact budget"* is the
second kind and was **not** touched.

### (c) A lexical gate over that prose is REFUSED — on the census's own numbers

Four predicates were tried, each sharper than the last, and their precision against the four
verified instances was **6.5 % → 11 % → 27 % → 50 %**. The final one both cries wolf (its fires
are sentence-structure artifacts: an intermediate product before rounding, a `ceiling_derivation`
compared to the wrong sibling, an additive journal whose *last* number is the live one) and misses
(it found the fourth instance only after a looser pattern that created new false fires).

**And the decisive number is after the repair: on a registry whose four disagreements are fixed,
the best predicate still fires 6 times, and 0 of the 6 is real.** A gate that fires six times on a
correct tree is one that gets deleted, taking its coverage with it —
[`0075`](0075-a-proximity-predicate-is-not-an-endpoint-binding.md) refused a proximity predicate on
a weaker version of exactly this measurement. **No instrument is minted.**

## Consequences

- **The honest limit, stated rather than implied:** the formula-plus-dated-instantiation shape is
  applied to the **4 instances found**, not to the other 43 derivation fields. Those still restate
  numbers, and nothing watches them. What changed is that the class now has a *name*, a *census
  that re-runs*, and a *repair shape* — not a gate.
- No declared number moved, nothing was re-pinned, and no check was added or changed: the
  driver was green before and after, which is what makes *"the declaration was right"* a
  measurement rather than a repair.
