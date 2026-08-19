# Doctrine Enforcement Architecture

A portable, **project-agnostic** standard for turning written rules ("doctrines") into
**mechanically enforced** ones — so compliance is *provable and re-checkable*, never a
"trust me" claim. Drop the kit (§8) into any repository and a non-compliant change cannot
land: a local git hook blocks it, and CI makes it un-mergeable.

> **👉 Adopting this in your project? THIS is the only document you need to follow.** Go straight to
> **§8 — The portable replay manifest**: copy the core files (Group A), adapt a handful of knobs
> (Group B), add your harness's bootstrap pointer (Group C), run the 3 setup commands. Sections 1–7
> are the rationale + the check-script contract; §9 is the honest limits; §10 is the live ANVIL
> instance.

> One-line thesis: **a doctrine that is not mechanically checked is not enforced — it is a
> suggestion.** The fix is to pair every doctrine with a deterministic check, run all checks
> from one registry/driver, and gate commits + CI on it.

This file is the **4th portable architecture** ANVIL adopts, alongside the three it already had:

| # | Portable architecture | Owns | Standard |
|---|---|---|---|
| 1 | **Task-trees** | per-unit work memory (goal/frontier/acceptance/verification) | `docs/TASK_TREE.md` |
| 2 | **Memory-architecture** | durable harness-agnostic agent memory (4 layers) | `MEMORY_ARCHITECTURE.md` |
| 3 | **Knowledge-map** | a retrieval layer over fact cards | `knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md` |
| 4 | **Doctrine-enforcement** | turning every rule into a mechanically-gated check | **this file** |

All four are **project- and harness-agnostic**: a project backed by Codex, Claude Code, Gemini, or
a human adopts each by replaying its standard. This one is the sibling of `MEMORY_ARCHITECTURE.md` —
that standard mechanizes the *memory* doctrine; this one generalizes the *same E1→E4
defense-in-depth* to **every** doctrine. The enforcement is **git-level** (hooks + CI), so it fires
identically no matter which harness made the commit.

---

## 0. How to use this file

1. Read it once. Adopt the **check-script contract** (§4) and the **driver+registry** (§5).
2. Copy the agnostic kit (§8): the driver, one example check, the hook, the CI step.
3. For each doctrine you want enforced, write a `check_<doctrine>.sh` and register it.
4. Run the three setup commands (§8). From then on, non-compliance fails fast (hook) and cannot
   merge (CI).

If you remember one rule: **route every doctrine to a check, register it, gate on the driver.**

---

## 1. The problem

Most doctrines live as prose (a README section, a decision record, a code comment). Prose is
**discoverable but not enforceable** — an agent or human can read it and still ignore it, and
nothing catches the violation until much later (or never). The two failure modes:

- **"Trust me" compliance** — a change claims it followed the rule; no artifact proves it.
- **Silent drift** — a rule erodes one exception at a time because nothing re-checks it.

The cure is not more prose. It is to make the **compliant path the gated path**: every doctrine
gets a check that *re-derives the truth from the repository*, and the gates run that check.

---

## 2. The core idea

> **doctrine = a rule + a deterministic check that exits nonzero on any breach.**

Once a doctrine has such a check, enforcement is mechanical:

- one **driver** runs every registered check and reports per-doctrine PASS/FAIL (§5);
- the **git hook** runs the driver (fast local gate, E3);
- **CI** runs the *same* driver (un-bypassable backstop, E4).

The check is the single source of truth for the rule; the prose doc explains *why*, the check
decides *whether*.

---

## 3. The three check archetypes (pick one per doctrine)

Every mechanizable doctrine fits one of three shapes. Pick by what makes the proof real.

| Archetype | The check… | Proof strength | Cost / where to run | ANVIL example |
|---|---|---|---|---|
| **Structural** | re-derives an invariant from the tree (allowlist match, file presence, lockstep/derived-artifact sync) | a fact about the files — cannot be faked | cheap → pre-commit | "the Knowledge Map is regenerated + staged + in sync"; "`MEMORY.md` is ≤ the line cap and the bootstrap pointers route correctly" |
| **Oracle (re-run)** | re-EXECUTES a deterministic tool at fixed inputs (fixed seeds / golden inputs) and asserts the result | strongest — a fabricated claim does not reproduce | may be heavy → defer to CI / local | "`tests/snapshots.rs` byte-identical reproducibility at the canonical seeds"; "`tool_matrix --<surface>-gate` is downstream-clean with `coverage_gaps = []`" |
| **Evidence (artifact)** | requires a re-checkable artifact for an action that cannot be re-derived (e.g. *how* a finding was diagnosed) — pasted tool output in a tracked location, ideally with the cited command re-run | medium → strong (strong when the cited command is re-run) | cheap (presence) / heavy (re-run) | "a code change records its validation (named checks + downstream results) in the owning task leaf's Verification Log" |

Rule of thumb: prefer **structural** (cannot be faked) → then **oracle** (re-run beats trust) →
use **evidence** only where the thing being enforced is an *action/process* that leaves no other
re-derivable trace. For evidence checks, make them as oracle-like as possible (re-run the cited
command) so they are not bypassable by pasting fake output.

---

## 4. The check-script contract (precise — this is what makes it portable)

A doctrine check is **any executable** that obeys this contract. Get this right and any project,
any language, can add doctrines that "just work" with the driver.

1. **Exit code is the verdict.** `exit 0` ⟺ the doctrine holds; **any nonzero** ⟺ a breach.
2. **Explain on breach.** On nonzero, print a human-actionable message to **stderr** (what broke,
   where, how to fix). On pass, stay quiet or print one OK line.
3. **Deterministic.** Same repository state → same verdict. No clocks, no network, no randomness
   (or pin the seed). This is what lets the gate be trusted and CI re-run it.
4. **Reads the repository (+ `git`), mutates nothing** (a *derive-and-stage* step — like
   regenerating the Knowledge Map — is allowed but must be idempotent and explicit).
5. **Scope-aware where relevant.** A check about a *change* should look at the staged set
   (`git diff --cached --name-only`) or an explicit range, and **exempt** changes it does not
   govern (e.g. a code-only doctrine exempts pure-docs / workflow commits) — so it never blocks
   unrelated work.
6. **Self-contained + path-agnostic.** Resolve the repo root from the script's own location
   (`ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"`); reference repo-relative paths only.
7. **Fast, or deferred.** If a check is too slow for pre-commit, keep it in the registry but mark
   it CI-only (run the cheap structural proxy locally, the full oracle in CI / locally per
   `COMMIT.md`).

A check that obeys (1)–(7) is portable: the driver does not care what it checks or how.

---

## 5. The registry + driver (the general enforcer)

One driver owns the list of doctrines and runs them all. The **registry is the source of truth**
for "which doctrines are enforced by what"; a human-readable manifest (§10) mirrors it.

- **Registry**: a list of `id | what-it-proves | path/to/check.sh`.
- **Driver**: runs every check (collecting *all* results, not stopping at the first failure),
  prints a per-doctrine report, and exits nonzero iff any failed. It also **meta-checks** that
  every registered check exists and is executable — so a registry entry can never be a dangling
  promise.
- **Adding a doctrine** = write a `check_*.sh` obeying §4 + add one registry line. Nothing else.

ANVIL ships the driver at [`scripts/check_doctrines.sh`](scripts/check_doctrines.sh). The
acceptance-checklist template that an ANVIL code change must satisfy — and the catalog of ANVIL's
own diagnostic tools — lives in [`TOOLBOX.md`](TOOLBOX.md).

---

## 6. The "reasoned-from-evidence" pattern (process made checkable)

The hardest doctrine to enforce is a *process* ("you validated the change and reasoned from the
evidence"). You cannot read an author's mind — so reframe it into something mechanical:

> **A correct change is one whose documented cause→fix→effect (or build→validate→accept) chain
> REPRODUCES under independent re-execution.**

Mechanize it as a **two-signal evidence check** (the procedure made checkable):

1. **DIAGNOSIS / BUILD signal (WHY+WHERE)** — the change names the tool that *located and explained*
   the issue (a `--trace` excerpt, an `analyze` support cone, a downstream rejection trace) or the
   construction it adds.
2. **VERIFICATION signal (effect)** — the change records the *measured* result (named `cargo`
   checks, the relevant `tool_matrix` gate going `coverage_gaps = []`, a REJECT→PASS, byte-identical
   determinism across the canonical seeds) in the owning task leaf's Verification Log — the sole
   live-doc evidence surface since `CHANGES.md` was retired at decision `0053`, which is why that
   leaf is written in full rather than summarized.

The gate requires **both**. The **oracle leg** then re-runs the cited deterministic commands (in CI
/ locally per `COMMIT.md`): a fabricated chain will not reproduce, so it fails. At that point the
distinction between "reasoned" and "fabricated" collapses — *a reproducible chain is, operationally,
a correct change.*

### 6.1 A box is EARNED, not ticked (self-ticking is not proof)

A checklist `[x]` an author writes is a **claim**, not proof. So **ticking must never be the proof;
the oracle re-run is.** Three legs, in increasing strength:

1. **Presence (cheap, local hook):** the box exists / the mandatory live-doc is staged with the
   code change. Catches "forgot the step." Self-tickable — necessary, not sufficient.
2. **Evidence-shape:** the change co-occurs with a string only the real tools emit (a downstream
   verdict, a coverage-gap-free report, a snapshot result). Raises the cost of faking.
3. **Oracle re-run (un-fakeable, CI / local gates):** the gate **re-executes the deterministic
   oracle** — e.g. a "NO DRIFT" box is *earned* only when `cargo test` (incl. `tests/snapshots.rs`),
   the relevant `tool_matrix --<surface>-gate`, and `mdbook build` reproduce green.

Therefore: every gated box **must cite a NAMED, re-runnable oracle** so CI (or the local
`COMMIT.md` gate) can re-run exactly that and *earn* the box independently of the tick. **Honest
limit:** leg 3 lives at CI (E4) and at the local matrix run; if those are skipped, the un-fakeable
re-run only happens at the next gate run.

---

## 7. Enforcement layering (E1→E4 — defense in depth)

Same model as `MEMORY_ARCHITECTURE.md` §9. Each layer catches what the last misses.

- **E1 — Discovery.** The doctrine is unmissable: named in the entrypoint docs (`README.md`,
  `TOOLBOX.md`, `docs/decisions/`), and (for an agent harness) re-injected at session start / on
  the relevant tool use via hooks. Discovery alone is *not* enforcement.
- **E2 — Self-check.** Each `check_*.sh` (the single source of truth for one doctrine) + the driver.
- **E3 — Git hook.** `.githooks/pre-commit` runs the driver; a non-compliant tree cannot commit
  locally. *Honest limit:* a local hook can be `--no-verify`'d or skipped if `core.hooksPath` is
  not set — it catches the common case cheaply; it is **not** the backstop.
- **E4 — CI.** The **same** driver runs server-side (`.github/workflows/ci.yml`); `--no-verify`
  cannot reach it, so a non-compliant branch **cannot merge**. This is the un-bypassable layer —
  *only as strong as CI actually running.*

To land non-compliant work, an author would have to defeat all four — and E4 cannot be defeated
from a clone.

---

## 8. The portable replay manifest (any project, any harness — "it just works")

Reproducible by replay: the **exact list of artifacts** a project copies/writes and the **three
commands** it runs. Path-agnostic and copy-pasteable, exactly like `MEMORY_ARCHITECTURE.md` §9.1.

### A — CORE, copy VERBATIM (project- and harness-neutral)
| Artifact | Role |
|---|---|
| `scripts/check_doctrines.sh` | the registry+driver — runs every check, reports, exits nonzero on any breach |
| `scripts/check_task_tree_ownership.sh` | reference SCOPE-AWARE check (the code-change work-record/verification gate) |
| `.githooks/pre-commit` | E3 local gate: regenerate derived artifacts, then run the driver |
| `.githooks/commit-msg` | E3: require an identifier-shaped work-unit (task-tree leaf) id in the subject |
| `DOCTRINE_ENFORCEMENT.md` | this standard |
| `TOOLBOX.md` | the project's own debug-toolbox catalog + the **acceptance-checklist template** a code change must satisfy |

### B — ADAPT (the only project-specific knobs)
- `scripts/check_doctrines.sh`: edit the `DOCTRINES=(…)` array (your doctrine ids → your check scripts).
- `scripts/check_task_tree_ownership.sh`: the "what counts as a code change" path globs + the work-record path the change must co-stage.
- `TOOLBOX.md`: your project's own diagnostic tools + the required checklist boxes.
- which heavy checks are CI-only vs pre-commit.

### C — DISCOVERY, one bootstrap pointer per harness (all IDENTICAL content; each points at `README.md` + `MEMORY_ARCHITECTURE.md` + `TOOLBOX.md` + this file)
`AGENTS.md` (Codex / Amp / common), `CLAUDE.md` (Claude Code), `GEMINI.md` (Gemini CLI),
`.cursorrules` (Cursor), `.windsurfrules` (Windsurf), `.github/copilot-instructions.md` (Copilot).
Ship whichever harnesses your team uses; keep their **body** identical (each may
carry its own title line — ANVIL's five differ only there, measured
`2026-07-31`). Cite doctrine provenance by **owner + date**, never by one of these
files: a rule that binds every author must not appear to rest on what a single
harness was told.

### D — OPTIONAL harness hooks (a bonus where supported — NOT required for enforcement)
`.claude/settings.json` (Claude Code `SessionStart`/`PostCompact`/`PreToolUse` reminders).
Harnesses without a hook system rely on Group C discovery + the git-level enforcement (A), which is
harness-neutral. The reminders only *nudge*; the gate is what *enforces*.

### E — PER-PROJECT, write your own
- `scripts/check_<doctrine>.sh` per doctrine (the §4 contract) + one registry line in the driver.
- `docs/decisions/<NNNN>-<directive>.md` for the human "why".

### The three commands (once)
```bash
chmod +x scripts/check_*.sh
git config core.hooksPath .githooks          # activate the local gate (E3)
# add ONE line to your CI pipeline (E4):  bash scripts/check_doctrines.sh
```

**Harness-agnostic guarantee.** The ENFORCEMENT (A) is git-level: `.githooks/pre-commit` + CI run
`check_doctrines.sh` regardless of whether the commit came from Codex, Claude Code, Gemini, or a
human. DISCOVERY (C) is per-harness via the bootstrap pointer files. So a project gets the **same**
four-layer gate — non-compliant work lands only by defeating all four, and E4 cannot be defeated
from a clone.

---

## 9. Honest limits (state them; do not over-claim)

- **Local hooks are bypassable** (`--no-verify`, unset `hooksPath`). CI is the real backstop; if CI
  is paused, enforcement is only as strong as the next CI / local gate run.
- **E4 is the layer nothing in the repository can read, and that is STRUCTURAL rather than an
  unwritten check** — decision [`0057`](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md).
  The clause above is measured there rather than left in the abstract: ANVIL's un-bypassable layer
  **had not been green since at least `2026-06-24`** — seven weeks, **three unrelated defects**
  stacked behind it — and none was found by a gate. The reason no gate can find it is §4(3) itself:
  a check must be deterministic and **network-free**, while CI's verdict is a property of a *run*,
  lives behind an API, changes without the tree changing, and does not exist for an unpushed commit.
  Re-derive rather than believe it — `grep -lE 'gh api|curl |wget |https?://[a-z]'` over every
  registered check returns nothing. `WORKFLOW-PARSE` narrows the *"CI cannot start"* class to empty;
  the *"CI runs and its verdict is never read"* class is untouched. **The strength and the blindness
  are one fact:** CI is authoritative *because* it runs outside the clone, which is exactly why the
  clone cannot read it.
- **Evidence-presence / co-staging can be gamed** by staging an empty live-doc edit — *unless* the
  check re-runs the cited command (the oracle leg). ANVIL's code-scoped check
  (`TASK-TREE-OWNERSHIP`) is a **structural, scope-aware co-staging proxy** at pre-commit; the
  un-fakeable oracle legs are the `cargo`/`tool_matrix` gates (`COMMIT.md` + CI). **It stands
  alone since decision `0053`**, its sibling `CODE-CHANGE-EVIDENCE` having been retired with the
  file it asserted — which narrows the pre-commit proxy layer to one check and makes the oracle
  leg proportionally more load-bearing. Stated here rather than left to be discovered.
- **A check cannot prove intent / understanding** — only that the *artifacts and oracles reproduce*.
  That reproducibility is the point.
- **A "does the doc name every id" check can pass VACUOUSLY**, and it does so exactly where it is
  needed most. Its strength is inversely proportional to how ordinary its ids are as *words* in the
  document being checked — and ids are most ordinary in the very document that documents them.
  Measured in this repo (`2026-07-31`, decision `0037`): **3 of `ENUMERATION-PARITY`'s 10 coverage
  sites passed with the checked enumeration deleted outright**, because `verilator` / `yosys` /
  `sharing` / `state` are ordinary vocabulary in the chapters that list them; the sites that survived
  the probe did so on an accident of vocabulary (`MEMORY-ARCH`, `README-GROWTH` appear nowhere but
  their list). **The general acceptance test for any coverage-shaped check is therefore: delete the
  subject and re-run it.** A check that still passes with the thing it checks removed is checking
  nothing — and per §6.1 it is *manufacturing* the confidence, not earning it.
  **Repaired** at `LIVE-DOC-REGISTRY-SHADOWS.3`: each site marks its enumeration with an invisible
  inline HTML-comment fence carrying the set id, the check reads only inside it, and a **missing
  fence is a hard failure** — so the predicate cannot silently degrade back to whole-file matching.
  The marker names **no members**, so it is not itself a shadow. Two limits stay stated: the check is
  **coverage, not exact parity** (a fence that must enclose prose-bearing list items is not
  losslessly extractable, and nothing is ever retired here anyway), and **a fence must contain the
  enumeration and nothing that merely mentions its ids** — commentary inside a fence re-imports the
  vacuity at fence scale, which is how this repo's own honest-limit paragraph produced the single
  wrong pass in a 98-control sweep.
- **NOTHING HERE READS A CLAIM PUBLISHED IN PROSE, and that is where this repository's own
  standard was actually breached.** Every registered check above is structural or oracle-backed
  over *files, fields, paths and parses*; none reads an assertion inside a sentence. Measured
  rather than conceded in the abstract: after `CLAIM_VERIFICATION.md` was adopted (`0071`),
  **three** violations of it landed inside one session, **all** in layer-C decision prose, and
  **zero** were caught by a mechanism — each was caught by the owner asking whether the claim
  was stood behind, which is §1's *"trust me"* compliance arriving through the one surface the
  registry cannot see. The narrowest class was then measured and **deliberately left ungated**
  ([`0075`](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md)): a
  candidate discriminator over **18** interval claims fires **3** times — **1** real defect,
  **2** cries — and gives **opposite verdicts to two verbatim copies of one sentence**, so it
  is reading a claim's neighbours rather than the claim. The general form, and the cheap test
  for any predicate over prose: **find a claim published twice and check both copies get the
  same verdict.** `scripts/prose_interval_census.py` makes the class visible; it is an
  instrument, not a gate, and nothing re-runs it.
- **Goal is expensive-and-visible non-compliance, not literal impossibility** — defense in depth,
  not a single unbreakable wall.

---

## 10. The live ANVIL instance (this repo's registry)

The reference deployment. Enforced by [`scripts/check_doctrines.sh`](scripts/check_doctrines.sh)
via [`.githooks/pre-commit`](.githooks/pre-commit) (E3) + CI
([`.github/workflows/ci.yml`](.github/workflows/ci.yml), E4). Adopted by the
`DOCTRINE-ENFORCEMENT-ADOPTION` task tree (decision `0026`).

| Doctrine | Archetype | Check | Proves |
|---|---|---|---|
| `MEMORY-ARCH` | structural | `scripts/check_memory_architecture.sh` | the durable 4-layer memory-architecture invariants (`MEMORY_ARCHITECTURE.md` §9): `MEMORY.md` line **and byte** caps + required fields, bootstrap pointers route correctly, `docs/decisions/` index in sync. **Why two axes:** a line cap bounds a *projection* of a file, and content flows into the axis nobody measures. Measured at `OVERFLOW-DESTINATION-INSTRUMENTATION.2` (decision `0040`): after the 50-line cap landed (`2d01e8e`, `2026-06-05`, truncating 2,399 lines / 306,099 B to 19 / 1,227 / **64 B-per-line**), the line count went 19 → 50 and **stopped** while bytes went **×16.6** and density **64 → 406 B/line** against `README.md`'s 65 — the cap binding perfectly on the axis it measured for two months while the file reached **1.65×** the byte cap its sibling landing page is held to, with **65 %** of it layer-C content the standard assigns elsewhere. The byte cap (**6,144**) is a **second assertion inside this check, not a ninth doctrine** — `MEMORY-ARCH` already owns this file's size, and a second mechanism for one job is what `feedback_full_factorization` forbids. It is **derived, not fitted** (decision `0040` §(c)): the contract's *one screen* at ≤ 50 lines × the demonstrated-achievable 64 B/line, budgeted to ~120, i.e. deliberately **half** `README.md`'s 12,288, a resume pointer being a strictly smaller contract than a landing page. Fails with a **routing hint whose destinations are themselves classified** — layer B and layer C are append-only records that are *supposed* to grow — so the hint does not reproduce the hole it exists to close. **Raising the cap is not a fix**: it requires a new decision record stating the resume-pointer contract expanded, never an edit to the constant. **A THIRD ASSERTION was added at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.26`: every task tree's `## Current Frontier` is single-valued and agrees with its own node records** (`scripts/frontier_integrity.py`, invoked as one leg). §5's read path makes a tree's frontier row *the* next step and `docs/TASK_TREE.md`'s PNT rule says to pick the **first eligible leaf**, so a table offering **two rows numbered `1`** — which this repository's own adoption tree did — leaves that instruction ambiguous, and a cold session can resolve it onto work that closed two commits earlier. Measured before it was gated: **17** violations across **6** trees, including two leaves that were **complete and committed while their node still read `pending`**. **Inside this doctrine rather than a twelfth**, and the placement was measured, not assumed: `check_task_tree_ownership.sh` exits `0` early on a no-code commit — exactly the commit class that edits these tables — so a leg there is dead on arrival, and no existing *reader* of them (`task_tree_digest.py`, `task_part_pressure_probe.py`, `gen_task_index.py`) is in the driver at all, which is the cost `.10d` already paid. **Convention-independent by construction:** two frontier conventions are in live use (**18** trees drop a closed leaf's order to `—`, **32** keep it and update the Status), so the check asserts only what holds under both — no leaf twice, no order twice, row Status ≡ node Status, no container in an ordered slot. A first cut also asserted `1..N` contiguity and would have "repaired" 32 trees into a convention they never adopted; that assertion was **dropped on the measurement**, and `--self-test` rows `F7`/`F8`/`F9` hold it dropped. **THIS LEG WAS ITSELF PARSING ITS TWO SIDES AT DIFFERENT DEPTHS, and the case is worth carrying because the failure is invisible by construction** (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.28`): the frontier-row filter admitted exactly **one** dot while `NODE_ID` admits any and `docs/TASK_TREE.md` *ID Rules* define `<TREE>.1.1.1` unbounded, so a deeper row was dropped by a bare `continue` and all four assertions said **nothing** about it — **47 of 317 rows, 14.8 %, across 8 trees**. §9's *delete the subject* test cannot find this, because the subject was never deleted: it was never **read**, and the check's own `270 row(s); 0 violation(s)` printed the *accepted* count, so a missing seventh of the subject is indistinguishable from a clean tree. Widening found **0** new violations — nothing was masked; what was wrong is that nothing could have been. **The reason eleven green control rows never saw it generalizes past this check:** `F1`–`F11` construct `rows` dicts and hand them to the predicate, so they **never execute the extractor** — a control that builds its own input is blind to a defect in the code that would have produced it, which is the exact complement of the vacuity §9 already names. The repair splits `parse()` into `parse_text()` + a file wrapper so the extractor is reachable and adds **`P1`–`P5`, which parse TEXT**, proved load-bearing by rebinding the pattern to its pre-fix value in-process. **A fifth assertion was designed, measured and dropped**: *every backticked leaf cell must match the id grammar* flags **56 of 373** live cells because frontier table shape is heterogeneous, and a gate that cries wolf gets deleted taking its real coverage with it. **A FOURTH ASSERTION was added at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3`: a task file's `- Last updated:` field may not GROW** (`scripts/part_change_gate.py`, invoked as one leg). `docs/TASK_TREE.md` asks Metadata for a *date, overwritten in place and never grown*; decision `0063` could only write that as prose and named its own gap in §(f) — *"the next author who appends a `Previously` link gets a green commit."* Replayed through the predicate, **as a rate rather than a count** (`-2.24`): **248 of 314 at-risk rewrites grew the field — 79.0 %**, +72,360 B across 44 parts, the widest reaching **33,890 B** inside a one-value cell. The denominator is load-bearing and was added after its absence let `0067` read a **zero-exposure** window as a clean one — the vacuous pass §9 names, so an all-neutral window now reports itself as vacuous instead of green. **Inside this doctrine and not a twelfth**, bound in advance by decision [`0065`](docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md) §(b) on the `.26` precedent above and for the same measured reasons — a twelfth carrying this subject **falsifies** `0065` rather than implementing it. **This is the registry's first assertion about a CHANGE rather than about the tree, and that difference carries a failure mode none of the others can have** ([`0067`](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md)): a change-scoped check has **three** candidate bases — worktree, index, `HEAD` — and *they coincide the moment the commit lands*. So the obvious *worktree vs `HEAD`* is identically empty for every part at every CI checkout, and the check would read green forever at the one layer that cannot be bypassed, with `0057` guaranteeing nobody finds out. The basis is therefore **the INDEX against `HEAD` when something is staged** (the index is what lands — an unstaged growth is silent, proved live in both directions) **falling back to `HEAD` against `HEAD~1` on a clean tree**. **Grandfathered by construction, so no pinned set is needed** unlike `EVIDENCE-CITATIONS` §1: the baseline is read from git per part, so whatever landed is legal and the two frozen chains can never be a breach. **Three premise corrections were measured before the predicate was written**, the adopted acceptance requiring it: one part carries **two** field lines, so the specified *"its `- Last updated:` line"* is undefined there and escapable by appending a **new** line — a third syntax, and `0063` §(a)'s *write against the contract, not the syntax* arriving one turn later, so the subject is the field **region**; the assertion is **one-sided** because history's **66** shrink events are the contract's own overwrite-in-place and a two-sided predicate would fire on compliance; and the census is **92 field lines over 91 parts**, not the 90 quoted. A **new** part is exempt (no `before` blob — registering a tree may not fail the gate that registers it) while a part carrying **no** field deliberately is not, that class being measured empty and reachable only through the retro-edit `0038`/`0031` forbid. **18 rung-R1 `--self-test` rows**, exit-code discriminated (`1` fired · `0` silent · `2` instrument): `S4` fires on `+`/`;` accretion containing no `Previously` at all — the syntax the widest field actually uses — `S5` on a second field line, `S6` and `S8` stay silent on a shrink and on 4 KB of growth elsewhere in the same part, and `F2`/`F3` are §9's *delete the subject* at exit 2, refusing by name the vacuity path a worktree comparison would take. **A FIFTH AND SIXTH ASSERTION were added at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.12` (decision [`0070`](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md)): `MEMORY.md`'s SECTION SET is closed, and each of its four fields is budgeted at 384 B.** The byte cap above had been read for months as *the* bound, and it was bounding the wrong thing: measured, **33.5 %** of the 6,135 B file was the four overwrite-only fields and **54 %** was four sections that each *opened by declaring themselves not the record*. **An overwrite-only file has no growth law**, so a recurring size problem in one is proof that most of it is not overwrite-only — an append-only region wearing the wrong lifecycle, which no cap can contain (**609 of 896** commits grew it; its largest update, 6,770 B, exceeded the whole cap). A whitelist beats a smaller cap because a cap can only say *trim something*, which pressures deleting recorded facts, while a closed set can **only** be satisfied by routing to the owning layer. The per-field budget is **reused** from `docs/TASK_TREE.md`'s row contract, not minted, and it **fired on the author's own `blockers` field** on the day it landed. The file cap was then **raised 6,144 → 32,768 B**, derived from **one-call readability** (the token read ceiling ≈ 60,609 B, safety factor 2) rather than *one screen* — not the fitting `0036`/`0040` forbid, and safe **only because** the section set closed first: **raise a cap only after removing what could grow into it**. Negative-controlled by `scripts/control_memory_sections.sh`, **10 rung-R1 rows**, exit-code discriminated. **A SEVENTH ASSERTION was added at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.29`: every `docs/TASK_TREE.md` index row agrees with the tree it advertises** (`scripts/index_frontier_agreement.py`, invoked as one leg). It is the **sibling** of the third assertion above, and the gap between them is the whole reason this class had no owner: `frontier_integrity.py` holds a tree against **its own** nodes and never against the row that advertises it — correct scoping for that check. Measured **3 of 20 rows adrift, in BOTH directions**, and by the time the leaf ran, **2**, because `-2.28` had repaired this tree's own row in the commit that registered it. Two advertised leaves that had **closed**; one read *"None active"* over an ordered **`pending`** leaf, **and that direction is the one that costs work** — `docs/TASK_TREE.md` *PNT Selection Rules* send a session to the index **first**, so the row makes it skip the tree entirely and that leaf is never picked, which is §5's resume path failing rather than untidiness. **ONLY THE HEAD OF THE CELL IS READ, and that is the entire cry-wolf defence, measured before it shipped:** the row contract is *"the leaf that is NEXT, plus at most one clause saying why"*, and **6 of 20** live rows name **closed** leaves inside that clause — this tree's own names three — so *"every leaf named in the cell must be open"* would fire on 6 rows for being correct, which is `-2.28`'s dropped fifth assertion arriving on a different axis. **Generating the cell was the obvious repair and was rejected on the contract, not on taste:** `-2.27` measured the cells at **0.0 % residue**, every word recoverable from `docs/tasks/`, which reads as a licence to derive them until you notice the clause is authored prose no generator can produce — `CI-GATE-HEALTH`'s *"and it cannot be executed"* is a fact about a push cadence, not about a node. So the **claim** is gated and the **clause** is left alone: assert the property, never copy the data (`0033`). **The tree-side answer is the first open ORDERED leaf, never order-1**, and that is measured rather than stylistic — **32** trees keep a closed leaf's order number under convention B, so `OVERFLOW-DESTINATION-INSTRUMENTATION` correctly advertises `.4` at **order 9** with orders 1–8 `done`, and an order-1 comparison would cry wolf on every such tree. **The extractor is reused, never forked** (`feedback_full_factorization`): the tree side of every comparison is `frontier_integrity.parse`, so the two legs cannot drift into parsing one document two ways — which is precisely the defect the paragraph above found *inside* that module. **Inside this doctrine and not a twelfth**, on the `.26` precedent and `0065` §(b) for the same measured reason: this is the resume read path, which `MEMORY-ARCH` already owns. **18 rung-R1 `--self-test` rows**, of which `P1`–`P6` parse **TEXT** so the extractor is exercised rather than bypassed, `S1` holds the convention-B shape silent, `S3`/`S4` hold a tree whose frontier is **prose** silent by construction rather than by exemption, and `F2`/`F3` replay the two live drifts. **The host wiring is proved live in both directions** by `negative_control.sh probe`, which asserts the mutation landed: restoring the stale row fails the host at exit 1, while rewriting three **closed** leaf ids inside a **clause** leaves it at exit 0. **Honest limit:** the fallback basis reads the **tip commit only**, so a growth in an earlier commit of a bypassed multi-commit push is not re-examined — narrowing it needs a range, and a range needs a remote ref §4(3) forbids. **And the new leg asserts agreement, never that the row ORDER is right** — `0069`'s actual unique content, which no derivation can check because nothing else holds it |
| `KNOWLEDGE-MAP` | structural | `knowledge-map/scripts/check_knowledge_map.sh` | the derived `KNOWLEDGE_MAP.md` is in sync with its fact sources; every fact carries required front-matter; fact ids are unique |
| `TASK-TREE-OWNERSHIP` | structural (scope-aware) | `scripts/check_task_tree_ownership.sh` | a staged code change co-stages an owning `docs/tasks/*.md` task file per the 2026-05-17 doctrine + `COMMIT.md` task-tree rule #2; pure non-code commits exempt |
| `EVIDENCE-CITATIONS` | structural | `scripts/check_evidence_citations.sh` | every cited evidence bank is either **digest-backed** (a schema-valid `docs/evidence/<bank>.md`) or explicitly classified in `docs/evidence/INVENTORY.md` — decision `0030` + its `2026-07-30` amendment. Three buckets, **fail-closed**: an unclassified `anvil-<name>` token is a breach. **§1 (grandfathered) is pinned by entry count and membership SHA-256** because it is a historical fact — the banks that existed before `0030` — so it cannot grow; unpinned it would be the escape hatch that makes the doctrine decorative. §2 (not-evidence: binaries, directories, prose) is unpinned because ANVIL's vocabulary legitimately grows. The check **classifies rather than pattern-matches**: after `VOLUME-DATA-LOCALITY.5` removed the `/tmp/` prefix, no lexical rule separates a bank name from a binary name, and a guessing gate can only fail by ignoring a real bank or crying wolf on prose |
| `ENUMERATION-PARITY` | structural | `scripts/check_enumeration_parity.sh` | every **declared** docs/script enumeration pair is in parity with the set it mirrors — decision `0033` (`SHADOW-ENUMERATION-SWEEP.7`). A *shadow enumeration* is a hand-maintained list that mirrors an already-authoritative set and so falls silently out of date when that set grows; rule (a) classifies one as **derivable ∧ growth-coupled ∧ silent**. Rust-side pairs are held by in-crate `#[test]`s (already gated by `cargo test` + CI) — a shell doctrine for them would be a second mechanism for one job — so this check holds **only** the docs/script pairs, which have neither a compiler nor `cargo test`. The declared pairs: §10's own table ↔ the `DOCTRINES` registry; `book/src/SUMMARY.md` ↔ `book/src/*.md` (mdBook renders only what `SUMMARY.md` links, so an unlinked chapter is written and **never rendered**); the two book chapters documenting the downstream-tool allow-list ↔ the adapter registry; the live docs that enumerate the `--steer` category taxonomy ↔ `KnobId::category`'s match arms (`COVERAGE-STEERED-GENERATION.4c` — a stale copy there is worse than an omission, because `--steer` *errors* on an unknown key, so a user reading a short list simply never learns the category exists and the feature ships invisible; `README.md` left that pair at `README-POLICY-ADOPTION.2` when the landing page stopped enumerating knob taxonomies — decision `0033`'s R1 repair-by-deletion, not a weakening, since the copy it guarded no longer exists); and `USER_GUIDE.md`'s CLI flag table ↔ the knob flags `cli_overrides` projects onto `config::Overrides` (`USER-GUIDE-CLI-TABLE-SHADOW.3` — the table's contract, recorded above it, is *exhaustive over the knobs*, so a new knob without a row is a defect; **the set comes from the source, never from `anvil --help`**, because a doctrine check reads the repository rather than a built binary, and because `--help` is prose that quotes *other* commands' flags — scraping it is what made `.1` count 108 top-level flags where 107 exist and report two live `anvil hunt` options as deleted. The extractor **strips all whitespace before matching**, and that is load-bearing rather than tidy: `rustfmt` had already split `cli` from `.hierarchy_registered_sibling_mixed_support_prob` across two lines, so the naive line-wise scan reads **91 of 92** — the `PARITY-EXTRACTOR-ARM-SHAPE-GAP` defect, live, caught by a control before it shipped); and `USER_GUIDE.md`'s **`tool_matrix` option list** ↔ the options that binary's clap `Cli` **declares** (`USER-GUIDE-CLI-TABLE-SHADOW.6` — a *second* binary's registry, needing its own extractor because `tool_matrix` has no `Overrides` projection at all. **The only pair held at EXACT parity rather than coverage, and the reason is measured, not stylistic:** `covers_fenced_set` asks *"is this id named inside the fence?"*, and over this region that predicate is **vacuous for 10 of the 35 options** — the gate bullets legitimately cross-reference each other, `--iverilog-compile` **eleven** times, so deleting its own entry leaves ten matches behind and the check stays green while the reader loses the definition. Probed both ways on the same mutated file: the coverage predicate **passes** with the entry deleted, the bullet-head predicate **fails**. Extracting *bullet heads* turns the shadow side into a derived set, which admits exact parity because prose cross-references are not heads — so the three foreign tokens in the region (`--ast-json`, `--binary`, `--language`, other tools' flags quoted correctly) cannot cry wolf. A `long = "…"` spelling override is a **hard failure**, not a silent miss: the field name would no longer be the flag name and the derivation would publish a confident wrong set); `docs/TASK_TREE_INDEX.md`'s two fenced sets ↔ `docs/tasks/` (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b1`, decision `0059` — the per-member **identity tuple** and the **node-id domain**, both at exact parity in both directions. This pair is the one place decision `0033`'s preferred rung **R1** does not apply: the copy has to **outlive** the set it mirrors, because a commit subject's work-unit id goes on resolving in a closed tree's ids forever, so deleting it would make the collection unsealable. Generated rather than hand-kept — and gated, because *being generated is not being fresh*: a file nobody regenerates drifts with no compile error, no failing test and no runtime error, which is rule (a) test (3) verbatim. **A twelfth doctrine was rejected here on `feedback_full_factorization`**, the test applied rather than waved through: this subject is already owned, unlike `TABLE-RENDER-FIDELITY`'s); and `USER_GUIDE.md`'s **`anvil hunt` flag table** ↔ `HuntCommand` in `src/main.rs` (`USER-GUIDE-CLI-TABLE-SHADOW.7` — the **third and last** clap registry, and the census that establishes "last" was **run**, not assumed: `src/` holds exactly three `#[derive(Parser)]` structs, all now gated, while `anvil-mcp` hand-parses a single `--http` with no registry to derive from and is stated out of scope rather than left silent. `.3` had declined this table for a reason true of *pair 5's* extractor — `HuntCommand` has no `Overrides` projection — which **pair 6 removed** one commit earlier by reading a clap struct directly; a recorded *"we can't because X"* goes stale the moment something removes X, and nothing re-examines it on its own. Vacuity here is **denser** than pair 6's — **7 of 10**, because the section opens with four runnable `anvil hunt …` examples that name the flags they demonstrate, a second and independent source of the same failure. **Nothing was behind:** the table measured 10/10, so this pair mechanizes rather than repairs, and says so. Pairs 6 and 7 are **two argument lists over one `clap_struct_pair` helper**, not two copies — a fork would have to be re-taught each lesson above one at a time). **A negative control must prove its sabotage landed.** Recorded at `.7` because it nearly cost a control: a mutation whose `perl` substitution silently failed to match left the tree unchanged, so the check passed — **indistinguishable from a control that failed to fire.** A control proves the check *can* fire; the §9 vacuity probe proves it fires on the *right* input; asserting the mutation applied proves *the experiment ran at all*. All three are needed, and only the third is routinely skipped. *(No count is given, deliberately: a number beside a list is one more copy of it, and decision `0033` repairs that by **deletion** rather than by gating the count too — the script's `PAIRS` table is the authority. This cell said "the **five** live docs" until `README-POLICY-ADOPTION.2` made it four: the anti-pattern this sentence warns about had reappeared **inside the sentence that warns about it**.)* **Deliberately not a shadow DETECTOR** (§9): rule (a)'s first test is a *semantic* relation between two sets, so a syntactic detector would have to already know the pairing — and its only failure modes are *miss* (false confidence) and *cry wolf* (and a gate that cries wolf gets deleted, taking its real coverage with it). It therefore holds **classified pairs**, declared in the script's `PAIRS` table. **That table is authoritative, not a shadow** — no set in the repo enumerates "which lists shadow which sets", so test (1) fails and the mechanism does not recurse. Every extraction is **count-floored**, because an extractor that silently matches nothing would make the gate pass vacuously — the exact failure mode the doctrine exists to remove |
| `README-GROWTH` | structural | `scripts/check_readme_growth.sh` | `README.md` stays a **landing page**: within the reviewed line **and** byte caps, with the project-owned `README_POLICY.md` present beside it. Owner directive `2026-07-30` (*"make sure README.md doesn't grow, grow and grow"*), recorded in the project-owned `README_POLICY.md` and designed at decision `0036`. Cited by owner+date, not by a harness bootstrap file: this rule binds every author and is enforced at git level (`README-POLICY-PROVENANCE.1`). **Why a cap and not a style rule:** the growth was *structural* — the workflow asked every new knob for a README bullet, so the file reached **1771 lines / 122,767 bytes**, 92 % of it a lossy copy of `docs/decisions/`, `book/src/`, `USER_GUIDE.md` and `ROADMAP.md`. A review habit cannot hold that back; a number that fails the commit can. **Why both caps:** they catch different bloat, measured at `README-POLICY-ADOPTION.2` — the surviving landing page was 10,297 bytes across 141 lines, so the projected file sat at 74 % of the *line* cap while already exceeding the *byte* cap; prose density is the hidden variable (118 B/line for a numbered list vs 57 for a path list). **The caps are derived, not chosen to fit** — decision `0036` §(c) took them from what survived the audit and set them deliberately **below** `README_POLICY.md`'s illustrative `300`/`16,384`, which against a 141-line survivor would leave 60 % room to regrow into. The check is authoritative and the policy document **cites** it rather than restating the numbers (decision `0033`: a number beside the thing that defines it is one more copy of it). **Not scope-aware, deliberately:** landing-page size is a property of the tree, not of a change, so a commit that does not touch `README.md` is still checked — otherwise an over-cap README could arrive via a revert or a merge and never be re-examined. Fails with a **routing hint** naming the canonical home per kind; raising a cap is not a fix and requires a new decision record stating that the landing-page contract itself expanded |
| `NO-BOOT-VOLUME-REFS` | structural | `scripts/check_no_boot_volume_refs.sh` | no tracked file stores on or points at the boot volume — an **absolute** `/tmp/`, `/private/tmp`, `/var/folders`, or `~/tmp/` path — and `std::env::temp_dir()` is named in exactly one file — `src/paths.rs`, the runtime resolver (decision `0031`). **Its allow-list is load-bearing:** policy documents keep the strings they forbid (a doctrine cannot state what it prohibits without naming it), and `CHANGES.md` / `DEVELOPMENT_NOTES.md` are append-only history the owner has directed must stay raw — a check that flagged them would pressure authors into the history rewrite the project forbids. **Its leading anchor is equally load-bearing:** the bare substring `/tmp/` also sits inside repo-*relative* paths that are on-volume by construction — above all `target/tmp/…`, Cargo's `CARGO_TARGET_TMPDIR` — so a banned shape counts only where a path can start (`CARGO-TMPDIR-SWEEP-REGRESSION.1`) |
| `TABLE-RENDER-FIDELITY` | structural | `scripts/check_markdown_tables.sh` | no tracked `*.md` table row over-splits past its header. A GFM row splits on every **unescaped** `\|` *before* inline parsing — a code span gives a pipe no protection — and the spec then **ignores** cells beyond the header's column count, so that content sits in the source and reaches **no rendered page**. Measured at `OVERFLOW-DESTINATION-INSTRUMENTATION.6` over 243 tracked `*.md` (394 tables, 2,310 data rows): **36** malformed rows dropping **57,283** characters, including **5** cells that were a row's own link to its detail file — and the 24,990-byte line three leaves had cited as a *size* exhibit was dropping **97.0 %** of itself. **A ninth doctrine rather than an assertion inside an existing one**, and the `feedback_full_factorization` test was applied rather than waved through: that rule forbids a *second* mechanism for a job that already has one — which is exactly why `.3` put `MEMORY.md`'s byte cap *inside* `MEMORY-ARCH` — but no registered doctrine owns markdown **well-formedness**, so the subject is unowned and registers on its own. **Escape-aware** (a naive pipe count yields 3 false positives out of 8 on one file) and **fence-aware** (proven load-bearing: a fenced pseudo-table passes, and the same tree fails once the fence handling is neutered). **A THIRD ASSERTION was added at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.25`, and it REVERSES a sentence this cell used to carry**: *"deliberately silent on rows with fewer cells — the spec pads those and nothing is lost."* True of the **renderer** and false of the **reader**. GFM pads a short row, so nothing leaves the source — but a **trailing** loss blanks a column silently, and a **leading** loss shifts every later cell one column left so it renders under the **wrong heading**, which no rendered page shows as an error. The cry-wolf worry that justified the silence was **measured and is absent**: **11** short rows over **3,707** data rows in 540 tables, **0.3 %**, and all 11 are real. Seven were repaired in `docs/decisions/INDEX.md` by **deriving** Date/Status/Tags from each record's own front matter — a derivation, never an invention. The other **4 cannot be repaired at all**: two sit in a `sealed` task file and two in a `done` one, both landed layer-B history that [`0038`](docs/decisions/0038-changes-md-position-repair-by-pointer.md) and [`0031`](docs/decisions/0031-ssd-volume-exclusivity.md) forbid retro-editing. So the set is **pinned by count AND membership SHA-256**, exactly as `EVIDENCE-CITATIONS` §1 pins its grandfathered banks and for the reason that record states: it is a historical fact, so it cannot grow, and unpinned it would be the escape hatch that makes the assertion decorative. The digest is over `path⇥row-text`, so a line **moving** does not break the pin while its **content** changing does; repairing a pinned row fails **loudly** asking for a re-pin, and the ratchet runs **down only**. **Both pin values are swept parameters** — which is not a convenience: the control runs this check inside a fixture with no `docs/tasks/` at all, so a hardcoded pin would fail every row of its own control, and rows **`M1`/`M2`** put the same short row in the fixture pinned and unpinned to prove the pin is **live rather than inert**. **A SECOND ASSERTION was added at `MARKDOWN-TABLE-CONTINUITY.4`: a line that reads as a table row and is in NO table.** A GFM table ends at the **first line that is not a row**, so a blank line or any other block ends it and every later `\|`-line renders as literal pipe-text — or, when it follows a blockquote paragraph, is absorbed **into the quote** by lazy continuation. Measured at `.1`: **33** such rows across 4 tracked `*.md` carrying **36,458** bytes, of which **five were this table** — ten doctrines in the source, five out as table rows, three of them inside the negative-control note above. **This doctrine's own row was one of the five that never reached a page, and this check reported the file clean.** The `feedback_full_factorization` test decided placement and decided it the **opposite** way to the paragraph above, which is the point: when this doctrine was written no registered doctrine owned markdown well-formedness; it owns that subject now, and a row outside a table is found by the parser **already** walking every table to compute each header's width. `.1`'s separate census was therefore **retired into this check** (decision `0033`'s R1 — remove the copy, do not keep two implementations of one predicate in sync), retrievable at `git show 0842586:scripts/markdown_table_continuity_census.py`. The orphan scan is `^\s{0,3}` where the table scan is `^\s*`, because 4+ leading spaces is an indented code block; a row inside a blockquote is **out of scope**, stated rather than discovered later, and measured empty. Both assertions are negative-controlled by `scripts/control_markdown_tables.sh` on a **constructed fixture** (`0047` rung R1), whose 12 rows assert each defect fires **and** every near-miss stays silent |
| `BOOK-LINK-TARGETS` | structural | `scripts/check_book_link_targets.sh` | every markdown link target in `book/src` resolves to a real file **inside** `book/src` — decision `0046` (`BOOK-LINK-INTEGRITY.3`). **mdBook rewrites every `.md` target to `.html`**, so `[USER_GUIDE.md](../../USER_GUIDE.md#…)` renders as `../../USER_GUIDE.html`, which does not exist: **alive on GitHub, dead in the rendered book** — the surface the owner reviews — and **`mdbook build` exits `0` on it**. **The ESCAPE half is the load-bearing one, and the obvious check misses it:** *"does the link target exist?"* **passes this very defect**, because `../../USER_GUIDE.md` *does* exist; what is broken is a rendered target that leaves the build dir. So the check tests **escape first, existence second**. **Source-level, therefore portable:** it needs no `mdbook` — the tool ANVIL does not vendor, whose absence would make a rendered-output check *skip on a fresh clone*, the exact failure `USER-GUIDE-CLI-TABLE-SHADOW.3` rejected for `anvil --help`. **Count-floored with a DERIVED floor, not a fitted one:** `SUMMARY.md` must link every chapter for mdBook to render it, so the book structurally cannot hold fewer than *(chapters − 1)* links; the floor self-adjusts as chapters are added and today's real count clears it ~8×. Neutering the extractor makes it **fail on the floor** rather than pass vacuously. **The extractor is whole-file, not line-wise, and that is measured rather than stylistic:** a markdown link's *text* may wrap across a newline — **2** such links exist in this book — and the first draft, scanning line by line, **silently skipped them**; a wrapped link that escaped would have sailed through. Proven load-bearing by reverting the fix: line-wise **misses** a wrapped escape (exit 0) where whole-file **catches** it. *(It took three attempts to run that control — the first two mutations silently failed to apply and the check "passed", exactly the `.7` trap of a control that never ran.)* **Fence-aware**, and proven so both ways: a dead link inside a ``` fence is an example and stays silent, and the same tree **fails** once the fence mask is neutered. **Not scope-aware, deliberately** — link integrity is a property of the *tree*, like `README-GROWTH`'s: a dead link can arrive by revert, by merge, or by a rename in a commit that never touches the linking file. **Anchors are deliberately OUT of scope, stated rather than implied** (§9): resolving a `#fragment` at source level means reimplementing mdBook's heading slugifier, and a wrong slug model cries wolf — while the anchor class was *measured* empty at `.1` (**0** dead of **71** authored / **1136** rendered, negative-controlled). That is a claim about present risk, not permanent immunity. **A doctrine rather than an assertion inside an existing one:** `TABLE-RENDER-FIDELITY` owns table well-formedness, `ENUMERATION-PARITY` owns declared list pairs — its book pair holds `SUMMARY.md` against the chapter files, i.e. which chapters are **linked**, never whether a link **resolves** — and the rest own file size, staging, paths and citations. The subject is unowned, so this is the first mechanism, not a second |
| `ARCHIVE-RETRIEVAL` | structural (oracle-backed) | `scripts/verify_changes_archive.sh` | every `docs/archive/` descriptor's retired content is still **retrievable**: the locator resolves, `git show <locator>:<former_path>` succeeds, and the retrieved bytes reproduce the declared line count, byte count and SHA-256 — decision `0053` (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b`). **Why it exists at all:** retiring `CHANGES.md` left 2.6 MB of history retained by the git version object, which `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` calls *"a conditional retention mechanism, not a self-proving archive"* — conditional on the objects being reachable, on the history never being rewritten (decision `0031` forbids it, which is what makes them stable), and on a clone being deep enough. *"It's in git history"* is an assumption; a descriptor naming a retention owner, a reachability guarantee and a recovery procedure is a contract. **The digest leg is what makes this an ORACLE rather than a presence check** (§6.1): a descriptor can be edited, a digest cannot be made to match content that is not there — negative-controlled both ways at `.8b` (corrupt the digest ⇒ fires; break the locator ⇒ fires; edit unrelated prose ⇒ silent). **Count-floored, and the floor is the §9 acceptance test made permanent**: an empty `docs/archive/` FAILS, because every other path here is a per-descriptor assertion, so a tree with no descriptor would pass forever while proving nothing — probed by removing the descriptor and re-running (exit 1), then restoring (exit 0). **Not scope-aware, deliberately** — like `README-GROWTH` and `BOOK-LINK-TARGETS`: a shallow re-clone, a partial clone, a graft or a force-push breaks retrievability without touching `docs/archive/` at all. **A doctrine rather than an assertion inside an existing one**, and the `feedback_full_factorization` test was applied rather than waved through: `MEMORY-ARCH` owns the resume pointer, `README-GROWTH` the landing page, `EVIDENCE-CITATIONS` gate-evidence banks, `TASK-TREE-OWNERSHIP` co-staging, `ENUMERATION-PARITY` declared list pairs, `BOOK-LINK-TARGETS` book links, `TABLE-RENDER-FIDELITY` table shape, `NO-BOOT-VOLUME-REFS` paths — none has an opinion about whether a *retired* document is still there, so the subject is unowned and this is the first mechanism, not a second. **Honest limit, stated rather than implied** (§9): it proves retrievability *from this clone*. It cannot prove the remote still holds the objects and it cannot prevent a rewrite — it can only fail loudly after one, which is why the descriptor must ALSO carry the contract in prose. **NOT absorbed by the containment control plane** — settled at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6a` (decision `0053`, `2026-08-08` amendment). That leaf's registry must NAME this check as `docs/archive/`'s retrieval control, which is what the doctrine's *generation or retrieval checks* field is for, and must not re-implement it. **The count floor decides it:** standalone the floor is a fact about the filesystem — `docs/archive/` is non-empty or this fails — while absorbed it would necessarily become *"the registry declares an archive record"*, a declaration under the author's own hand, so deleting the record would delete the assertion with it. That is the self-authorizing check the containment doctrine forbids everywhere else, and the §9 vacuity failure the floor exists to prevent. If `.6` ever re-implements digest verification internally, **that** is the duplicate to delete, not this doctrine |
| `LIVE-DOC-CONTAINMENT` | structural | `scripts/check_live_doc_containment.py` | the live-document size-containment control plane is **finite** and every governed surface **obeys it** — [`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](LIVE_DOCUMENT_SIZE_CONTAINMENT.md), decision [`0052`](docs/decisions/0052-live-document-size-containment-adoption.md), registered at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.3`. **Thirteen legs in three halves, and the ORDER between them is load-bearing rather than tidy:** `L1`–`L9` read `docs/live-doc-registry.json` as a **document** (canonical form; a closed schema domain; both limit tiers well-formed with every refusal carrying its measurement; the portable fail-safe; the derived tighter limit with its entered transition debt; closed `kind` / `lifecycle` / `limits.kind` domains; a **fail-closed** record-key set; persisted-path validity; owner and limit presence), and only if all nine hold do `C1`–`C3` assert **compliance** — actual against the **inclusive ceiling** dispatched on `limits.kind` through a declared table, a surface past a target carrying a remediation owner who has **not already finished**, and every `generation_or_retrieval_checks` id resolving in *this* registry. **Only then does leg `D` run, added at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.60` ⇒ [`0089`](docs/decisions/0089-a-class-subtraction-must-run-the-owner-it-names.md), and its subject is §5's own sentence:** the driver meta-checks its registry *"so a registry entry can never be a dangling promise"*, and a check's own **class-subtraction table** is a second registry one level down that nothing meta-checked. Four of the doctrine's eleven minimum-fail bullets are routed out of this check into a `live_doc_inventory.py` mode — correctly, since duplicating the predicate is what `feedback_full_factorization` forbids — but **no `live_doc_inventory.py` mode appears anywhere in the driver's `DOCTRINES` array**, so no gate had ever invoked one. [CORRECTED AT `-3.64`, `2026-08-19`, additively: this read *"the driver runs registered `check_*` scripts"*, which is **false** — `scripts/verify_changes_archive.sh` is one of the twelve and matches no such pattern, and `knowledge-map/scripts/check_knowledge_map.sh` lives outside `scripts/`. The driver runs the paths its array names; a naming convention was never the mechanism, and the sentence as published invited a rule false in both directions. The conclusion is unchanged.] Measured by re-running all six delegated modes in a `git worktree` at each of the **last 40 landed commits**: `--authority` was RED at **12**, one unbroken run bounded by measured green either side, with **all twelve** registered doctrines PASSING on every one of them; the other five were green throughout. `D` executes each mode and adopts its exit code verbatim — `0` holds, `1` is a named breach carrying the mode's own stderr **and** the doctrine bullet the subtraction routes to it, `≥2` is an instrument fault reported as *no verdict was reached* rather than as non-compliance — and it prints **all six exit codes**, never a count, because a count cannot separate *ran six, all green* from *ran six, read none*. `--update-profile` and `--census` are excluded on a criterion rather than a preference: neither can contradict a declaration, and the first alone costs 4.4 s. **The general test this installs: for every row of a class-subtraction table, ask WHAT RUNS THE OWNER.** Two honest limits, stated rather than discovered — the probe reads **landed** revisions, so a drift repaired inside one commit is invisible and **12 is a floor** (`-3.1` recorded exactly such a `--partitions` event); and nothing asserts that `DELEGATED_MODES` matches the prose table it implements, which is `-3.61`. Running the compliance half over a control plane nothing validated is `DOCTRINE_ENFORCEMENT.md` §9's vacuous pass arriving through the **input**, which is the one direction the *delete the subject* test cannot find: the subject is present and it is the **authority over the subject** that is missing. **Three exit codes, not two** — `0` compliant · `1` a named breach · `2` **no verdict was reached** — a named input from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10d`, where `live_doc_inventory.py` raised an unhandled `FileNotFoundError` and exited **1**, the code a real breach uses, with a traceback: *"the repository is non-compliant"* and *"the instrument fell over"* were indistinguishable. Every unexpected exception is converted to a named exit 2 here. **Not scope-aware, deliberately**, like `README-GROWTH` and `BOOK-LINK-TARGETS`: containment is a property of the **tree**, so a breach arriving by revert or merge is still a breach. **Its debt leg holds the DECLARATION and not the measurement**, ruled at `-3.33` ⇒ [`0083`](docs/decisions/0083-a-debt-baseline-ratchets-the-declaration-not-the-measurement.md) after this check and `--debt` gave **opposite verdicts on one relation**: *"its baseline cannot increase across revisions, but an atomic content reduction may lower it so the ceiling can ratchet down"* is about a declared value, so the pin is compared against the previous revision on [`0067`](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md)'s basis — **imported** from `part_change_gate.py`, because *worktree vs `HEAD`* is identically empty at every CI checkout — while the measurement's bound is the ceiling a debt *"can never excuse"*. The basis **prints on every run** and announces its own vacuous case as `(absent)`. **Registering it required repairing the driver rather than shimming the check**, and that is this doctrine's transferable half: §4(1) says a check is *"any executable"* and §4 closes with *"any project, **any language**"*, yet the driver ran every check as `bash "${script}"` — so the language of a check was a property of the **driver**, and the first non-shell doctrine could not register by its own path. It is now executed directly, with a **shebang meta-check** added beside the existing `-x` one because direct execution is what consults a shebang; all eleven predecessors carry `#!/usr/bin/env bash`, measured, so nothing about them changed. **Costs 0.35–0.46 s against the driver's 15.1 s**, so it is a pre-commit leg and not a §4(7) deferral. [RE-MEASURED AT `-3.60`, `2026-08-19`: leg `D` adds six interpreter starts and ~4 s, and the driver now totals ~28 s — so the check is ~4.5 s of it, **still a pre-commit leg**, and it runs *after* the cheap legs so a tree they already rejected never pays it.] **54 rung-R1 `--self-test` rows** — a total now **derived from the rows actually emitted** rather than from a hand-maintained `len(rows) + 6` offset, which `-3.60` found under-reporting its own coverage by five the moment rows were added — on a **constructed** registry (`0047` — no substitution to mis-apply, so `exit 9` cannot occur), exit-code discriminated: `E1` pins an empty `surfaces` array as a **FAULT** rather than a silent pass, `C5`/`C5b` pin the inclusive boundary from both sides, `C10`/`C11`/`C12` give three owner statuses opposite verdicts on one code path, `L1`/`L2` **rebind two constants in process** and require the affected rows to flip, `F21`/`T2` sweep the prior pin one byte either side of the standing one, and `S1`/`S2`/`S3` require the **live** registry, the **live** tree and the **live** across-time basis to clear every floor before any constructed row is read, and `D1`–`D4` rebind the delegated set to `python -c` programs so the runner's floor and all three of its exit states are exercised **without touching a file at all**, while `D5` asserts every declared mode REACHES a verdict live — never that the verdict is green, which is the row shape that expires. **Honest limit, stated rather than discovered:** between a debt's pin and its ceiling there is **no** mechanical bound, and the doctrine's *"ordinary unrelated growth remains prohibited"* stays prose no gate reads — §9's last honest limit on a fifth surface. The obvious `actual ≤ baseline + allowance` predicate was measured and **declined on the number** (`docs/tasks/` at 14,107 of a 14,312 B allowance would block roughly the next commit, and every commit writes a Verification Log there). **CORRECTED AT `-3.37` on an owner challenge, additively:** the parenthesis above was *inferred*, and executing the predicate over every debt record fires it on **0 of 15** — the 205 B of room is against `worst_bytes`, a **max over parts** held by a **`sealed`** file, while a Verification Log lands in the *active* part, whose largest member is **153,791 B below** the threshold. **The decline stands on the reason that run produced:** at **585,710 B** the threshold sits **18 B below the per-part ceiling**, so where it binds tightest it is the ceiling with rounding noise, and on the other twelve it is slack of 1,514–25,613 B |
| `WORKFLOW-PARSE` | structural | `scripts/check_workflow_parse.sh` | every tracked `.github/workflows/*` and `action.yml` **parses**, and carries at least one document whose root is a mapping — `CI-GATE-HEALTH.7`, gating the class `.2` repaired. **Why it exists, measured rather than imagined:** a plain (unquoted) YAML scalar may not contain a colon followed by a space, so an ordinary one-line `run: echo "… skipped clean: no downstream tools"` aborts the **whole document**. It is idiomatic shell, correct English, and visually unremarkable; only a parser sees it. That line landed `2026-06-21` and the workflow **had never once parsed** when `CI-GATE-HEALTH.1` found it **seven weeks** later — and GitHub's only tell is oblique: it lists an unreadable workflow under its **path** instead of its `name:` key, which is the fallback for a file whose own name it cannot read. **Nothing in this repository opened `.github/workflows/` with a parser**; the gate that would have caught it is CI, and CI is the thing that could not start — §9's conceded limit, live. **It mints no policy**, which is what makes it registrable without an owner directive: it does not decide how work is done or what CI must cover, only that a file the enforcement architecture DEPENDS ON can be read at all. The subject is **unowned** — none of the ten doctrines above opens that directory — so this is the first mechanism, not a second. **The parser choice is settled, not discovered:** python3 here has no pyyaml (measured), ruby ships psych on macOS and `ubuntu-latest`, and `Psych.parse_stream` is used rather than a load because it builds the node tree and constructs no objects — a pure syntax verdict that cannot trip over a tag, an alias depth or a safe-load policy, and that reads every document rather than the first. **A missing parser is a HARD FAILURE, never a skip**, the same choice `verify_changes_archive.sh` makes when no digest tool is present; a check that degrades to *"the file exists"* proves nothing, and degrades exactly on the fresh clone where a backstop matters most. **The mapping assertion is anti-vacuity, not schema validation:** an EMPTY file parses perfectly into zero documents, so *"did it parse?"* alone would pass a file carrying no workflow at all. **Count-floored on a derived floor** — every file `git ls-files` reports must return a verdict, and an empty list fails. **Not scope-aware, deliberately**, like `README-GROWTH` and `BOOK-LINK-TARGETS`: an unparseable workflow can arrive by revert or by merge, in a commit that never touches `.github/`. **Negative-controlled on a constructed fixture** (`0047` rung R1) by `scripts/control_workflow_parse.sh`, whose 13 rows replay the real `2026-06-21` line, assert the near-misses silent (the block-scalar repair, a quoted value, a colon with no following space, the `on:` key YAML 1.1 reads as boolean true, a multi-document file), and prove the missing-parser path fails **loudly and by name**. **Honest limit, stated rather than discovered later:** this proves the document is parseable — not that the job passes, that the schema is valid, or that CI ran. It narrows the class of defects that can stop CI **starting**, and says nothing about a gate that runs and whose verdict nobody reads, which is `CI-GATE-HEALTH.8`'s subject |

Deterministic-oracle doctrines that run via `cargo test` (incl. `tests/snapshots.rs` byte-identical
reproducibility) and the local `tool_matrix --<surface>-gate` / `--phase*-gate` runs are the
strongest leg — they re-execute the real generator + downstream tools, so cited numbers are
independently re-verified. They are referenced here, not duplicated into pre-commit (§4(7)).

To add a doctrine here: write `scripts/check_<id>.sh` (§4 contract), add one line to the driver's
`DOCTRINES` array, and add a row above. The driver's meta-check fails if the script is missing.

---

## 11. Anti-patterns

- ❌ A doctrine that lives only as prose, with no check.
- ❌ "Trust me, I followed the procedure" with no re-checkable artifact.
- ❌ An evidence check that greps for a signature but never re-runs the oracle (fakeable).
- ❌ A registry entry pointing at a check that does not exist (a dangling promise — the meta-check catches this).
- ❌ A check with side effects / nondeterminism (then the gate cannot be trusted).
- ❌ Relying on the local hook as the backstop (it is bypassable — CI is the backstop).
- ❌ Over-claiming "impossible to violate" — the honest claim is "expensive, visible, and blocked at every active gate."

---

*This document is itself an instance of the architecture it describes: a portable, in-repo,
git-tracked standard backed by a runnable driver and mechanical gates — adoptable by any project
by following §8.*
