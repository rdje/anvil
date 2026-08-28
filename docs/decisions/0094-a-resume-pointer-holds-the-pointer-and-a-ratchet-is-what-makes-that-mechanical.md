---
id: a-resume-pointer-holds-the-pointer-and-a-ratchet-is-what-makes-that-mechanical
title: The resume pointer holds the pointer and nothing else — its bootstrap routing was a SEVENTH copy read after six byte-identical ones, and "if it ever grows" is a ratchet rather than an observation
answers:
  - "may MEMORY.md contain a How to resume section"
  - "what exactly may the resume pointer contain"
  - "how do you enforce that an overwrite-only file never grows"
  - "why is a smaller preamble budget not enough for layer A"
  - "may a resume field cite a decision record"
  - "where does the bootstrap routing live if not in MEMORY.md"
  - "what is a high-water ratchet and when is one the right instrument"
  - "how do I prove a routing section is safe to delete"
  - "why did a swept regex parameter silently match nothing"
date: 2026-08-19
status: accepted
tags: [live-document-containment, bounded-snapshot, memory-architecture, layer-a, owner-directive, ratchet, honest-limits]
evidence: "Owner directive 2026-08-19 (repeated), recorded at docs/decisions/0041 §(h). A destination-by-destination custody measurement over the six harness bootstrap files (AGENTS.md, CLAUDE.md, GEMINI.md, .cursorrules, .windsurfrules, .github/copilot-instructions.md) whose bodies are byte-identical, plus README.md. scripts/check_memory_architecture.sh assertions 5, 8, 9 and 10; scripts/control_memory_sections.sh rows S4/S5 (repaired) and F1–F3 / H1–H3. docs/live-doc-registry.json surface `resume-pointer`. MEMORY_ARCHITECTURE.md §6 and §7. Decisions 0033, 0040, 0070, 0084, 0087, 0092."
reverify: "bash scripts/check_memory_architecture.sh; MEMORY_POINTER_HIGH_WATER=$(( $(wc -c < MEMORY.md) - 1 )) bash scripts/check_memory_architecture.sh >/dev/null 2>&1; echo highwater-leg-exit=$?; MEMORY_POINTER_FIELD_FORBIDDEN=$(awk -F'`' '/^- active_work_unit:/{print $2}' MEMORY.md) bash scripts/check_memory_architecture.sh >/dev/null 2>&1; echo forbidden-leg-exit=$?; bash scripts/control_memory_sections.sh >/dev/null 2>&1; echo control-memory-sections-exit=$?; for f in AGENTS.md CLAUDE.md GEMINI.md .cursorrules .windsurfrules .github/copilot-instructions.md; do awk 'NR==1 && /^# / {next} !seen && /^[[:space:]]*$/ {next} {seen=1; print}' $f | shasum -a 256 | cut -d' ' -f1; done | sort -u | wc -l   # READ assertions 9 and 10 in the first run, then highwater-leg-exit=1, forbidden-leg-exit=1 (2 fields named in its output), control-memory-sections-exit=0, and a final 1 — ONE distinct bootstrap body across the six. THREE LEGS WERE REPAIRED AND ALL THREE HAD SILENTLY STOPPED DEMONSTRATING, measured 2026-08-28: MEMORY_POINTER_HIGH_WATER=278 exited 0 because the file shrank past it; MEMORY_POINTER_FIELD_FORBIDDEN=LIVE-DOCUMENT exited 0 naming 0 fields because that string left MEMORY.md when next_action changed; and the six-digest recipe used sed 1,2d, which EMPTIES .cursorrules and .windsurfrules because they carry no title line, so it returned TWO digests while MEMORY-ARCH itself reported the six bodies byte-identical and passed — the tree was fine and the recipe was not. All three are now DERIVED: one byte under the measured size, the work-unit id read out of the file, and the check's own pointer_body extractor. A demonstration value chosen relative to a live quantity is a PIN IN DISGUISE (0114, amendment .5c). EVERY LEG IS NOW BEFORE THE COMMENT: the field is ONE LINE, so the previous interleaved form ran only its first command when pasted. DATED OBSERVATION, never an expectation: assertions 9 and 10 read 279 B on 2026-08-19, and MEMORY.md's size DRIFTS BY CONSTRUCTION — read the ok, not the number. control_memory_sections read 20 rows then; the stable claim is 0 failed. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.5c, replaced outright on the 0030 precedent and non-silently per 0056; this record's prose is UNTOUCHED."
---

# 0094 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.47`: the pointer, and nothing else

## Context

**Owner directive, `2026-08-19`, repeated verbatim:** *"I repeat for `MEMORY.md`, you need to
make sure that file ONLY contains the pointer to the next frontier and absolutely nothing
else, nothing else. also it is an overwrite file and an append, so if it ever grow it means
you are storing and appending to it stuff that are different from just a pointer to the next
frontier."* Recorded at [`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) §(h).

**A repeated directive is evidence the first treatment missed, and the miss is nameable.**
[`0092`](0092-a-closed-section-set-bounds-the-count-of-parts-never-the-size-of-one.md) bounded
the preamble's **size** and said so in its own honest limit — *"1,536 B of the wrong thing
passes."* That is precisely the gap. The second sentence supplies the instrument the first
treatment lacked: **growth is the detector**, which is a claim about a ratchet, not a budget.

## Decision

### (a) The bootstrap routing was a SEVENTH copy, and the duplicate is proved before a byte moves

`## How to resume` is **deleted**, not shrunk. Rule 5 permits removal only of content proved
duplicate in a richer canonical source, so it was proved destination by destination:

| destination the section named | in all six bootstrap files | in `README.md` |
| --- | :---: | :---: |
| `README.md`, `MEMORY_ARCHITECTURE.md`, `docs/tasks/`, `COMMIT.md`, `docs/decisions/`, `scripts/check_doctrines.sh` | **6 / 6** | yes |
| `SESSION_BOOTSTRAP.md`, `docs/TASK_TREE.md` | 0 / 6 | **yes** — and all six name `README.md` first |

**No destination has `MEMORY.md` as sole custodian**, so deleting the section removes a copy
rather than a route. And the six bodies are **byte-identical** — §7's design is one pointer per
harness, all saying the same thing — so this file's copy was the **seventh**, read *after* the
other six by construction. §6's own template carried it, which made the standard contradict its
own §7; both are corrected.

### (b) The fields were carrying the rules ABOUT the fields

Measured on the previous revision: **all four** fields breached the new assertion 9.
`active_work_unit` carried *"ONE unit, never a roster ⇒ `0050`"*; `next_action` *"ONE action,
never a queue"*; `in_flight_uncommitted` a paragraph restating `0041` §(g); `blockers` a clause
pointing at `0065` §(d). Every one of those rules is recorded where it is **owned**.

> **A resume field that cites a decision record is explaining itself.** The rule about a field
> is not the field. This is `0092` §(d)'s enumeration removed one level down — above the
> fields last time, inside them now.

**It cannot cry wolf**, which is what earns it a place: a legitimate field names a work-unit id
and a state, and the id grammar contains neither a link nor a four-digit record id.

### (c) A cap says how big it MAY be; a ratchet says it may not get bigger than it has been

This is the owner's second sentence made mechanical, and it is a genuinely different assertion
from every other bound on this surface — one that is only meaningful **because** the file is
overwrite-only. Assertion 10 pins **663 B** = the measured 279 B plus one existing per-field
budget of headroom, so a single field may reach its full allowance without a re-pin. No new
constant is minted, and the pin **ratchets down only**: a landed reduction moves it down
([`0084`](0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md)),
raising it needs a reviewed record saying the contract expanded, never an edit to the constant
([`0040`](0040-overflow-destination-classification-and-the-unmeasured-axis.md) non-licence 3).

### (d) Measured at the result, and every declaration moved DOWN

| | pre-`0070` | `-4.43` | **here** |
| --- | ---: | ---: | ---: |
| file | 6,135 B | 1,863 B | **279 B** |
| static preamble | — | 718 B | **39 B** |
| layer A's share of its own file | 33.5 % | 59.5 % | **86.0 %** |
| widest content line | — | 332 B | **111 B** |

Declarations re-derived: preamble budget 1,536 → **384 B** (the method is unchanged; only its
multiplicand moved, because N went 3 → 0); health target 3,072 → **2,048 B**, lines 24 → 16;
milestones 2,304 / 3,072 → **1,280 / 2,048**; `max_line_bytes` target 768 → **256** and its
ceiling 1,536 → **512**, by the same method a second time in one day. The 32,768 B file ceiling
is untouched — one-call readability is a different property.

### (e) A swept parameter can read as installed and be inert, and only a POSITIVE control finds it

Assertion 9's predicate was made a swept parameter as it was written — `-4.45`'s rule, applied
before it was needed. The first assignment was `${VAR:-<regex>}` and the regex contained
`{3}`: **a `${…:-…}` default terminates at the first unescaped `}`**, so the pattern truncated
to `0[0-9]{3` and matched nothing. The check reported four green fields.

A control that only swept the parameter to a token that is **absent** would have agreed with
it. The row that found it sweeps to a token that **is** present. Recorded as a rule:

> **Sweep a predicate to something that must FIRE, not only to something that must not.** A
> negative-only control cannot tell a working predicate from an inert one.

## Consequences

- **`MEMORY-ARCH` gains assertions 9 and 10**, inside the doctrine that already owns this file
  ([`0065`](0065-a-shared-host-is-not-a-shared-leaf.md) §(b)), and the section set closes to
  **one**. `scripts/control_memory_sections.sh` goes to **20** rows; `S4`/`S5` are repaired,
  because their swept section lists were written against a default this record changed.
- **`0092` is superseded in its multiplicand only.** Its finding — a closed set bounds the
  count of parts and never the size of one — is untouched and is why the preamble was
  measurable at all. Its number, `(1 title + 3 bullets) × 384`, becomes `(1 title + 0) × 384`.
- **The standard carries the lesson**, since `MEMORY_ARCHITECTURE.md` is project-agnostic: §6
  gains the deletion rule, the ratchet rule and the no-self-explanation rule, and its template
  loses the section that contradicted §7.
- **Honest limit, and it is narrower than last time rather than gone.** Assertion 9 bounds two
  **kinds** — a link and a record id — not wrongness: a 384 B field of the wrong prose still
  passes. What has changed is that it can no longer *grow*, so wrong prose now displaces the
  value instead of accumulating beside it. That is the strongest claim available without a
  grammar for the value, and inventing one would be the cry-wolf that gets a gate deleted.
