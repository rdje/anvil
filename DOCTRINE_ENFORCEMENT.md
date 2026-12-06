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
  every registered check exists, is executable and carries a shebang — so a registry entry can
  never be a dangling promise — and that **every tracked git hook is committed executable**
  (`NEGATIVE-CONTROL-MODE-FIDELITY.2`). That last file-set is a *leg of the meta-check* rather
  than a doctrine of its own because the subject is unowned and adjacent, and because the cost is
  asymmetric: git **silently skips** a hook it cannot execute, so one lost mode bit turns E3 off
  for every clone with no signal, while the assertion costs one field of `git ls-files -s`. The
  **committed** mode is what is asserted, not the working tree's bit — a checkout of `100755` is
  executable, so the index is what every clone materialises; a purely local `chmod -x` sits inside
  §9's acknowledged limit. Its control is `scripts/control_hook_modes.sh`.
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

### C — DISCOVERY, one bootstrap pointer per harness (all IDENTICAL content; each routes to the entrypoint pair — `README.md` + `MEMORY_ARCHITECTURE.md` — and to the project's read contract, and enumerates nothing further)
`AGENTS.md` (Codex / Amp / common), `CLAUDE.md` (Claude Code), `GEMINI.md` (Gemini CLI),
`.cursorrules` (Cursor), `.windsurfrules` (Windsurf), `.github/copilot-instructions.md` (Copilot).
Ship whichever harnesses your team uses; keep their **body** identical (each may
carry its own title line — ANVIL's five differ only there, measured
`2026-07-31`). Cite doctrine provenance by **owner + date**, never by one of these
files: a rule that binds every author must not appear to rest on what a single
harness was told.

**A discovery stub ROUTES; the moment it enumerates it has become a second read
contract.** The heading above said *points at `README.md` + `MEMORY_ARCHITECTURE.md`
+ `TOOLBOX.md` + this file* until `2026-08-28`, and ANVIL's own six bodies had grown
that into a **seven-item imperative read list** — measured against the project's real,
tiered contract at [`0049`](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md)
§(c) and deleted at `BOOTSTRAP-READ-CONTRACT.3`. The failure is **structural rather
than careless**, which is why the instruction changed and not just the instance: a stub
that names files is one verb away from mandating them, the six identical bodies then
propagate that mandate to every harness at once, and the stub is read **before** the
contract it competes with — so the losing list is the one the project actually
maintains. Name the entrypoint pair and the read contract; let the contract say what
is read. **Two destinations are load-bearing and one is not:** the pair is what
`MEMORY_ARCHITECTURE.md` §9's self-check asserts, so it cannot be dropped; anything
beyond it survives through the entrypoint, and must be proved to before it is removed
([`MEMORY_ARCHITECTURE.md` §6](MEMORY_ARCHITECTURE.md)'s *"prove that destination by
destination"*).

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

The reference deployment — the one section of this file that is ANVIL's own instance rather than the portable standard. One row per registered doctrine, each linking to its record under [`docs/doctrines/`](docs/doctrines); the row carries the archetype, the check and a one-line summary, and the record carries what the doctrine proves in full. Enforced by [`scripts/check_doctrines.sh`](scripts/check_doctrines.sh)
via [`.githooks/pre-commit`](.githooks/pre-commit) (E3) + CI
([`.github/workflows/ci.yml`](.github/workflows/ci.yml), E4). Adopted by the
`DOCTRINE-ENFORCEMENT-ADOPTION` task tree (decision `0026`).

| Doctrine | Archetype | Check | Proves |
|---|---|---|---|
| `MEMORY-ARCH` | structural | `scripts/check_memory_architecture.sh` | the durable 4-layer memory-architecture invariants (`MEMORY_ARCHITECTURE.md` §9) — [record](docs/doctrines/memory-arch.md) |
| `KNOWLEDGE-MAP` | structural | `knowledge-map/scripts/check_knowledge_map.sh` | the derived `KNOWLEDGE_MAP.md` is in sync with its fact sources; every fact carries required front-matter; fact ids are unique — [record](docs/doctrines/knowledge-map.md) |
| `TASK-TREE-OWNERSHIP` | structural (scope-aware) | `scripts/check_task_tree_ownership.sh` | a staged code change co-stages an owning `docs/tasks/*.md` task file per the 2026-05-17 doctrine + `COMMIT.md` task-tree rule #2; pure non-code commits exempt — [record](docs/doctrines/task-tree-ownership.md) |
| `EVIDENCE-CITATIONS` | structural | `scripts/check_evidence_citations.sh` | every cited evidence bank has an authored `docs/evidence/<bank>.md` record or is classified in `docs/evidence/INVENTORY.md` — [record](docs/doctrines/evidence-citations.md) |
| `ENUMERATION-PARITY` | structural | `scripts/check_enumeration_parity.sh` | every **declared** docs/script enumeration pair is in parity with the set it mirrors — decision `0033` (`SHADOW-ENUMERATION-SWEEP.7`) — [record](docs/doctrines/enumeration-parity.md) |
| `README-GROWTH` | structural | `scripts/check_readme_growth.sh` | `README.md` stays a **landing page**: within the reviewed line **and** byte caps — [record](docs/doctrines/readme-growth.md) |
| `NO-BOOT-VOLUME-REFS` | structural | `scripts/check_no_boot_volume_refs.sh` | no tracked file stores on or points at the boot volume — an **absolute** `/tmp/` — [record](docs/doctrines/no-boot-volume-refs.md) |
| `TABLE-RENDER-FIDELITY` | structural | `scripts/check_markdown_tables.sh` | no tracked `*.md` table row over-splits past its header. A GFM row splits on every **unescaped** `\|` *before* inline parsing — [record](docs/doctrines/table-render-fidelity.md) |
| `BOOK-LINK-TARGETS` | structural | `scripts/check_book_link_targets.sh` | every markdown link target in `book/src` resolves to a real file **inside** `book/src` — decision `0046` (`BOOK-LINK-INTEGRITY.3`) — [record](docs/doctrines/book-link-targets.md) |
| `BOOK-CITATIONS` | structural | `scripts/check_book_citations.py` | task and decision references in book prose match the recorded limit, which can only fall — [record](docs/doctrines/book-citations.md) |
| `ARCHIVE-RETRIEVAL` | structural (oracle-backed) | `scripts/verify_changes_archive.sh` | every `docs/archive/` descriptor's retired content is still **retrievable** — [record](docs/doctrines/archive-retrieval.md) |
| `LIVE-DOC-CONTAINMENT` | structural | `scripts/check_live_doc_containment.py` | the live-document size-containment control plane is **finite** and every governed surface **obeys it** — [record](docs/doctrines/live-doc-containment.md) |
| `PASS-ORDER-CLAIMS` | structural | `scripts/check_pass_order_claims.sh` | a published *"runs last"* claim whose subject is read **structurally** names the last member of the scope its own sentence declares, joined against the order `src/gen/mod.rs` executes — the first doctrine here whose subject is a claim in prose, registrable only because it is a **join** and not a predicate over prose — [record](docs/doctrines/pass-order-claims.md) |
| `WORKFLOW-PARSE` | structural | `scripts/check_workflow_parse.sh` | every tracked `.github/workflows/*` and `action.yml` **parses**, and carries at least one document whose root is a mapping — `CI-GATE-HEALTH.7`, gating the class `.2` repaired — [record](docs/doctrines/workflow-parse.md) |
| `TREE-FORMATTED` | structural (scope-aware) | `scripts/check_tree_formatted.sh` | the tracked Rust source is **formatted** under the toolchain `ci.yml` pins, read rather than remembered — `CI-GATE-HEALTH.26`, on `.25`'s ruling. The one registered check that shells to a **toolchain**, which is why it is scope-aware: a pure-docs commit stays exempt and needs no `rustup` — [record](docs/doctrines/tree-formatted.md) |

Deterministic-oracle doctrines that run via `cargo test` (incl. `tests/snapshots.rs` byte-identical
reproducibility) and the local `tool_matrix --<surface>-gate` / `--phase*-gate` runs are the
strongest leg — they re-execute the real generator + downstream tools, so cited numbers are
independently re-verified. They are referenced here, not duplicated into pre-commit (§4(7)).

To add a doctrine here: write `scripts/check_<id>.sh` (§4 contract), add one line to the driver's
`DOCTRINES` array, add a row above, and write its record under `docs/doctrines/`. The
driver's meta-check fails if the script is missing; `ENUMERATION-PARITY` pair 1 fails if the row
is missing and pair 12 if the record is.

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
