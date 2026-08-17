---
id: a-refused-bound-carries-its-measurement
title: A refused bound carries its measurement — the registry's control plane declares two tiers, derives one limit by reusing a contract property, and refuses three with the numbers that decided them
answers:
  - "how is docs/live-doc-registry.json itself bounded"
  - "what is a portable fail-safe ceiling versus an adopter's tighter limit"
  - "why does the live-doc registry declare no maximum record count"
  - "why is the per-record byte limit 32768"
  - "why was the 384 B per-field budget refused for registry scalars"
  - "what is scripts/check_live_doc_containment.py"
  - "how does the containment checker tell a breach from an instrument fault"
  - "why did the live-doc registry schema move to version 2"
  - "may a registry record key be added without declaring it"
  - "what bounds a bound that cannot be derived"
date: 2026-08-17
status: accepted
tags: [live-document-containment, registry, derived-limits, honest-limits, measurement, gate-quality]
evidence: "scripts/check_live_doc_containment.py (the checker, 24 rung-R1 --self-test rows, exit-code discriminated); docs/live-doc-registry.json (the `control_plane` block this record rules on); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (*Registry and mechanical enforcement*, and *Derive pressure limits from the retained surface*); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md leaves -2.7 (the split and the premise re-confirmation), -2.7a (this ruling and its execution) and -2.41 (the debt this ruling entered); docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md (the reused bound and the 384 B per-field budget); docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md (reuse is on the CONTRACT PROPERTY, and a fixed partition cannot bound a monotone set); docs/decisions/0080-a-monotone-front-door-sheds-its-lookup-set-first.md §(b) (the same number reused on a third subject); docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md (a refusal must be falsifiable); scripts/live_doc_inventory.py (READ_LIMIT_BYTES, imported not re-typed)"
reverify: "python3 scripts/check_live_doc_containment.py --self-test   # expect 24/24, exit-code discriminated 0/1/2. The load-bearing rows: E1 (an empty `surfaces` array is a FAULT at exit 2, not a silent pass — §9's vacuity arrives through the input), F16/F17/T1 (the fail-safe fires, the tighter limit fires, and an ENTERED debt with a resolving owner is silent — three verdicts one predicate must separate), F18/F19 (a debt owner that resolves to nothing, and a baseline below actual, both fire — the leg that fired on this record's own author), and S1 (the LIVE registry clears every floor before any constructed row is read). Then python3 scripts/check_live_doc_containment.py and QUOTE THE SET IT PRINTS. Re-derive the refusal that decides §(d) rather than trusting it: python3 -c to walk every string in the registry and count those over 384 B — the ratio, not the count, is the claim, and a ratio near 15 % is the cry-wolf finding. THE ACTUALS DRIFT AND ARE NOT PINNED HERE: every registry edit moves record count, file bytes, scalar count and the worst record, so do NOT pin 40, 300881, 35349, 1333 or 36 — the checker derives and prints all five on every run, which is why this record quotes ratios and reasons rather than a table. READ THE STABLE CLAIMS: the two tiers are labelled and a fail-safe is never a health reading; exactly one of five tighter limits is a number and the other four state why not; the derived one is REUSED and therefore cannot have been fitted; and a refusal without its measurement is not an outcome. This record is FALSIFIED the day a tighter limit is raised to make a breach disappear, the day a refusal loses its number, or the day the 384 B candidate's cry-wolf ratio is re-measured near zero and the refusal is not revisited."
---

# 0081 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.7a`: a refused bound carries its measurement

## Context

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` *Registry and mechanical enforcement* requires the
local registry to be **itself finite**:

> Each registry must itself be finite: begin with schema-versioned metadata declaring
> positive maximum data-record count, total file bytes, and raw JSON bytes per record;
> impose portable fail-safe ceilings as well as the adopter's tighter limits. Arrays need
> finite cardinalities, scalar fields need byte limits, identifiers need closed domains,
> and unknown fields fail closed.

`docs/live-doc-registry.json` had **none of it**. `schema` was the bare string
`anvil-live-doc-registry/1`, and not one of its seven other top-level keys was a limit —
so the doctrine's minimum-fail item 2 (*malformed, oversized or over-populated
control-plane metadata, record, scalar or array*) had **no subject to check against**,
over a file that had reached **285,229 B**. That is the gap `-2.7` measured and split on.

The difficulty is not writing the checker. It is that **four of the five dimensions
cannot honestly be given an ANVIL-derived number**, and this repository forbids the two
ways out of that: `.19`, [`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md)
and [`0036`](0036-readme-landing-page-restoration.md) §(c) forbid minting a bound from
today's population or fitting one to current size, while
[`0076`](0076-a-bounded-shard-set-must-be-allowed-to-grow.md) forbids reusing a bound by
analogy rather than by contract property. A registry that declared five confident numbers
would have violated one rule or the other four times over.

## Decision

### (a) TWO TIERS, LABELLED — because a quarantine boundary quoted as a target is the doctrine's own named error

The doctrine's sentence is *"portable fail-safe ceilings **as well as** the adopter's
tighter limits"*, and it says elsewhere, of ceilings, that one *"is a quarantine boundary,
not evidence that content below it is healthy."* So each dimension declares **which tier
its number belongs to**, and the block says in its own words that a fail-safe carries no
health claim.

- **`fail_safe`** — portable, deliberately **not** derived from ANVIL. `portable` is what
  the doctrine's own word means, and **inventing a derivation for a portable constant
  would be a worse claim than stating the constant**. Its job is to refuse a runaway or
  corrupted control plane before anything reads it.
- **`tighter_limit`** — ANVIL's own, where one is derivable from a **reader** or
  **resource** property. Where it is not, the entry says so **with the measurement**.

**One fail-safe is not arbitrary and says so:** `max_record_bytes` is **262,144**, the
observed hard single-read refusal ceiling this repository already measures as
`live_doc_inventory.READ_LIMIT_BYTES`. The checker **imports that name rather than
re-typing the number**, so the two cannot drift, and the property reads in one sentence:
*a record a reviewer cannot be handed in one read is past the fail-safe.*

### (b) ONE TIGHTER LIMIT IS DERIVED, AND IT IS REUSED SO THAT IT CANNOT HAVE BEEN FITTED

`record_bytes` = **32,768 B**, reused from
[`0070`](0070-a-pointer-file-is-bounded-by-its-section-set.md) via `0076` and
[`0080`](0080-a-monotone-front-door-sheds-its-lookup-set-first.md) §(b) — the **third**
subject to take this number, and each time on `0076`'s test: *a bound is reused when the
**contract property** matches, not when the subject does.*

`0070` sized it from **one-call readability**: the bound exists so a reader can always
take the unit in full, in one read. A registry record is exactly that unit — one
surface's complete declaration is what a reviewer opens to audit that surface, and is in
fact how every record in this file has been read. The **subject** differs (a record is not
a file); the **contract property** is identical.

**Reuse is what makes the number un-fittable.** The largest record today is **35,349 B**.
Any number chosen here would have been open to the charge that it was picked to sit just
above that; a number derived *before this subject existed* cannot have been.

**So exactly one record is over, and it is entered as debt rather than waived.** The
doctrine admits a surface already past a target at first adoption *"only with its exact
measured baseline, named remediation owner, deadline or ordered frontier, and unchanged
ceiling"* — all four are present, the owner is `-2.41`, and `.17` forbids the alternative.

### (c) THREE REFUSALS, EACH CARRYING ITS NUMBER — a refusal is an outcome, not a gap

`0068` refuses an operation whose subject cannot be entered; `0075`'s precedent is that a
**decline carrying its measurement is a result**. Applied here:

| Dimension | Verdict | What decided it |
|---|---|---|
| `records` | `inapplicable` | The record set is **monotone and product-scoped** — one record per governed surface, added as the project grows, never removed. A fixed count bound says *"this project may govern N documents and no more"*, which is the sentence `surfaces[0].limits.file_count` already refused at `.16b2`. `0076` §(1) is the general form: a **fixed** partition cannot bound a **monotone** set. Refusing here **re-applies a landed ruling**, it does not mint an exemption. |
| `file_bytes` | `inapplicable` | The file's size is the product of the two dimensions above plus the control plane. An independent third number is a **second mechanism** for a job the first two already do (`feedback_full_factorization`) and would drift against them in silence. |
| `array_items` | `inapplicable` | **Measured:** of 36 arrays the largest **is `surfaces` itself**, whose cardinality `records` already governs; every one of the other 35 holds at most **5** items and projects a set with its own authority elsewhere (registered doctrine ids, a lifecycle class's requirement names, tracked paths). Minting a cardinality for those bounds a **copy** instead of its source ([`0033`](0033-shadow-enumeration-classification.md)). |

### (d) THE FOURTH REFUSAL IS THE ONE TO READ: A REUSE TESTED AND REFUSED ON ITS CRY-WOLF RATE

`scalar_bytes` is `refused_on_measurement`, and the candidate was **384 B** — this
repository's own per-field budget, `0070`'s, restated as `docs/TASK_TREE.md`'s row
contract. It is the obvious reuse and it is available for free.

**Applied to this registry it flags 191 of 1,259 live scalars — 15.2 %.** That is the
cry-wolf rate that gets a gate deleted along with its real coverage, which is exactly why
`frontier_integrity.py`'s designed fifth assertion was **dropped** at `-2.28` and why
`0080` §(a) refused the *first letter* boundary.

**But the rate is the symptom, and the measurement also shows the cause — which is the
transferable half.** A resume-pointer field holds **one value**; the doctrine *requires* a
registry record to carry *"auditable audience/role/rationale"*, derivations, rejected
candidates and honest limits. **Prose is the specified content of a registry field, not
overflow into it.** So the contract property does **not** match, and reusing 384 here would
be reuse by **analogy** — which `0076` forbids in the same sentence that authorizes reuse
by property.

**The order of discovery is worth stating, because it is the wrong way round and still
worked:** the rate was measured first and the contract mismatch was found while explaining
it. A measurement that merely says *"too noisy"* leaves the door open to tuning the
threshold; a measurement that explains **why the property is wrong** closes it. The
fail-safe tier still bounds every scalar, so the refusal costs no coverage that was ever
real.

### (e) THE SCHEMA VERSION MOVES, AND THE BUMP IS LOAD-BEARING

`record_keys.unknown` is now `fail_closed`: a record key the control plane does not name
is a **breach**, not ignored data. That is a compatibility break for any producer, which is
what a schema version is for — so `anvil-live-doc-registry/1` becomes `/2`, and the version
string is itself the **first closed domain the checker enforces**, so an unrecognized
registry is refused outright rather than half-read under assumptions that no longer hold.

**Honest limit, stated rather than discovered later.** Fail-closed is a **visibility**
guarantee, not an impossibility: an author who adds a key *and* declares it in the same
commit passes, because that is what a closed schema is. What it buys is that the addition
appears in the diff as an explicit widening of the contract instead of arriving as data
nobody declared.

### (f) THREE EXIT CODES, NOT TWO — the `.10d` input discharged by construction

    0  every registry-validity leg holds
    1  a NAMED breach
    2  an INSTRUMENT FAULT or a tripped floor

`-2.7` reproduced the inherited defect live: `live_doc_inventory.py` raises an unhandled
`FileNotFoundError` when `git ls-files` reports a path not in the worktree and exits **1**
— *the same code a real residual breach uses* — with a traceback. §4(2) requires an
explanation on breach and a traceback explains nothing; worse, a caller reading only the
exit code cannot separate *"the repository is non-compliant"* from *"the instrument fell
over"*. `TOOLBOX.md` §6 records what that conflation cost `control_markdown_tables.sh`.

**It is discharged by construction rather than by care:** every read goes through a helper
that converts an `OSError` into a **named** fault, and `main()` converts *any* unexpected
exception into exit 2 with a named message. Self-test row **`E1`** pins the direction that
matters — an empty `surfaces` array is a **fault**, never a silent pass.

## Consequences

- **The registry is now a checkable document.** Minimum-fail item 2 has a subject; items
  covering closed domains, a missing owner/lifecycle/limit, and a forbidden persisted path
  are asserted for the registry as data. **Nothing about any surface's *compliance* with
  its declared limits is asserted** — that is `-2.7b`'s, and the two must not both grow a
  ceiling comparison.
- **`limits.kind` becomes a closed declared domain of four**, and that is what makes
  `-2.7b`'s central trap enumerable rather than a matter of memory: ceiling semantics
  differ per value — `fixed_aggregate` at `limits.ceiling`, `authority_governed` at
  `limits.per_part.ceiling`, `operation_bounded` under `limits.containment.<requirement>`
  — so a leg that reads one path checks a third of the registry while printing a confident
  zero.
- **`-2.41` exists because a check demanded it.** The debt's `remediation_owner` is
  *resolved* against the node-id domain rather than read, so the debt could not be entered
  until the owning leaf existed — and the leg **fired on this record's own author**, exit 1
  on the first live run. `MEMORY_ARCHITECTURE.md`'s *a named owner that names nothing* is
  now mechanical here rather than editorial.
- **A named input is handed to `-2.8` rather than left to be discovered**, on `0080`
  §(e)'s precedent: `scripts/check_doctrines.sh` invokes every registered check as
  `bash "${script}"`, so a `.py` cannot be registered directly — `-2.8` supplies a shim or
  teaches the driver to dispatch on extension.
- **Honest limit.** Everything above bounds the registry **as a document**. It says nothing
  about whether a declaration is *true* — whether a surface's ceiling is the right ceiling,
  or whether the surface sits inside it. `-2.7b` owns the second question and **nothing at
  all owns the first**, which is stated here rather than left to look covered.

## What this decision does NOT license

1. **It does not license raising a tighter limit to make a breach disappear** (`.17`). The
   `record_bytes` debt baseline may fall and may never rise; `-2.41` may not pay it by
   moving the number.
2. **It does not license minting a bound.** 32,768 B is reused on the contract property. A
   different number requires a derivation from a **reader** or **resource** property, never
   from the record count or the worst record — `.19`, `0068`, `0036` §(c).
3. **It does not license a bare `inapplicable`.** Every refusal above carries the
   measurement or the landed ruling that decided it, and the checker **fails** a refusal
   with no reason. A refusal that cannot be falsified is not an outcome.
4. **It does not license quoting a fail-safe as a health reading.** Every one of the five
   sits below 14 % of its portable ceiling and that fact means nothing about containment.
5. **It does not license treating `fail_closed` as impossibility** — §(e)'s honest limit is
   part of the ruling, not a caveat attached to it.
6. **It does not license asserting any surface's compliance here.** A leg added to this
   file that compares an actual against a *surface's* declared ceiling belongs to `-2.7b`,
   and adding it in both places is the second mechanism `feedback_full_factorization`
   forbids.
