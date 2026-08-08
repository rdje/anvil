---
id: km-evidence-citations-measured-and-the-blind-universe
title: The Knowledge Map's `evidence:` field is measured across the whole fact set — **23 of 727 cited paths do not resolve, and 18 of those are unresolvable by design** — so a resolution gate is declined at a measured 95 % cry-wolf rate; the *"does the evidence support the claim"* predicate is declined after it **passes the one defect it was built for**; and `0054` §(e)'s **22 of 80** is corrected to **52 of 133**, because that record measured a universe half the size of the one the doctrine governs and its own `reverify:` leg reproduced the blind spot faithfully
answers:
  - "does the knowledge map check that an evidence path exists"
  - "how many knowledge map evidence citations are broken"
  - "why is a dangling evidence citation not gated"
  - "can a check tell whether a cited file supports the card that cites it"
  - "how many fact cards have evidence but no reverify"
  - "how many knowledge map facts are there"
  - "does the knowledge map scan docs/decisions as well as docs/knowledge"
  - "why did 0054 say 22 of 80 fact cards"
  - "can a reverify leg catch an error in its own denominator"
  - "what does an unresolvable evidence path mean in this repo"
  - "why does a card cite a file that does not exist"
date: 2026-08-08
status: accepted
tags: [knowledge-map, gate-quality, doctrine-enforcement, measurement, honest-limits, retrieval, north-star]
evidence: docs/tasks/UNGATED-PRACTICE-AUDIT.md (`.5`'s census and this record's verdicts; `.4`'s field discovery that opened the class); docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md §(e) (the routed denominator this record corrects); knowledge-map/scripts/check_knowledge_map.sh (`KM_SCAN_DIRS` — the universe the doctrine actually governs); knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md (the `evidence` *or* `reverify` requirement); scripts/measure_km_evidence.py (the census); scripts/control_km_evidence.sh (its constructed-fixture control); docs/knowledge/gate-frequency-is-not-evidence.md (the one genuine dangling citation, repaired here); docs/archive/changes-md.md (the `former_path` the ARCHIVED class is derived from); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (R1-over-R2, and the constructed-fixture rung)
reverify: "python3 scripts/measure_km_evidence.py   # expect: fact set 134 (80 knowledge + 54 decisions) — MEASURED AT 133 AND RE-READ AT 134 ONCE THIS RECORD LANDED, because this record is itself a fact card and carries both fields, so its own commit adds 1 to the denominator and 9 to the cited-path count while changing no verdict. That is the observer effect UNGATED-PRACTICE-AUDIT.6/.7 measured on reverify_0054.sh leg 3, stated here in advance instead of being discovered by the next reader. LEG 1 736 literal paths, 23 unresolved = 11 BANK + 7 ARCHIVED + 5 UNEXPLAINED (all five citing checks retired with CHANGES.md at 0053 — the .8 class); LEG 2 52 of 134 carry evidence: with no reverify: (52 of 133 when measured), and the docs/knowledge-only slice still reproduces 0054 §(e)'s 22 of 80 so the correction is visible rather than asserted; LEG 3 the naive silence predicate flags 0 of 128 AND the vacuity probe reports it PASSING the known-wrong pre-.4 card (gated/workflow present in the miscited file, truncate/git_message_brief/emptied absent) — that pass is the verdict, not a footnote. Then: bash scripts/control_km_evidence.sh   # 5/5 — a missing path lands in UNEXPLAINED, an archive former_path in ARCHIVED, a bank corpus in BANK, and an EMPTY fact set trips the floor, without which every clean reading is also satisfied by an extractor that matched nothing. Every leg is count-floored. AMENDED 2026-08-08 at UNGATED-PRACTICE-AUDIT.8 (0056), and the numbers above are LEFT AS THE DATED MEASUREMENT THEY WERE rather than edited: leg 1 now reports a FOURTH class, so a re-run prints 11 BANK + 8 ARCHIVED + 5 RETIRED + 0 UNEXPLAINED, with ARCHIVED self-describing 8 of 8. Same five instances, same count, different class — RETIRED means the citation names a git locator for that exact path AND the locator resolves. If you are re-running this to check whether the census broke, it did not; the 5 that were UNEXPLAINED are the 5 that are now RETIRED."
---

# 0055 - UNGATED-PRACTICE-AUDIT.5: what a card's front matter proves about the card

- Date: `2026-08-08`
- Status: accepted
- Tree: `UNGATED-PRACTICE-AUDIT.5` (the measurement leaf; `.4` found the instance, `.2` routed the class)
- Activated by: autonomous PNT selection under the owner's standing **DECIDE, DON'T ASK** directive
  ([`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) §(b)/§(e))

## Context

`KNOWLEDGE-MAP` asserts that every fact card carries **at least one of** `evidence:` or `reverify:`.
It asserts those fields are **present**. It has never asserted that an `evidence:` path exists, that
the file it names says anything about the card, or that a `reverify:` command covers more than one of
the card's claims.

`.4` hit the consequence in the field: [[gated-workflow-shell-gotchas]] cited
`docs/tasks/COVERAGE-STEERED-GENERATION.md` as the evidence for **both halves** of its claim, and that
file contains neither incident. A reader who wanted to check the claim was sent to a file that never
held it, so checking cost archaeology and nobody paid it — which is why a wrong mechanism survived a
week. `.2` routed the class here rather than opening a duplicate leaf.

## (a) The denominator was wrong, and the error was in the UNIVERSE, not the predicate

`0054` §(e) reported **22 of 80** fact cards resting on `evidence:` with no `reverify:` — *"27.5 % of
the fact set"*. Measured here across the set the doctrine actually governs:

| Scanned | Cards | `evidence:` with no `reverify:` |
| --- | ---: | ---: |
| `docs/knowledge/` | 80 | **22** |
| `docs/decisions/` | 53 | **30** |
| **the fact set `KNOWLEDGE-MAP` governs** | **133** | **52 (39.1 %)** |

`knowledge-map/scripts/check_knowledge_map.sh` sets `KM_SCAN_DIRS="docs/knowledge docs/decisions"`,
and `KNOWLEDGE_MAP.md`'s own header says **133 facts**. A decision record *is* a fact card here — this
one is. So §(e) measured **60 %** of its subject and called it *the fact set*.

**The sharp part is why it survived review.** `0054` carries a `reverify:` leg, `scripts/reverify_0054.sh`,
built precisely so its counts could not be taken on trust — and that leg **reproduces 22 of 80
faithfully**, because it iterates `docs/knowledge/*.md`, the same half-universe the claim came from.
Its author had already been careful about a subtler point one line away (excluding `README.md`, which
carries no `answers:`), and the record even boasts that this leg caught an arithmetic error before it
landed. It did. It could not catch this one.

> **A `reverify:` leg re-runs the author's extractor, so it inherits the extractor's blind spot. It
> can prove a count was derived rather than guessed; it cannot prove the count was taken over the
> right set.** `0054` §(e) established that a `reverify:` proves *one claim*; this adds the sharper
> half — **even for the claim it does prove, it validates the derivation, never the universe.**

The correction is recorded rather than applied silently: §(e)'s **22 of 80** is *reproducible and
partial*, so the census prints the `docs/knowledge`-only slice **beside** the full one, and a reader
who followed the old number can see both it and what it excluded.

## (b) Leg 1 — do cited paths resolve? **23 of 727 do not, and 18 of those are correct**

| Class | Count | Who owns it |
| --- | ---: | --- |
| `BANK` — an `anvil-<name>/…` gate corpus | **11** | `EVIDENCE-CITATIONS`; bulk and untracked on purpose, classified in `docs/evidence/INVENTORY.md` |
| `ARCHIVED` — the `former_path` of a `docs/archive/` descriptor | **7** | `ARCHIVE-RETRIEVAL`, which re-proves retrievability every commit |
| `UNEXPLAINED` | **5** | nobody — the defect class |
| *(repaired at this leaf)* | *1* | a **misnamed record**: `0040-memory-pointer-byte-cap.md`, where the file is `0040-overflow-destination-classification-and-the-unmeasured-axis.md` |

**Verdict: do not register a path-resolution doctrine.** Two independent grounds:

1. **Measured cry-wolf.** A raw *"does the cited path exist?"* check fires on **22 cards**, of which
   **21 are compliant by design**. That is a 95 % false-alarm rate, and a gate that cries wolf gets
   deleted, taking its real coverage with it (`DOCTRINE_ENFORCEMENT.md` §9; `0033` test (2)).
2. **A classified check would be a third mechanism over artifacts two doctrines already own.** To
   avoid crying wolf it must exempt `BANK` (`EVIDENCE-CITATIONS`' subject) and `ARCHIVED`
   (`ARCHIVE-RETRIEVAL`'s), i.e. it must re-implement both vocabularies to stay quiet about them —
   the duplicate `feedback_full_factorization` forbids. After those exemptions it fires **0** times
   once the five `.8` citations are repaired, and a gate that never fires is `0033` test (2).

The classification itself is **derived, not hand-listed**: `ARCHIVED` comes from the `former_path`
field of `docs/archive/` descriptors, `BANK` from the `anvil-<name>/` prefix `EVIDENCE-CITATIONS`
already uses. A hand-kept exemption list would be the shadow `0033` repairs by deletion.

**The 5 survivors are one thing, not five:** every one cites a check retired with `CHANGES.md` at
[`0053`](0053-changes-md-retirement.md) — `scripts/check_diagnosis_evidence.sh` (×4) and
`scripts/check_changes_entry_placement.sh` (×1). Together with the 7 `CHANGES.md` citations they are a
single class — *a citation that was correct when written and was retired underneath it* — and they are
**registered as `UNGATED-PRACTICE-AUDIT.8`**, not fixed here, because the repair is an edit to twelve
cards' front matter and a leaf that measures should not also sprawl.

> **Amendment `2026-08-08` (`UNGATED-PRACTICE-AUDIT.8`, [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)) — the table above is the dated measurement it was; this is what a re-run now prints.**
> All twelve were repaired. The census gained a fourth class, `RETIRED` — an unresolved path
> whose citation names a git locator for that exact path **and the locator resolves**
> (`git cat-file -e`), so the word alone earns nothing — and those five instances moved
> `UNEXPLAINED` → `RETIRED` **without changing count or membership**. `UNEXPLAINED` now reads
> **0**; `BANK` and `ARCHIVED` keep exactly the meanings defined here. `ARCHIVED` also gained a
> **reported** sub-count (*does the citation name the descriptor that retains it?*), which was
> **0 of 7** when this record landed and is **7 of 7** after the repair. Ground 2's *"fires 0
> times once the five `.8` citations are repaired"* is therefore now literally true rather than
> predicted — and the verdict it supports, **no resolution doctrine**, is unchanged and was not
> reopened.

## (c) Leg 3 — *"does the cited file support the claim?"* **declined, and the proof is that it passes**

`.5`'s acceptance predicted this would be the vacuity trap. It was built anyway, because declining
without trying is an opinion (`0054` §(c)'s discipline).

The predicate is the one a competent author writes first: *take the distinctive words of the card's
`id`; flag the card when none of its resolving evidence files contains any of them.* Over the real
corpus it flags **0 of 128** — which means nothing until it is run against a case known to be wrong.

So the census reconstructs the **pre-`.4` state of the very card that was wrong**, from git
(`git show a079309^:…` — [`0047`](0047-negative-control-carrier-is-the-mutation.md) rung **R1**: a
baseline has no *match* step, so it cannot silently no-op), and runs the same predicate on it:

| In the wrongly-cited `docs/tasks/COVERAGE-STEERED-GENERATION.md` | hits |
| --- | ---: |
| `gated` | 5 |
| `workflow` | 1 |
| `shell` · `gotchas` | 0 |
| **what the card was actually about** — `truncate` · `git_message_brief` · `emptied` | **0** |

**The predicate PASSES the known defect.** Two ordinary words from the card's id happen to appear in a
file that says nothing about its subject, so the card scores a hit and is never flagged.

> This is `DOCTRINE_ENFORCEMENT.md` §9's acceptance test — *delete the subject and re-run it* —
> applied to a check that was never registered, and it fails. **Leg 3's `0` flags are therefore
> printed with the vacuity verdict beside them, permanently**, because a bare `0` reads as health and
> is the exact opposite.

`0054` §(c) called it: *a lexical predicate cannot distinguish a document's subject from a mention of
its subject.* That was argued there; here it is **measured on the instance**.

**Verdict: not gateable, and the treatment is the one `.4` already demonstrated** — when a leaf is
opened to act on a recorded mechanism, reproducing that mechanism is its first acceptance criterion.
That is a rule about how leaves are written, and it costs nothing.

## (d) So what does a card's front matter prove?

Stated plainly, because three verdicts now depend on it:

- **`evidence:` proves a citation was made.** Not that it resolves (23 of 727 do not), not that it is
  the right file (one was not), not that the file says anything relevant (unmeasurable).
- **`reverify:` proves ONE claim reproduces** (`0054` §(e)) — and only that its *derivation* runs, not
  that its *universe* is right (§(a) above).
- **`KNOWLEDGE-MAP` proves the fields are present, the ids unique, and the map in sync.** That is what
  it says it does, and this record does not weaken it.

The reader's protection is not a stronger gate. It is that **a leaf acting on a card reproduces the
card's mechanism first** — the one treatment measured to work, twice.

## Honest limits

- **Leg 1 measures resolution, not correctness.** A path that resolves may still be the wrong file;
  §(c) is the measurement of why that cannot be checked. `.4`'s citation would have been caught here
  only because the file it named *did* exist — it is in the 704 that resolve.
- **The path extractor is lexical** and could miss a citation written in a shape the regex does not
  match. It is count-floored at 300 literal paths (it finds 727), so a wholesale extractor failure
  fails loudly — but a single missed *shape* would be silent. Stated rather than discovered later.
- **`23 of 727` and `52 of 133` are dated facts about this repository** and are expected to move.
  `scripts/measure_km_evidence.py` is an **instrument, not a doctrine**, for exactly that reason.
- **This record's own landing moves two of its numbers, and that is declared rather than left to be
  discovered.** `0055` is itself a fact card carrying both fields, so a re-run reads **134 cards** and
  **736 cited paths** where the measurement was taken at 133 / 727. No verdict moves: the card lands in
  the `evidence:`+`reverify:` bucket, so `52` is unchanged, and its own citations resolve, so the
  `BANK`/`ARCHIVED`/`UNEXPLAINED` split is unchanged. This is the observer effect
  `UNGATED-PRACTICE-AUDIT.6`/`.7` measured on `reverify_0054.sh` leg 3 — *a measurement whose subject
  includes the repository's own records is perturbed by recording it* — and the treatment learned there
  is applied here in advance: **state the shift, and pick verdicts that do not depend on it.**
- **Three verdicts in this tree now decline a gate on measured cry-wolf.** The tree's own open
  question — *is this under-gating?* — stays open, and this record adds a fourth data point to it
  rather than settling it.
- **The five surviving `UNEXPLAINED` citations are a live, unrepaired defect** until `.8` lands. They
  are named here so the number cannot be read as clean.

## What this decision does NOT license

1. **Not a licence to cite a path that does not exist.** The one genuine miss was repaired on sight;
   the class is registered, not tolerated.
2. **Not a licence to treat `evidence:` as decorative.** §(d) narrows what it proves; it does not make
   it optional — `KNOWLEDGE-MAP` still requires one of the two fields.
3. **Not a licence to skip a `reverify:`.** §(a) shows a leg cannot validate its own universe; that is
   an argument for reviewing the universe, not for dropping the leg.
4. **Not a general licence to decline gates.** Each verdict here names a measured false-alarm rate or
   a demonstrated vacuity, and names what would reverse it.

## Consequences

- `UNGATED-PRACTICE-AUDIT.5` closes; with `.6` and `.7` already landed, `.2`'s docket is fully
  discharged and the tree's last open question is its own *am I under-gating?*.
- **`UNGATED-PRACTICE-AUDIT.8` registers**: twelve citations — 7 × `CHANGES.md`, 5 × a check retired
  with it — that were correct when written and were retired underneath them. Repair is to make the
  citation **self-describing** (name the retirement and the archive descriptor), the same move
  `COMMIT.md` and `TOOLBOX.md` already took.
- `scripts/measure_km_evidence.py` + `scripts/control_km_evidence.sh` are tracked and catalogued in
  `TOOLBOX.md`, because a census whose only record is prose is a claim nobody can re-check — the
  lesson `0054`'s own follow-up commit had to learn.
- The rule that outlives this record: **a re-verification leg inherits the blind spot of the extractor
  it re-runs.** Check the universe by hand, once, and write down what it was.
