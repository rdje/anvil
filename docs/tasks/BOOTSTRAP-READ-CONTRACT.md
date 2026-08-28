# BOOTSTRAP-READ-CONTRACT: the mandatory session-bootstrap read is ~3.2× a full context window, so no session has ever satisfied it

## Metadata

- Tree ID: `BOOTSTRAP-READ-CONTRACT`
- Status: `done`
- Roadmap lane: Workflow / gate quality — session recovery
- Created: `2026-08-02`
- Last updated: `2026-08-28` (`.2` done — the tree is complete)
- Owner: repo-local workflow

## Goal

`SESSION_BOOTSTRAP.md` §1 instructs every session to *"Read every live doc, in this order, **in
full**"*, and §2 to *"Walk **every** source file under `src/`, every test under `tests/`, and every
example under `examples/`."* Both are stated as preconditions: *"No code or doc change may happen
until you have read and understood all three."*

**Measured `2026-08-02` at `089566b`, before registering:**

| Mandate | bytes | ≈ tokens |
| --- | --- | --- |
| §1 live docs (9 files) + `book/src/*.md` (31 chapters) | 5,499,811 | ~1.37 M |
| §1's "if any tree is `active`, read the linked file too" — `docs/tasks/*.md` (84 trees) | 3,238,704 | ~0.81 M |
| §2 walk every `.rs` (95,473 lines) | 3,933,732 | ~0.98 M |
| **total** | **12,672,247** | **~3.17 M** |

A 1 M-token context holds roughly 4 MiB. **§1 alone exceeds a full context window** at ~1.37 M
tokens, before a single task tree is opened, before the source walk, and before any work.

So the contract is **unsatisfiable by construction**, and has been for some time. Every session
either reads a fraction and proceeds, or spends its entire context on the read and has none left to
work with. The first is what actually happens, and **nothing observes it** — which makes this an
instance of the rule `UNGATED-PRACTICE-AUDIT.1` measured (`0e4654f`):

> *a practice survives where its output is a by-product of work the author is already forced to do.*

Bootstrap-read completeness is a by-product of nothing. No commit is blocked by it, no gate reads it,
and the only evidence a session ever produces is its own claim to have done it — precisely the
self-ticked box `DOCTRINE_ENFORCEMENT.md` §6.1 says must never be the proof.

**It gets worse monotonically, and that is the part that makes it a defect rather than a
curiosity.** `CHANGES.md` (2.64 MB) and `DEVELOPMENT_NOTES.md` (1.13 MB) are **append-only by
explicit design** and are **68 %** of §1's live-doc mass. Every commit made under this workflow moves
the contract further out of reach. `SESSION_BOOTSTRAP.md` already hedges for exactly one of them
(*"`CHANGES.md` (most recent entries at minimum)"*) and for none of the others.

## Non-Goals

- **Not a proposal to shrink or truncate the append-only files.** `CHANGES.md` and
  `DEVELOPMENT_NOTES.md` are append-only by owner direction and `0031` forbids rewriting history.
  The defect is in the *read contract*, not in the files.
- **Not the file-size question.** [`OVERFLOW-DESTINATION-INSTRUMENTATION`](OVERFLOW-DESTINATION-INSTRUMENTATION.md)
  already owns *"which overflow destinations are unmeasured"* and already names all five of these
  files. That tree is **PAUSED and must not be resumed without an owner nudge**. This tree's subject
  is disjoint: whether the **mandated read** is achievable, which is a property of
  `SESSION_BOOTSTRAP.md`, not of any file's size. Stated here so the boundary is explicit rather
  than discovered later.
- **Not a mandate to gate this.** Whether anything should *check* that a bootstrap happened is `.2`'s
  question, and decision [`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)
  prefers *removing the need* over *watching harder*. **"Recorded acceptance" is a legitimate
  outcome.**
- **No `src/` change.** Workflow/docs only ⇒ DUT byte-identical.

## Acceptance Criteria

- `.1` states, with a denominator, what a session **can** read in a working budget, and proposes a
  bootstrap contract that is **achievable as written** — a tiered read (what is mandatory, what is
  on-demand, what is derived) rather than an aspiration. It must say what is **lost** by not reading
  each demoted item, measured rather than asserted.
- Any revision to `SESSION_BOOTSTRAP.md` must keep the property that made the current text valuable:
  a cold session reaching *"the same operational state as the session that just ended."* A shorter
  contract that loses recovery fidelity is a worse defect than a long one nobody follows.
- `.2` decides whether anything watches bootstrap compliance, and states the by-product alternative
  considered **before** proposing a gate.
- The `MEMORY_ARCHITECTURE.md` §5 READ path — *"A resume reads A + one unit of B + a few C records —
  never a monolith"* — is treated as the **already-correct answer** that `SESSION_BOOTSTRAP.md`
  contradicts. Reconciling the two is `.1`'s core task; they are two mechanisms for one job
  (`feedback_full_factorization`).

## Task Tree

- ID: `BOOTSTRAP-READ-CONTRACT`
  Status: `done`
  Goal: `The session-bootstrap contract is achievable as written, and a session that follows it reaches full operational state.`
  Children: `.0` (register the tree), `.1` (design an achievable tiered contract), `.2` (decide whether anything watches it),
  `.3` (reconcile the *second* read contract carried by the six harness bootstrap pointers — measured
  at `.1`, registered rather than absorbed), `.4` (name the ruling at the point of collision — a
  *third* contract exists, carried by a session's own start-up instructions, which is owner-owned and
  in no tracked file, so it is reconciled by pointing rather than by editing)

- ID: `BOOTSTRAP-READ-CONTRACT.0`
  Status: `done`
  Goal: `Register this tree: the session-bootstrap read contract is unsatisfiable as written, so a session cannot both follow it and reach operational state.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, and docs/TASK_TREE.md carries its row. Declared 2026-08-27 at WORK-UNIT-ID-DOMAIN-GAP.1b under decision 0106 (a), which reserves segment 0 for the registration event; the node records an act that already happened and changes no other node.`
  Verification: `Registered 2026-08-02; the owner directive answering the tree's question was recorded on the same id 2026-08-07, and .1 measures what the replaced text cost. Four commits carry this id: the registration, the owner directive, and two hash backfills.`
  Commit: `BOOTSTRAP-READ-CONTRACT.0 — register the unsatisfiable session-bootstrap read contract`

- ID: `BOOTSTRAP-READ-CONTRACT.1`
  Status: `done`
  Goal: `Replace the unsatisfiable "read everything in full" precondition with a tiered contract that is achievable in a real session budget, without losing recovery fidelity.`
  Acceptance: `Encodes the 2026-08-07 owner directive as its design principle: the contract is SCOPED TO THE WORK IN HAND, not a shortened universal list, and its sufficiency test is understanding the subject of the change rather than covering a corpus. States the working budget it designs against and where that number comes from. Classifies EVERY item currently mandated by SESSION_BOOTSTRAP.md §1/§2 into mandatory / on-demand / derived, and for each demotion states what a session loses, measured. Must reconcile with MEMORY_ARCHITECTURE.md §5, which already prescribes a bounded read and is the mechanism this contract duplicates and contradicts. Must NOT resume OVERFLOW-DESTINATION-INSTRUMENTATION.`
  Verification: `Contract rewritten to three tiers in SESSION_BOOTSTRAP.md; design recorded in docs/decisions/0049. Budget DERIVED (0036 §(c) / 0040 §(c) method): demonstrated-sufficient fixed read 114,689 B = 2.73% of a 4 MiB window at 13c9cdf, doubled and rounded to the next binary round number => 256 KiB = 262,144 B, which that tier filled to 43.8% — a cap that lands with ~55% headroom is a bound, not a description. After this commit the tier is 120,178 B = 2.87%, 45.8% of budget, and the record's reverify expects that post-landing figure rather than the flattering one. Every §1/§2 item classified with its demotion loss measured at 13c9cdf; see the Verification Log row for the full set.`
  Commit: `f9e1c61`

- ID: `BOOTSTRAP-READ-CONTRACT.2`
  Status: `done`
  Goal: `Decide whether bootstrap compliance should be watched, and by what.`
  Acceptance: `States the by-product route considered before any gate is proposed. A self-reported read is the self-ticked box DOCTRINE_ENFORCEMENT.md §6.1 disqualifies, so a "check" here would have to be structural or it is decorative. Recorded acceptance is a legitimate outcome. Must carry the two inputs .1 hands it: SESSION_BOOTSTRAP.md is a 0040 class-B1 surface (bounded by a stated contract, and PAID AGAIN on every compaction via the PostCompact hook), so it is a legitimate cap subject that .1 deliberately did not cap; and the only readable trace of a bootstrap is the author's own claim, which §6.1 disqualifies before the question is asked.`
  Verification: `DONE — A SPLIT VERDICT, AND THE SPLIT IS THE ANSWER: the READ is not watched and the CONTRACT is. (a) THE READ HALF IS RECORDED ACCEPTANCE, and the disqualification comes before the question rather than after a design attempt: the only trace a session leaves of what it read is its own claim, which DOCTRINE_ENFORCEMENT.md §6.1 rules out as proof, and no repository artifact records a read. That is 0047 candidate C and UNGATED-PRACTICE-AUDIT.3 s structural disqualification, not a cost judgement, so nothing here watches it and this leaf does not pretend to. (b) THE BY-PRODUCT ROUTE WAS CONSIDERED FIRST AND TESTED RATHER THAN ASSUMED, per .1 s rule that a practice survives where its output falls out of work the author must do anyway. It FAILS for the half that IS observable: two separate leaves — UNGATED-PRACTICE-AUDIT.6 and BOOTSTRAP-READ-CONTRACT.3 — each had to prove six-body parity with a THROWAWAY script, so the proof is a by-product of nothing and survives only while an author remembers. (c) WHAT IS ACTUALLY WATCHABLE IS THE CONTRACT S SINGULARITY, which is .3 s handoff: .3 deleted a second read contract that had accreted in the six surfaces a session reads FIRST, and nothing prevented a third. TWO LEGS ADDED TO MEMORY-ARCH, not a thirteenth doctrine (feedback_full_factorization, the ruling -2.16b1 already made): this check already owns these six files and already loops over them. Assertion 11 — every pointer names the read contract, so it cannot be silently ORPHANED, which is the state .3 found at 0 of 6. Assertion 12 — all six BODIES, the file minus the title line Group C permits, are byte-identical, which DOCTRINE_ENFORCEMENT.md §8 Group C has required in prose since it was written and NOTHING had ever checked. (d) CRY-WOLF MEASURED BEFORE SHIPPING, by replaying EVERY commit that ever touched one of the six — the sample is total, since a file s state changes only in a commit that touches it: 6 revisions, parity held in 6, so these legs fire on nothing this repository has ever done. That is the opposite of the 11.6 %-false-fail candidate UNGATED-PRACTICE-AUDIT.2 declined on exactly this test. (e) THE FLOOR IS ON THE COMPARISON, NOT THE VERDICT: two empty extractions are equal and would report identical, so each body is floored at BOOTSTRAP_BODY_MIN_BYTES and the DENOMINATOR is asserted — fewer than two comparable bodies is an extractor failure reported as one. (f) THE CEILING IS STATED RATHER THAN GLOSSED: nothing asserts a pointer carries no reading LIST. It is a lexical predicate over prose — the one class DOCTRINE_ENFORCEMENT.md §9 says this registry structurally cannot see — and an author re-adding a list could leave the disclaimer sentence standing beside it, making it a self-tick. CONTROLLED AT RUNG R1 THROUGHOUT (0047), five new rows B1-B5 in scripts/control_memory_sections.sh, every one an in-process rebinding with no perl substitution that can fail to match and no exit 9: B1 an unrouted contract FIRES; B2 a token the pointers DO carry stays SILENT — the pair that proves the parameter is read rather than a constant matched; B3 a set with two genuinely different bodies FIRES; B4 THE ROW TO READ, two pointers with identical bodies under DIFFERENT TITLES stay SILENT, which is what proves Group C s title exemption is applied rather than assumed; B5 an unreachable body floor reports EXTRACTOR failure rather than parity. 25/25 PASS, 16 fires-row needles held against the compliant baseline. ONE REGRESSION CAUGHT BY ANOTHER TOOL S FLOOR, RECORDED BECAUSE THE SHAPE GENERALIZES: making the file list swept by wrapping the array literal in an if-else indented it out of scripts/live_doc_inventory.py s BOOTSTRAP_ARRAY_RE, which anchors the assignment at column 0 — the derivation that lets the live-document universe see .cursorrules and .windsurfrules at all. Six inventory modes went red with parsed 0 entries — the extractor is broken, not the repository, which is the floor doing its job — and the repair is to apply the override AFTER the literal rather than around it. AN ARRAY THAT ANOTHER TOOL READS AS TEXT HAS A SHAPE, NOT ONLY A VALUE. THE DOCTRINE RECORD WAS AT ITS CEILING AND THE ENTRY WAS CUT TO FIT, NOT THE CEILING RAISED: docs/doctrines/memory-arch.md had 14 lines and 1,106 B of headroom against a 272-line / 23,552 B per-part ceiling, a first draft needed 2,343 B, and it was rewritten to 1,059 B pointing at the fuller account here. bash scripts/check_doctrines.sh 12/12 PASS; scripts/check_markdown_tables.sh clean. Docs plus two workflow scripts; no src/, tests/ or examples/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.`
  Commit: `this commit`

- ID: `BOOTSTRAP-READ-CONTRACT.3`
  Status: `done`
  Goal: `Reconcile the SECOND mandatory-read contract — the one carried by the six harness bootstrap pointers — with the tiered contract .1 landed.`
  Acceptance: `Measured at .1 and recorded in 0049 §(c): the six pointers (AGENTS.md, CLAUDE.md, GEMINI.md, .cursorrules, .windsurfrules, .github/copilot-instructions.md — identical bodies) mandate a 7-item list of 801,434 B whose intersection with SESSION_BOOTSTRAP.md §1 is EXACTLY TWO files (README.md, MEMORY.md); none of them routes to SESSION_BOOTSTRAP.md at all, which is reachable only from README.md's closing line; and the list mandates the 694,469 B DERIVED KNOWLEDGE_MAP.md in full, against its own standard's §7 lookup contract and §1 statement that the map may be skipped entirely. The repair must be R1 repair-by-deletion (0033) — route to the one contract, do not restate a second list — and must respect two hard constraints: DOCTRINE_ENFORCEMENT.md §8 Group C requires the six BODIES stay identical (title lines may differ), and scripts/check_memory_architecture.sh asserts each file names README.md AND MEMORY_ARCHITECTURE.md. Negative-control the check both ways before and after.`
  Verification: `DONE — R1 REPAIR-BY-DELETION, AND THE FIRST ACT WAS TO RE-DERIVE THE ACCEPTANCE RATHER THAN EXECUTE IT. THREE OF THE FOUR FIGURES THIS LEAF WAS REGISTERED ON HAD MOVED, AND ONE ARGUMENT WAS SPENT. Measured at 48d7e35: the pointer list is 171,576 B, not 801,434 — 4.7x smaller, and the whole difference is KNOWLEDGE_MAP.md going 694,469 -> 4,275 B at LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5a/.5b2/.5c2 (1,085,719 -> 555,072 -> 317,916 sharded -> 4,206), after which 0078 removed the id-keyed catalog. So the acceptance clause "against its own standard s §7 lookup contract" is SPENT: SESSION_BOOTSTRAP.md Tier 3 now directs a session to open the map "the whole file, in one call". What survives of it is narrower and still real — the pointer mandated the map UNCONDITIONALLY AT BOOTSTRAP where the contract enters it ON A QUESTION. The intersection is FIVE files, not two, because .1 replaced the very §1 the two was measured against. ONE CLAIM DID NOT MOVE AND IT IS THE ONE THE REPAIR WAS FOR: none of the six routed to SESSION_BOOTSTRAP.md, so a session s first read pointed away from the only contract governing its read. THE REPAIR: the seven-item imperative list is deleted and replaced by one routing sentence naming the entrypoint pair and SESSION_BOOTSTRAP.md, plus the disclaimer that keeps it deleted — "take no reading list from this file". EVERY DESTINATION PROVED SURVIVING BEFORE IT MOVED, per MEMORY_ARCHITECTURE.md §6: KNOWLEDGE_MAP.md and knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md in README.md s canonical table and SESSION_BOOTSTRAP.md Tier 3; DOCTRINE_ENFORCEMENT.md, TOOLBOX.md and MEMORY.md in README.md s table and Tier 1; the scratch clause, the task-tree clause, docs/decisions/, COMMIT.md and scripts/check_doctrines.sh all KEPT VERBATIM — they are routing, not a read mandate, and 0054 §(d) placed the .cache/scratch/ default here deliberately as the earliest-read surface. THE SURFACE SHRANK, which is what a repair-by-deletion should do: bodies 732 -> 699 B, files 756/757/757/737/737/758 -> 725/726/726/706/706/727 B, every one below the 778 B warning milestone and the 1,024 B health target, widest line 699 B against a 768 B max-line target. WRITTEN AS ONE BODY AND REGENERATED INTO SIX FILES, never six hand-edits — the shape UNGATED-PRACTICE-AUDIT.6 records as how the set silently forks — and the six bodies RE-PROVED byte-identical afterwards, all hashing eaa4d66ec68d9bc3, up from a baseline of cff4f0be0067b189. NEGATIVE-CONTROLLED BOTH WAYS, BEFORE AND AFTER, four rows through scripts/negative_control.sh so no mutation can silently no-op: (A) a pointer loses README.md -> FIRES, check exit 1, before and after; (A2) a pointer loses MEMORY_ARCHITECTURE.md -> FIRES, exit 1; (B) a LENGTH-PRESERVING prose edit, sandboxes -> scratches -> SILENT, exit 0, before and after. Length-preserving deliberately, per TOOLBOX §6: a shorter file can move a verdict for a reason unrelated to the claim. THE PORTABLE INSTRUCTION IS AMENDED, NOT ONLY THE INSTANCE, because the defect is structural: DOCTRINE_ENFORCEMENT.md §8 Group C said points at README.md + MEMORY_ARCHITECTURE.md + TOOLBOX.md + this file, and a stub that names files is one verb away from mandating them. It now says routes to the entrypoint pair and the project s read contract, and enumerates nothing further, with the measured account beside it. INCIDENTAL REPAIR, RECORDED RATHER THAN QUIET: this record s own reverify was DEAD — it sized a list containing CHANGES.md, retired at 0053 on 2026-08-08, so it had raised FileNotFoundError for three weeks while KNOWLEDGE-MAP stayed green, which asserts the field is present and never that it runs (TOOLBOX §8 s stated limit, arriving on the record this leaf depends on). Repaired as a POINTER per 0056 — the retired member is now sized from git, so no future retirement breaks the producer — and it gained the term that keeps this leaf discharged: harness pointers still mandating a reading list, 0 of 6. It agrees with scripts/live_doc_inventory.py --census to the byte (188,467 B / 71.9 %), which matters because that mode PARSES the budget and the F=[...] set out of this very record; the parse was re-checked after the edit. THE ALARM I DID NOT PUBLISH: comparing Tier 1 to .1 s 45.8 % suggested a budget running away at 71.9 %. Running the record s own reverify instead of my derivation showed the opposite — 0099 measured 141.8 % on 2026-08-20 and the containment tree brought it back inside; 71.9 % is the REPAIRED state, and the census prints "within". bash scripts/check_doctrines.sh 12/12 PASS; scripts/check_markdown_tables.sh clean; knowledge-map regenerated in sync at 208 facts / 324 shards. Docs and workflow only; no src/, tests/ or examples/ ⇒ DUT byte-identical, tests/snapshots.rs untouched.`
  Commit: `this commit`
  Note (`.4`, `2026-08-08`): `THERE IS A THIRD READ CONTRACT, and .3 must not close claiming "the" second one is reconciled. The session-start instructions a session is given can mandate reading the roadmap, codebase and book IN FULL — the very contract 0049 replaced. It is NOT one of the six pointers and NOT any tracked file (searched: BWFSC / PNT Loop / pause-signal / guarantor / Batch Workflow / Surfacing Directive match no tracked file and nothing under .claude/; 0049 names BWFSC only as a BUDGET input, never as a competing mandate). So .3's R1 repair-by-deletion CANNOT apply to it — 0041 non-license 1 forbids an agent rewording an owner directive, and there is no file to edit. .4 reconciled it the only available way, by POINTING from SESSION_BOOTSTRAP.md. .3 keeps its scope; this note exists so .3's closure does not read as covering all three.`

- ID: `BOOTSTRAP-READ-CONTRACT.4`
  Status: `done`
  Goal: `Record, AT THE POINT OF COLLISION, that the tiered read contract governs when a session's start-up instructions mandate a broader read — because the ruling existed and the collision did not name it.`
  Acceptance: `FOUND IN THE FIELD, not by a census: a session read SESSION_BOOTSTRAP.md, read the owner's 2026-08-07 directive quoted verbatim inside it, hit a start-up instruction mandating the replaced "read it all in full" contract, and STILL raised the disagreement as an open finding for the owner to rule on — deriving the settlement from 0049's date only after being challenged. THE ROOT CAUSE IS NOT THE RULING BEING ABSENT; IT IS THE RULING BEING ABSENT WHERE THE COLLISION HAPPENS. 0049 settles the read scope, and SESSION_BOOTSTRAP.md carries the directive — but neither says what to DO when the instructions in hand disagree, so the session is left to adjudicate, and adjudicating a settled owner decision is 0041 §(e)'s failure. Repair must be R1 (remove the need, 0047): one block in SESSION_BOOTSTRAP.md — Tier 1, therefore re-injected verbatim after every compaction by the PostCompact hook, i.e. present at every point the read plan is formed — stating that the disagreement is EXPECTED and ADJUDICATED, that disclosing which tiers were read stays correct while asking whether the contract applies does not, and WHY the reconciliation is by pointing rather than editing (the instructions are owner-owned and untracked; 0041 non-license 1). Must NOT reword or restate the owner directive, and must NOT re-open 0049. Cost against the Tier 1 budget must be reported, since 0049 §(a) derived that budget from this file's own size.`
  Acceptance-note: `Deliberately NOT a doctrine check. The event leaves no repository trace — the collision happens in a session's reasoning — so a gate has nothing to read, the same structural disqualification 0047 candidate C established for negative controls and UNGATED-PRACTICE-AUDIT.3 for the piped-exit-status fault. E1 discovery is the only layer that can act here, and its ceiling is stated rather than glossed.`
  Verification: `DONE — R1, one block in SESSION_BOOTSTRAP.md's contract section, where the read plan is formed. THE MEASURED INSTANCE IS THIS SESSION and it is recorded rather than generalised: the agent read the file, read the verbatim owner quote, and still surfaced the conflict as a "Finding for your review" — then, challenged, mis-attributed ownership of it to .3, whose goal covers the SIX HARNESS POINTERS and not an untracked owner-typed instruction. Both errors trace to the same absent sentence. SEARCHED BEFORE ASSERTING, rather than assuming the surface was untracked: BWFSC / PNT Loop / pause-signal / guarantor / Batch Workflow / Artifact Cleanup / Surfacing Directive match NO tracked file, and nothing under .claude/ carries them; the single BWFSC hit is 0049 using it as a budget input ("a session performs a batch, not one leaf"), never as a competing mandate — so 0049 borrowed a concept from the start-up instructions while never recording that they carry a rival §0. THE PRECEDENT WAS ALREADY IN THE FILE and is followed rather than invented: "## When in doubt" resolves exactly one pair (MEMORY.md vs git log, trust git log); this adds the pair that was missing. TIER 1 COST REPORTED AND MEASURED, NOT ASSERTED, per 0049 §(a) deriving the budget from this file: SESSION_BOOTSTRAP.md 9,978 -> 11,731 B (+1,753 B, +17.6 %), so Tier 1 moves 120,178 -> 121,931 B = 2.90 % of a 4 MiB window and 46.5 % of the 256 KiB budget, up from 45.8 % — headroom 53.5 %. THE FIRST DRAFT OF THIS FIELD ASSERTED 9,709 -> 11,205 (+1,496) AND WAS WRONG IN BOTH TERMS, recorded rather than quietly fixed because it is the same fault the leaf is about: 9,709 was copied from 0049's post-landing figure, which is a DATED measurement the file has since grown past (9,978 today), and the delta was estimated rather than run. A number carried forward from a record is as stale as the record; `git show HEAD:file | wc -c` is one command. NO CAP EXISTS ON THIS FILE and none is invented here; the number is reported because 0049 reported its own. NOT re-opening 0049: the read scope is unchanged, no tier moved, and the block adds a CONFLICT RULE, not a read requirement. bash scripts/check_doctrines.sh green on all 10; scripts/check_markdown_tables.sh clean. Docs-only; no src/ ⇒ DUT byte-identical.`
  Commit: `this commit`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `BOOTSTRAP-READ-CONTRACT.2` | `done` | **Done `2026-08-28` — a SPLIT verdict, and the split is the answer.** The **read** is recorded acceptance: its only trace is a self-report, which §6.1 disqualifies *before* the question. The **contract's singularity** is now watched — `MEMORY-ARCH` assertions 11 and 12, so the read contract cannot be orphaned and the six bodies cannot fork. Cry-wolf measured over **every** revision that ever touched a pointer: **6 of 6** compliant. Controlled by `B1`–`B5`. |
| — | `BOOTSTRAP-READ-CONTRACT.3` | `done` | **Done `2026-08-28` — R1, and three of the four figures it was registered on had moved first.** The pointer list is deleted and routed to `SESSION_BOOTSTRAP.md`; the surface **shrank** (bodies 732 → 699 B, all six re-proved identical); `DOCTRINE_ENFORCEMENT.md` §8 Group C amended so the portable instruction stops inviting the defect. `KNOWLEDGE_MAP.md` had gone **694,469 → 4,275 B**, which spent one acceptance clause outright — recorded rather than executed as written. |
| — | `BOOTSTRAP-READ-CONTRACT.4` | `done` | **Found in the field `2026-08-08`, and it exposed a THIRD read contract.** The ruling existed; the **collision** did not name it, so a session adjudicated a settled owner decision instead of applying it. R1: one block in `SESSION_BOOTSTRAP.md` (Tier 1 ⇒ re-injected after every compaction) saying the disagreement is expected and adjudicated. Reconciliation is by **pointing**, never editing — the instructions are owner-owned and in no tracked file. |
| — | `BOOTSTRAP-READ-CONTRACT.1` | `done` | Tiered contract landed in `SESSION_BOOTSTRAP.md`; design and measurements in [`0049`](../decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md). |

## Decisions

- `2026-08-02` (registration): **Registered rather than mentioned in passing.** The standing
  directive is that a defect is handled only when a tree owns it
  ([`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md)). This one is
  especially prone to being lost, because the only session positioned to notice it is one that has
  just failed to satisfy it — and that session has every incentive to move on.
- `2026-08-02` (registration): **Measured before registering, with a denominator.** *"The bootstrap
  is long"* is an impression; **12.7 MB against a ~4 MiB context, ~3.2×** is a scope. The ratio is
  what makes this a contract defect rather than a request for more discipline.
- `2026-08-02` (registration): **Ownership search run, not assumed.** Four trees mention
  `SESSION_BOOTSTRAP.md` (`DATED-COUNT-SWEEP-EXEMPTION`, `LIVE-DOC-CODEBASE-ALIGNMENT`,
  `OVERFLOW-DESTINATION-INSTRUMENTATION`, `RESUME-POINTER-CONTRACT`); none owns its **read
  contract**. `RESUME-POINTER-CONTRACT` is `closed` with its hypothesis measured **false** and must
  not be reopened without new evidence; `OVERFLOW-DESTINATION-INSTRUMENTATION` owns file *size* and
  is **paused**. So this is a first mechanism, not a second.
- `2026-08-02` (registration): **The report that produced this is itself the evidence.** The session
  that registered it had read `README.md`, `MEMORY.md`, `MEMORY_ARCHITECTURE.md`,
  `DOCTRINE_ENFORCEMENT.md`, `TOOLBOX.md`, `COMMIT.md`, `docs/TASK_TREE.md`, the active tree, and the
  two book chapters its leaf touched — and had **not** read `ROADMAP.md`, `CHANGES.md`,
  `DEVELOPMENT_NOTES.md`, `CODEBASE_ANALYSIS.md`, `USER_GUIDE.md`, the other 29 book chapters, or any
  of the 95,473 lines of Rust, in full. It shipped a correct leaf anyway, which is the useful
  datum: the *effective* contract that produces good work is much smaller than the written one, and
  `.1`'s job is to write down the effective one.

- `2026-08-07` (**OWNER DIRECTIVE — this answers the tree's central question**), verbatim: *"read
  whatever is necessary for the new session. The idea is to be knowledgable about what need to be
  worked on, that is, because I find it dangerous to fix something you don't understand."*

  **This is the design principle `.1` must encode, and it settles the tier axis.** The contract is
  **not** a fixed reading list to be shortened; it is **scoped to the work in hand** — a session
  reads what it needs to *understand what it is about to change*, and the sufficiency test is
  comprehension of the subject, not coverage of a corpus. That reframing dissolves the 3.2×
  arithmetic rather than negotiating it: an exhaustive read was never the goal the owner wanted, and
  a session that read all 12.7 MB but did not understand its subject would still be doing the
  dangerous thing this directive forbids.

  **Two consequences `.1` must carry rather than re-derive.** (a) The **danger** named is *fixing
  what you do not understand*, so the mandatory tier is whatever grounds the **specific change**,
  which varies per leaf and therefore cannot be a static list — the current §1/§2 enumeration is the
  wrong *shape*, not merely the wrong *length*. (b) `MEMORY_ARCHITECTURE.md` §5's *"A resume reads A
  + one unit of B + a few C records — never a monolith"* is **already** this directive expressed as a
  read path, which confirms the two mechanisms must be reconciled into one, not balanced.

  **Recorded here rather than only in layer C because it is the acceptance input for `.1`.** It is
  also a standing directive of general scope and should be promoted to a `docs/decisions/` record by
  `.1`, alongside [`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md).
  **Promoted at `.1`** to [`0049`](../decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md),
  verbatim and with the design it settles.

- `2026-08-07` (`.1`): **The budget is derived by the `0036` §(c) / `0040` §(c) method, and the test
  applied is that it must land with headroom.** A cap fitted to what already exists sits at ~100 % of
  itself on the day it lands and can only ever be raised — which is how `MEMORY.md`'s line cap failed
  for two months (`0040`). So: take the **demonstrated-sufficient** fixed read (**114,689 B**, the
  invariant part of what `.0`'s session had actually read when it shipped a correct leaf), double it,
  round up to the next binary round number ⇒ **256 KiB = 262,144 B**, which that tier filled to
  **43.8 %**. The number worth quoting is the complement: **≥ 93.75 %** of the window left for the
  work, an axis the 3.03× contract had none of. **The circularity is real and reported, not
  absorbed:** `SESSION_BOOTSTRAP.md` is itself in Tier 1 and this leaf rewrites it, so the derivation
  uses the **pre-change** state and then states the cost — after this commit the tier is
  **120,178 B (2.87 %, 45.8 % of budget)**, the file having grown **4,277 → 9,709 B** to carry the
  tiers. Quoting only the smaller figure would be fitting the evidence to the conclusion.

- `2026-08-07` (`.1`): **The `PostCompact` hook is what makes the tiering structural rather than
  stylistic, and it was found by reading the repo's own configuration.** `.claude/settings.json`
  re-injects `SESSION_BOOTSTRAP.md` **verbatim** after every compaction, and the file's own text says
  the protocol is *freshly in force*. So the fixed tier is paid **once per compaction cycle**, not
  once per session: a session that compacts *N* times pays it *N+1* times. At **2.73 %** that is
  sustainable; at the old **1.31×** it was not survivable even once. This also classifies
  `SESSION_BOOTSTRAP.md` as a `0040` **class-B1** surface — handed to `.2`, not acted on here.

- `2026-08-07` (`.1`): **Deleting `SESSION_BOOTSTRAP.md` outright was considered and rejected on what
  it destroys.** It is the tempting `0033` R1 repair once `MEMORY_ARCHITECTURE.md` §5 is recognised as
  the same mechanism — but §5 is deliberately **project-agnostic** and names no file in any codebase,
  so deletion would leave nothing saying which file is layer A *here*, what the sanity checks are, or
  that the task-tree doctrine binds immediately on recovery — and it would empty the `PostCompact`
  hook. The merge is therefore by **subordination**: §5 owns the shape, this file owns the binding.

- `2026-08-07` (`.1`): **A second read contract was measured and deliberately not absorbed.** The six
  harness bootstrap pointers mandate a different 7-item list; the intersection with §1 is **exactly
  two files**. Registered as `.3` rather than fixed in-leaf: `COMMIT.md` requires one completed leaf
  per commit, the six files are under a Group-C identical-body constraint, and
  `scripts/check_memory_architecture.sh` asserts content in each of them — three reasons the repair is
  its own unit of work. The residue is **stated, not hidden**: until `.3` lands, one contract is
  correct and the other still names a list.

## Open Questions

- ~~**What is the working budget?**~~ **Answered at `.1`:** **256 KiB = 262,144 B** for the fixed
  tier, derived from the demonstrated-sufficient read × 2 rounded to the next binary round number, and
  landing at **43.8 %** occupancy. Tiers 2 and 3 deliberately carry **no** byte figure — one would be
  fitted, and would re-import the corpus-coverage thinking the contract removes.
- ~~**Is `CODEBASE_ANALYSIS.md` the intended answer to §2 already?**~~ **Answered at `.1`, and the
  answer is "half".** Measured: it names **55 of 55** `src/*.rs` files in **7.44 %** of the source
  mass (13.4× compression), so as an *orientation map* it is complete and §2's walk was indeed a
  second mechanism. It is **not** a substitute for reading the file you are about to change —
  `0039` measured **9 of 13** of its per-file claims stale, every error an under-count — so Tier 2
  requires the touched source **in full, at source level**. The wall-of-text register
  `BOOK-PARAGRAPH-BLOBS.3a` surfaced is a *readability* defect of that file and is not this tree's.
- ~~**Does the mdBook belong in the mandatory tier?**~~ **Answered at `.1` from the file's own text.**
  `SESSION_BOOTSTRAP.md` mandated all 30 chapters in §1 while, four headings later, naming exactly
  three as too load-bearing to edit casually (`core-idea.md`, `non-goals.md`, `why-not-grammar.md`).
  Those three plus `SUMMARY.md` are **20,391 B — 2.7 %** of the book and **0.49 %** of a window, so
  the invariant part is affordable and the rest is subject-scoped through `SUMMARY.md`. The file
  already knew the answer; §1 never used it.
- **Open, and handed to `.2`:** nothing observes whether a session understood its subject, and
  nothing can — the only trace is a self-report, which `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies
  before the question is asked. `.2` must state the by-product route before proposing any gate.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-28` | `.2` | `SPLIT VERDICT. (a) THE READ IS NOT WATCHED and the disqualification is structural rather than economic: the only trace of a read is the session's own claim, which DOCTRINE_ENFORCEMENT.md §6.1 rules out as proof — 0047 candidate C, UNGATED-PRACTICE-AUDIT.3. Recorded acceptance. (b) THE BY-PRODUCT ROUTE WAS TESTED, NOT ASSUMED, and it fails for the observable half: UNGATED-PRACTICE-AUDIT.6 and BOOTSTRAP-READ-CONTRACT.3 each proved six-body parity with a THROWAWAY script, so the proof falls out of nothing. (c) TWO LEGS ADDED TO MEMORY-ARCH rather than a thirteenth doctrine, since this check already loops over these six files: assertion 11, every pointer names the read contract (swept BOOTSTRAP_READ_CONTRACT) so it cannot be ORPHANED, the 0-of-6 state .3 found; assertion 12, all six BODIES byte-identical, which §8 Group C required in prose and nothing had ever checked. (d) CRY-WOLF MEASURED OVER A TOTAL SAMPLE — every commit that ever touched one of the six, since state changes only where a commit touches: 6 revisions, 6 compliant, 0 false fires. (e) FLOOR ON THE COMPARISON, not the verdict: two empty extractions are equal, so bodies are floored and the DENOMINATOR asserted; fewer than two comparable bodies is an extractor failure. (f) CEILING STATED: nothing asserts the absence of a reading LIST — §9's prose class, and self-tickable. FIVE CONTROL ROWS AT RUNG R1, all in-process rebindings: B1 unrouted contract FIRES; B2 a token the pointers DO carry is SILENT (the pair proving the parameter is read); B3 two genuinely different bodies FIRE; B4 identical bodies under DIFFERENT TITLES stay SILENT, proving the title exemption is applied; B5 an unreachable floor reports EXTRACTOR failure. 25/25 PASS, 16 needles held against the compliant baseline. ONE REGRESSION CAUGHT BY ANOTHER TOOL'S FLOOR: wrapping the BOOTSTRAP_FILES literal in an if-else indented it out of live_doc_inventory.py's column-0 anchor and six inventory modes reported parsed 0 entries — the extractor is broken, not the repository. Repaired by applying the override AFTER the literal. An array another tool reads as TEXT has a shape, not only a value. THE DOCTRINE RECORD WAS AT ITS CEILING AND THE ENTRY WAS CUT TO FIT: 14 lines / 1,106 B of headroom, first draft 2,343 B, rewritten to 1,059 B. bash scripts/check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean.` | `.2 done — the read is accepted, the contract is watched` (docs + two workflow scripts; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.3` | `RE-DERIVED BEFORE EXECUTING, AND THAT CHANGED WHAT WAS AVAILABLE TO DO. Measured at 48d7e35, against 0049 §(c) s 2026-08-07 figures: pointer list 801,434 -> 171,576 B; KNOWLEDGE_MAP.md 694,469 -> 4,275 B (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5a/.5b2/.5c2, then 0078); intersection two -> five files, because .1 replaced the §1 the two was measured against. The clause "contraindicated by its own standard" is SPENT — Tier 3 now says open the map whole in one call — leaving the narrower and still-true form: mandated unconditionally at bootstrap where the contract enters it on a question. The one figure that did NOT move is the one the repair was for: 0 of 6 routed to SESSION_BOOTSTRAP.md. REPAIR: seven-item imperative list deleted, replaced by one routing sentence (entrypoint pair + the read contract) and the disclaimer that keeps it deleted. Bodies 732 -> 699 B, files 756/757/757/737/737/758 -> 725/726/726/706/706/727, every one under the 778 B warning and the 768 B max-line target; written ONCE and regenerated into six files, bodies re-proved byte-identical (eaa4d66ec68d9bc3, from cff4f0be0067b189). Every dropped destination proved to survive first (MEMORY_ARCHITECTURE.md §6): the two KM files in README.md s table and Tier 3, DOCTRINE_ENFORCEMENT/TOOLBOX/MEMORY in README.md s table and Tier 1; the scratch, task-tree, decisions, COMMIT.md and driver clauses kept verbatim. FOUR NEGATIVE-CONTROL ROWS via scripts/negative_control.sh, so a no-op mutation cannot read as a silent control: README.md removed -> FIRES (exit 1) before and after; MEMORY_ARCHITECTURE.md removed -> FIRES; a LENGTH-PRESERVING prose edit -> SILENT (exit 0) before and after. PORTABLE INSTRUCTION AMENDED, not just the instance: DOCTRINE_ENFORCEMENT.md §8 Group C no longer tells an adopter to name four files. INCIDENTAL, RECORDED: 0049 s reverify had been DEAD since 0053 retired CHANGES.md on 2026-08-08 (FileNotFoundError, three weeks, KNOWLEDGE-MAP green throughout because it asserts presence and not execution); repaired as a pointer per 0056 by sizing the retired member from git, and it now agrees with live_doc_inventory.py --census to the byte, whose parse of this record s F=[...] set was re-checked after the edit. AN ALARM WITHDRAWN BEFORE PUBLICATION: Tier 1 at 71.9 % of budget looked like runaway growth against .1 s 45.8 % until 0099 s own reverify showed 141.8 % on 2026-08-20 — 71.9 % is the repaired state and the census prints within. bash scripts/check_doctrines.sh 12/12 PASS; scripts/check_markdown_tables.sh clean; knowledge map regenerated in sync, 208 facts / 324 shards.` | `.3 done — the second read contract is deleted, not shortened` (docs/workflow only; no `src/` ⇒ DUT byte-identical) |
| `2026-08-08` | `.4` | `FOUND IN THE FIELD, and the search came BEFORE the assertion. The surface was confirmed untracked rather than assumed: BWFSC / PNT Loop / pause-signal / guarantor / Batch Workflow / Artifact Cleanup / Surfacing Directive match NO tracked file (git grep -lI) and nothing under .claude/ carries them; the ONE hit is 0049 using BWFSC as a budget input ("a session performs a batch, not one leaf"), never as a competing mandate — so 0049 borrowed a concept from the start-up instructions while never recording that they carry a rival read mandate. THE COLLISION IS THEREFORE REAL AND UNOWNED: .3's goal covers the SIX HARNESS POINTERS, all tracked files, so the third contract falls outside it and .3 gained a Note saying so, since a .3 that closed "the second contract is reconciled" would read as covering all three. R1 REPAIR: one block in SESSION_BOOTSTRAP.md's contract section — Tier 1, hence re-injected verbatim by the PostCompact hook, hence present every time a read plan is formed. It follows a precedent ALREADY IN THE FILE rather than inventing one: "## When in doubt" resolves exactly one pair (MEMORY.md vs git log); this adds the missing pair. TIER 1 COST MEASURED: 9,978 -> 11,731 B (+1,753, +17.6 %); Tier 1 120,178 -> 121,931 B = 2.90 % of a 4 MiB window, 46.5 % of the 256 KiB budget (was 45.8 %). THE FIRST DRAFT ASSERTED 9,709 -> 11,205 AND WAS WRONG IN BOTH TERMS — 9,709 was copied from 0049's dated post-landing figure and the delta was estimated; corrected by running git show HEAD:SESSION_BOOTSTRAP.md \| wc -c, and recorded rather than quietly fixed because it is the leaf's own fault class. NOT A DOCTRINE CHECK, and the disqualification is structural: the collision happens in a session's reasoning and leaves no repository trace, so a gate has nothing to read (0047 candidate C; UNGATED-PRACTICE-AUDIT.3). E1 is the only layer that can act, and its ceiling is stated. bash scripts/check_doctrines.sh 10/10 PASS; scripts/check_markdown_tables.sh clean.` | `.4 done — the ruling existed; the collision did not name it` (docs-only; no `src/`, DUT byte-identical) |
| `2026-08-07` | `.1` | `Re-measured at 13c9cdf over the same file set, against a 4 MiB / ~1 M-token window: §1 live docs + book 5,507,558 B = 1.31x a window ON ITS OWN; docs/tasks/*.md 3,252,947; src+tests+examples *.rs 3,933,732 across 68 files; total 12,694,237 B = 3.03x. Append-only share of §1 mass: CHANGES.md 2,644,624 + DEVELOPMENT_NOTES.md 1,134,982 = 68.6%. TIER 1 (fixed) = README + MEMORY + MEMORY_ARCHITECTURE + DOCTRINE_ENFORCEMENT + TOOLBOX + COMMIT + SESSION_BOOTSTRAP = 114,689 B = 2.73% of a window at 13c9cdf; budget 262,144 B, occupancy 43.8%. Re-run AFTER this commit: 120,178 B = 2.87%, occupancy 45.8% — SESSION_BOOTSTRAP.md itself grew 4,277 -> 9,709 B carrying the tiers, so the derivation uses the pre-change state and the +4.7% is reported as the contract's cost rather than absorbed. Per-demotion loss, measured: docs/TASK_TREE.md splits 11,466 B rules (3.8%) vs 288,109 B of 91 index rows (96.2%), mean row 3,166 B, and 0042 measured those rows re-stating 416 of 508 leaves (81.9%) the tree files already hold; CHANGES.md reachable by key — 632 of 709 entries carry **Landed as:**, 459 name a leaf id in the heading; ROADMAP.md per-leaf content already carried by every tree file's own "- Roadmap lane:" field, 84 of 84; CODEBASE_ANALYSIS.md names 55 of 55 src/*.rs basenames at 7.44% of the source mass (13.4x), complete as a map, stale as a substitute per 0039's 9 of 13; book core (SUMMARY + the 3 chapters this file itself names load-bearing) 20,391 B = 2.7% of the book, 0.49% of a window; KNOWLEDGE_MAP.md 694,469 B is derived and lookup-contracted by its own standard §7/§1. Second-contract census: the 6 harness pointers mandate 7 items = 801,434 B = 0.19x window, intersection with §1 exactly {README.md, MEMORY.md}, and none routes to SESSION_BOOTSTRAP.md. No src/ touched.` | `.1 done` (docs/workflow only; DUT byte-identical, tests/snapshots.rs untouched) |
| `2026-08-02` | `.0` | `Measured at 089566b by wc -c over the exact file set SESSION_BOOTSTRAP.md §1/§2 names: §1 live docs + book 5,499,811 B; docs/tasks/*.md 3,238,704 B; src+tests+examples *.rs 3,933,732 B across 95,473 lines; total 12,672,247 B ~ 3.17 M tokens against a ~4 MiB / 1 M-token context. Append-only share of §1 measured separately: CHANGES.md 2,639,128 + DEVELOPMENT_NOTES.md 1,134,982 = 68 % of the live-doc mass, both append-only by design, so the gap widens monotonically. Ownership search run over the four trees naming SESSION_BOOTSTRAP.md and the four whose subject is doc size; none owns the read contract.` | `registered` (docs-only; DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.2` | `BOOTSTRAP-READ-CONTRACT.2 — the read is accepted, the contract is watched` | Docs + `scripts/check_memory_architecture.sh` and `scripts/control_memory_sections.sh` ⇒ DUT byte-identical. Adds `MEMORY-ARCH` assertions 11 and 12 (the read contract is routed to; the six bodies are byte-identical) with control rows `B1`–`B5`, records the read half as accepted, and closes the tree. |
| `.3` | `BOOTSTRAP-READ-CONTRACT.3 — the second read contract is deleted` | Docs/workflow only ⇒ DUT byte-identical. Rewrites the six harness pointer bodies as one routing sentence (`725`–`706 B`, bodies re-proved identical), amends `DOCTRINE_ENFORCEMENT.md` §8 Group C so the portable instruction stops inviting the defect, discharges [`0049`](../decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) §(c) with a dated re-derivation of the three figures that had moved, repairs that record's `reverify` (dead since `0053`), and cards the lesson as [[a-discovery-stub-that-enumerates-becomes-a-read-contract]]. |
| `.4` | `BOOTSTRAP-READ-CONTRACT.4 — name the ruling at the point of collision` | Docs-only ⇒ DUT byte-identical. Adds the conflict-rule block to `SESSION_BOOTSTRAP.md` (Tier 1, +1,753 B measured) and a scope `Note` to `.3` recording that a **third** read contract exists, is owner-owned, and is in no tracked file — so `.3`'s R1 repair-by-deletion cannot reach it and its closure must not read as covering it. |
| `.0` (registration) | `cb24484` — `BOOTSTRAP-READ-CONTRACT.0 — register the unsatisfiable session-bootstrap read contract` | Docs-only; no work leaf executed yet. `.0` is this repo's registration-commit convention, required because `.githooks/commit-msg` rejects a subject naming no leaf. |
| `.0` (owner directive) | `8101dbb` — `BOOTSTRAP-READ-CONTRACT.0 — record the owner directive answering the tree's question` | Recorded the `2026-08-07` directive verbatim and folded it into `.1`'s acceptance. Hash backfilled by `13c9cdf`. |
| `.1` | `f9e1c61` — `BOOTSTRAP-READ-CONTRACT.1 — replace the unsatisfiable bootstrap read with a work-scoped tiered contract` | Rewrote `SESSION_BOOTSTRAP.md` to three tiers; recorded the design and the owner directive in [`0049`](../decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md); registered `.3`. Docs/workflow only. |

## Changelog

- `2026-08-28` (`.2`): **The tree closes on a split verdict, and the split is the answer.** The **read** cannot be watched — a session's only trace is its own claim, which `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies *before* the question is asked — so that half is **recorded acceptance**, which this tree's Non-Goals named as a legitimate outcome from the start. What *is* observable, and what `.3` handed here, is the **contract's singularity**: the six surfaces a session reads first had grown a rival contract once and nothing stopped a second. Two legs join `MEMORY-ARCH` — the read contract must be **routed to** (it was orphaned at **0 of 6**), and the six **bodies** must be byte-identical, which `§8` Group C required in prose and **nothing had ever checked**. **Both decided on measurement:** the by-product route was tested and fails (two leaves proved parity with throwaway scripts), and cry-wolf was measured over a **total** sample — every commit that ever touched one of the six, **6 of 6** compliant. The ceiling is stated rather than glossed: nothing asserts the *absence* of a reading list, that being §9's prose class and self-tickable besides. Controlled at rung R1 by `B1`–`B5`, of which `B4` is the one to read. **A regression was caught by another tool's floor** — making the file list swept indented the array literal out of `live_doc_inventory.py`'s column-0 anchor, and six modes reported *parsed 0 entries* rather than a clean tree; **an array another tool reads as text has a shape, not only a value.**

- `2026-08-28` (`.3`): **The second read contract is deleted rather than shortened — and re-deriving its acceptance before executing it spent one of the four arguments the leaf was registered on.** `0049` §(c) measured the six harness pointers mandating **801,434 B** across seven items, of which **694,469 B** was the derived `KNOWLEDGE_MAP.md`. Re-measured at `48d7e35`: **171,576 B**, because that map went to **4,275 B** at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5a`/`.5b2`/`.5c2` and [`0078`](../decisions/0078-a-proved-duplicate-is-removed-with-a-rule-not-a-smaller-table.md). So *"reading it in full is contraindicated by its own standard"* is **spent** — Tier 3 now says to open the map whole, in one call — and the intersection is **five** files, not two, because `.1` replaced the very §1 the *two* was measured against. **One claim did not move, and it is the one the repair was for:** none of the six routed to `SESSION_BOOTSTRAP.md`, so a session's first read pointed away from the only contract governing its read. Repaired at rung **R1** (`0033`): the imperative list is **deleted**, replaced by one routing sentence naming the entrypoint pair and the read contract plus the disclaimer that keeps it deleted, with every dropped destination **proved surviving first** (`MEMORY_ARCHITECTURE.md` §6). The surface **shrank** — bodies `732 → 699 B`, all six re-proved byte-identical, every file under its warning milestone — written once and regenerated into six files rather than hand-edited six times. **The portable instruction is amended, not only the instance:** `DOCTRINE_ENFORCEMENT.md` §8 Group C told an adopter to *point at four files*, and a stub that names files is one verb away from mandating them. Four negative-control rows, both directions, **before and after**. **One incidental repair, recorded rather than quiet:** `0049`'s own `reverify` had been dead since `0053` retired `CHANGES.md` — `KNOWLEDGE-MAP` asserts the field is *present*, never that it *runs* — so it is repaired as a pointer per `0056` and now agrees with `--census` to the byte. **`.4`'s scope note is honoured:** this discharges the *second* contract only; the third is owner-owned, untracked, and reconciled by pointing.

- `2026-08-08` (`.4`): **A third mandatory-read contract exists, and it was found by a session tripping over it.** `0049` settled the read scope on the owner's `2026-08-07` directive and `SESSION_BOOTSTRAP.md` carries that directive verbatim — yet a session read both, hit start-up instructions mandating the replaced *"read it all in full"* contract, and **raised the disagreement as an open finding for the owner to rule on**, deriving the settlement from `0049`'s date only after being challenged. **The root cause is not an absent ruling; it is a ruling absent from the point of collision** — nothing a session reads while forming its read plan said *"settled"*, so it adjudicated, and adjudicating a closed owner decision is `0041` §(e)'s failure. Repaired at rung **R1**: one block in `SESSION_BOOTSTRAP.md`, which the `PostCompact` hook re-injects verbatim, so it is present at *every* point a read plan is formed — following the precedent already in that file (*"## When in doubt"* resolves `MEMORY.md` vs `git log`; this adds the missing pair). The surface was **searched, not assumed**: the instructions live in no tracked file and nothing under `.claude/`, and `0049` names `BWFSC` only as a *budget* input — so it borrowed a concept from those instructions while never recording that they carry a rival mandate. Reconciliation is therefore by **pointing**, never editing: `0041` non-license 1 forbids an agent rewording an owner directive. `.3` keeps its scope and gains a `Note`, because a `.3` closing *"the second contract is reconciled"* would read as covering all three. Tier 1 cost measured at **+1,753 B** (46.5 % of the 256 KiB budget, from 45.8 %); the draft's asserted figures were wrong in both terms and are corrected in the open.

- `2026-08-07` (`.1`): The unsatisfiable *"read every live doc, in full"* precondition is replaced by
  a **work-scoped, three-tier** contract, encoding the owner directive as its design principle: the
  read is scoped to the change in hand and its sufficiency test is **understanding the subject**, not
  covering a corpus — so the **3.03×** arithmetic dissolves rather than being negotiated down. Fixed
  tier measured **114,689 B = 2.73 %** of a window against a **derived** budget of **256 KiB**
  (43.8 % occupancy — headroom is the test that it bounds rather than describes). Every §1/§2 item
  classified with its demotion loss measured. Two questions the tree flagged as hardest answered from
  the repository's own text: `CODEBASE_ANALYSIS.md` is a **complete map and a stale substitute**
  (55/55 files, but `0039`'s 9-of-13), and the book's invariant core is the **three chapters
  `SESSION_BOOTSTRAP.md` itself already forbade editing casually** — §1 mandated thirty while the
  same file knew which three mattered. Reconciled with `MEMORY_ARCHITECTURE.md` §5 by
  **subordination**, not balance. Design recorded in
  [`0049`](../decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md). New leaf `.3` registered
  for a **second** read contract found while classifying — the six harness bootstrap pointers mandate
  a different list whose intersection with §1 is **exactly two files**, and none of them routes here
  at all. `OVERFLOW-DESTINATION-INSTRUMENTATION` **not** resumed; no cap set on any file.

- `2026-08-02`: Created from a measurement taken while executing `BOOK-PARAGRAPH-BLOBS.3c`, when the
  startup checklist forced the question *"did I actually read all of that?"* and the honest answer
  was no. Measured rather than confessed: the mandated read is **12.7 MB ≈ 3.17 M tokens against a
  ~1 M-token context — about 3.2×** — and **§1 alone exceeds a full context window** before any task
  tree or source file is opened. **68 %** of the live-doc mass is two files that are append-only by
  design, so the contract recedes with every commit. Nothing observes bootstrap completeness, which
  makes it a fresh instance of `UNGATED-PRACTICE-AUDIT.1`'s rule: it is a by-product of nothing.
  Scoped away from file size — [`OVERFLOW-DESTINATION-INSTRUMENTATION`](OVERFLOW-DESTINATION-INSTRUMENTATION.md)
  owns that and is **paused** — and explicitly **not** a mandate to gate.
