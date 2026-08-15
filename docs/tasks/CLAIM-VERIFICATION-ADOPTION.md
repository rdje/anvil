# CLAIM-VERIFICATION-ADOPTION: adopt the fifth portable architecture — what "checked" means before a number is published

## Metadata

- Tree ID: `CLAIM-VERIFICATION-ADOPTION`
- Status: `active`
- Roadmap lane: Workflow / claim verification — the fifth portable architecture
- Created: `2026-08-15`
- Last updated: `2026-08-15`
- Owner: repo-local workflow — opened on an **owner directive** carried in the session startup
  prompt (`§17`): *"Please adopt this new policy … CLAIM_VERIFICATION.md, if not done already, if
  not already adopted."*

## Goal

Adopt `CLAIM_VERIFICATION.md` as this repository's definition of *"checked"*, to the standard the
four architectures already here were adopted to: read the standard, measure this repository against
it, decide what is mechanized and what is deliberately left as prose, and record the honest gap.

## Non-Goals

- Restating the standard. It is a portable document with its own authority; a copy here would be
  the shadow [`0033`](../decisions/0033-shadow-enumeration-classification.md) repairs by deletion.
  Point at it, never mirror it.
- Minting a twelfth doctrine reflexively. `feedback_full_factorization` applies: several of the
  standard's legs are **already** owned here (`DOCTRINE_ENFORCEMENT.md` §6.1's *earned, not ticked*
  is leg 3 in another vocabulary; `0047`'s negative-control rungs are leg 2's *make the control go
  RED*). What is genuinely unowned must be established before anything is registered.
- Retro-applying it to landed records. Layer B is not rewritten (`0038`, `0031`); a past claim is
  corrected **additively** or not at all.

## Acceptance Criteria

- The standard is read in full and its overlap with the four existing architectures is **measured**,
  not assumed — for each of its three legs, the mechanism here that already owns it, or `unowned`.
- Its §7 adoption checklist is run against this repository, and each item lands a **result**, not an
  intention.
- Whatever is mechanized is registered in `scripts/check_doctrines.sh` or explicitly declined with
  the reason, per `DOCTRINE_ENFORCEMENT.md` §5.
- The residue — every leg this repository does **not** satisfy — is stated in the standard's own
  publishing format (§4: *a claim with a named gap is usable; a claim with a hidden gap is the
  defect*), rather than discovered by the next reader.

## Task Tree

- ID: `CLAIM-VERIFICATION-ADOPTION`
  Status: `active`
  Goal: `Adopt the fifth portable architecture and record its honest residue.`
  Children: `CLAIM-VERIFICATION-ADOPTION.1`

- ID: `CLAIM-VERIFICATION-ADOPTION.1`
  Status: `pending`
  Goal: `Measure this repository against the standard's three legs and its §7 checklist, then decide what is mechanized, what is already owned, and what is declined — with the residue named.`
  Acceptance: `THE SEED MEASUREMENT IS ALREADY TAKEN AND IT IS THIS SESSION'S OWN WORK, which is what makes this leaf a measurement rather than a reading. On 2026-08-15 three findings were surfaced to the owner and then AUDITED against the standard after the fact; the audit found one arithmetic error and two over-claims (see LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2's Verification Log, the 2026-08-15 AMENDMENT row). Scored against the three legs: FINDING 1 (the lane census) passes leg 1 (a tracked re-runnable producer, scripts/lane_frontier_census.py) and leg 2 (16 rung-R1 rows including a sweep that a constant cannot pass, and both directions of the sealed-tree trap), and is PARTIAL on leg 3 -- the producer is tracked but NOTHING WATCHES THE NUMBER, because -2.30 ruled it an instrument rather than a gate. That is a legitimate ruling and it is ALSO a named leg-3 gap; the standard requires it stated, and until now it was disclosed only as "not a gate". FINDINGS 2 AND 3 FAIL LEG 3 OUTRIGHT: the mktemp census and the corruption archaeology were ad-hoc shell, so their producers exist only in a transcript -- section 7 item 3's own breach ("anything there that produced a published number"), and TOOLBOX.md section 9 already carries the local form of that rule ("promote anything that outlives the slice"). Two published findings therefore rest on instruments a reader cannot re-run. THAT IS THE ADOPTION'S FIRST CONCRETE DEBT and it is this leaf's, not a future one's. WHAT MUST BE MEASURED, NOT ASSUMED: the overlap. DOCTRINE_ENFORCEMENT.md section 6.1's "a box is EARNED, not ticked" is leg 3 in another vocabulary; 0047's rung table is leg 2's "make the control go RED"; the derived-constant rule (section 5B) is what ENUMERATION-PARITY already does for list pairs and what --debt/--partitions do for registry numbers. So the standard may be MOSTLY OWNED HERE ALREADY -- and if so the adoption is a mapping plus a small residue, which is a RESULT and must be recorded as one rather than dressed up as a new mechanism. Test it leg by leg and report the count. THE AUDITOR'S ASYMMETRY (section 4) APPLIES TO THIS LEAF ITSELF and is the trap most likely to catch it: any re-derivation performed here that disagrees with a landed number carries the HEAVIER burden of proof, because it has been run once while the thing it contradicts has at least been read. The eleven-versus-eight Phase-family correction of 2026-08-15 was published BEFORE its competing hypothesis was tested (whether the census drops phase trees rather than ROADMAP.md over-counting families); the hypothesis was tested afterwards and the correction held -- 7 phase trees plus a Phase 5b follow-on plus a second Phase 4 tree = 9 trees over 8 families, with Phases 0-3 carrying no tree at all -- but the ORDER was wrong and that is the datum, not the conclusion. WHAT IT MAY NOT DO: it may not copy the standard into this repository (0033), may not mint a doctrine before the overlap is measured (feedback_full_factorization), may not claim adoption on a reading alone -- section 7 asks for five executed sweeps and each owes a number -- and may not quietly repair the two leg-3 breaches without recording that they were published first. VERIFY WITH: a per-leg overlap table with a named owner or `unowned` for each, the five section 7 sweeps each carrying a measured result, the two untracked producers either promoted to scripts/ or their findings explicitly re-labelled as not-durable, and check_doctrines.sh all 11 PASS (or 12, if and only if the overlap measurement shows a genuinely unowned subject).`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `CLAIM-VERIFICATION-ADOPTION.1` | `pending` | The only leaf. The seed measurement is already taken — this session's own three findings, scored against the three legs, with **two leg-3 breaches** found in work that had already been published. |

## Decisions

- `2026-08-15`: **Registered as its own tree rather than a leaf of `DOCTRINE-ENFORCEMENT-ADOPTION`.**
  Each portable architecture this repository adopts has its own tree, and this standard is the
  **fifth**, sibling to the doctrine-enforcement one rather than inside it: that standard asks
  *"is this rule enforced?"*, this one asks *"is this number earned?"* — the question that comes
  first, since a gate built on an unverified measurement enforces the wrong thing precisely.
- `2026-08-15`: **The directive was missed at ramp-up and that is recorded rather than absorbed.**
  `§17` arrived in the session startup prompt beside `§14`–`§16`, all four of which were acted on
  except this one. It is **not self-enforcing**: unlike every doctrine in
  `scripts/check_doctrines.sh`, a policy referenced only from a startup prompt has nothing watching
  it, which is how it survived a full session under a green driver. That is this repository's own
  *rule-nothing-checks* anti-pattern applied to the instructions themselves.

## Open Questions

- Does the standard's **claim tag** (§5A) belong here at all? This repository publishes numbers
  inside task-leaf `Verification:` fields, which are prose by design and deliberately ungated
  (`COMMIT.md` item 2). A grep-able inline tag may be a genuine addition or may be a second
  mechanism for what the Verification Log already does — `.1` must measure before deciding.

## Blockers

- None. The standard is readable, the seed measurement is taken, and nothing gates this leaf.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-15` | `CLAIM-VERIFICATION-ADOPTION` | Registration only. `CLAIM_VERIFICATION.md` read in full at its source path; `git grep -i` over this repository for prior adoption; `bash scripts/check_doctrines.sh`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/frontier_integrity.py`; `python3 scripts/live_doc_inventory.py --classify`; `python3 scripts/gen_task_index.py`. | **The directive was outstanding and untracked: `git grep -i` returns ZERO tracked files mentioning claim verification**, so `§17`'s *"if not already adopted"* had never been answered. Registered so the class is owned per [`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(f). **Nothing is claimed adopted by this commit** — the tree exists, the seed measurement is written down, and `.1` owes the overlap table and the five §7 sweeps. All **11** doctrines PASS; index-frontier **0 drift**; frontier **0 violations**. **Registering the tree re-priced the registry, and that side effect is disclosed rather than absorbed:** `docs/tasks/`'s measured p90 multiplicand went **15 → 14**, so `--partitions` demanded the target follow **23,552 → 22,528 B**, the implied density **65.8 → 64.7** and the unreachability bound **137,472 → 133,632 B** — a fixpoint of three iterations, each named by the mode rather than guessed. It also took **4 rows** of `control_partition_declarations.sh` (`A`/`B`/`E`/`V1`), all reporting `negative_control.sh` **exit 9 — the mutation never landed** rather than a false verdict; repointed, and the class registered as further evidence at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.26`. **And it surfaced a control that was ALREADY RED at `814e182`:** `control_authority_declarations.sh` measured **26 passed / 2 failed** on the unmutated tree before this commit — `G2b`/`G2f` pinned `docs/decisions/` `index_entries` at **68** against a live **70**, stale since `0069`/`0070` landed. Repointed; the suite is **31/0** and **28/0**. Nothing had observed it, these controls being deliberately outside the driver. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `CLAIM-VERIFICATION-ADOPTION.1` | `CLAIM-VERIFICATION-ADOPTION.1 — the fifth architecture, registered on a missed directive` | **Registration only — `.1` stays `pending` and is NOT completed by this commit.** The subject names `.1` because `.githooks/commit-msg` requires a `<TREE>.<step>` id, and the id **resolves**: the node record lands in this same commit, so it is in the domain `gen_task_index.py` publishes at this tree state — `-2.1`'s precedent, and the shape `WORK-UNIT-ID-DOMAIN-GAP.1` exists to examine. Opened on owner directive `§17`, missed at ramp-up on `2026-08-15` and found when the owner asked whether it had been applied. |

## Changelog

- `2026-08-15`: Created on owner directive `§17`, after `git grep -i` measured **0** tracked files
  mentioning the standard. Seeded with this session's own three findings scored against the three
  legs — **two of them fail leg 3**, their producers being ad-hoc shell rather than tracked scripts.
