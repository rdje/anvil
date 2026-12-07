# DUMP-HOOK-SANDBOX-PARITY: one dump hook was moved into the sandbox and its sibling was missed, so a published re-verification drops an untracked `.sv` in the repository root

## Metadata

- Tree ID: `DUMP-HOOK-SANDBOX-PARITY`
- Status: `done`
- Roadmap lane: Quality / data locality + path portability (cross-cutting; no phase reopened)
- Created: `2026-08-29`
- Last updated: `2026-12-07`
- Owner: repo-local workflow

## Goal

Every test-only dump hook writes into a **process-scoped sandbox derived from the repository
root**, and prints the path it wrote — so running a published re-verification leaves the tree
exactly as it found it.

## Non-Goals

- **Not a re-opening of `VOLUME-DATA-LOCALITY`.** That tree is `done` and its subject was
  **off-volume** writes — `/tmp`. This one is **on-volume and inside the repository**, which
  that tree's goal does not cover and its checks cannot see: `NO-BOOT-VOLUME-REFS` matches
  absolute boot-volume path *shapes*, and a bare relative filename has none.
- **Not a widening to every `fs::write`.** ANVIL writes corpora on purpose; the subject is the
  hooks a *reader* is told to run.
- **Not a gate proposal.** Whether anything can watch this class is `.2`'s question, asked after
  the one instance is repaired — and the honest starting position is that a file created and
  deleted between two commits leaves no tree for a pre-commit check to inspect
  ([`0054`](../decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) §(d)).

## Acceptance Criteria

- The one instance writes into a process-scoped sandbox under the repository root and prints
  the path, matching its already-correct sibling rather than inventing a second convention.
- Running the owning fact card's published command leaves `git status --porcelain
  --untracked-files=all` unchanged — verified by capture either side, not by inspection.
- Any figure this tree publishes has a producer a reader can run.

## Task Tree

- ID: `DUMP-HOOK-SANDBOX-PARITY`
  Status: `done`
  Goal: `Every test-only dump hook writes into a process-scoped sandbox under the repository root and prints the path.`
  Children: `.0` (register the tree), `.1` (repair the one instance), `.2` (choose coverage), `.3` (repair the helper)

- ID: `DUMP-HOOK-SANDBOX-PARITY.0`
  Status: `done`
  Goal: `Register this tree: one of ANVIL's two dump hooks writes to a BARE relative filename, so it lands in the repository root, untracked and un-ignored.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, and docs/TASK_TREE.md carries its row. The class is MEASURED rather than asserted, and the reason it needs a tree of its own rather than a leaf on VOLUME-DATA-LOCALITY is stated.`
  Verification: `FOUND BY REPRODUCTION, NOT BY READING, while REVERIFY-EXECUTABILITY.4c2 was making the two downstream-lint cards runnable. Running docs/knowledge/sequential-module-dedup.md's published command — ANVIL_DUMP_SEQ_MODULE_SV=1 cargo test --lib sequential_dedup_merged_design_is_downstream_clean — leaves a 963-byte anvil-seq-module-merged.sv in the REPOSITORY ROOT, untracked and matched by no .gitignore rule, so it shows up in git status and breaks the handoff-clean tree the project requires. THE CAUSE IS ONE LINE: src/ir/dedup.rs writes to the bare relative name anvil-seq-module-merged.sv, and cargo test runs with the crate root as its working directory. ITS SIBLING IS ALREADY CORRECT, which is what makes this a missed repair rather than a design gap: src/ir/compact.rs's ANVIL_DUMP_BISIM_SV hook calls crate::paths::process_scratch, creates the directory, writes inside it and PRINTS the path, with a comment citing VOLUME-DATA-LOCALITY.2 for the sandbox and CI-GATE-HEALTH.10 for the per-process scoping that stops two concurrent banking runs racing one file. So the convention exists, is documented in-line, and was applied to one of the two hooks. THE POPULATION IS MEASURED AND IT IS ONE: over every tracked .rs under src/, tests/ and examples/, 54 fs::write and File::create call sites across 69 files, of which exactly 1 takes a bare relative filename — src/ir/dedup.rs:1047 — and the repository declares exactly 2 ANVIL_DUMP_* hooks. Re-derive by extracting each call site's first literal argument and testing it for a path separator. WHY NOT A LEAF ON VOLUME-DATA-LOCALITY: that tree is done and its goal is that ANVIL writes nothing OFF-VOLUME. The repository root is on-volume, so this instance does not breach that goal and reopening a closed tree to hold it would misstate what that tree achieved. It is also invisible to the doctrine that looks nearest: NO-BOOT-VOLUME-REFS matches absolute boot-volume path shapes in tracked files, and a bare relative filename in a source literal has no shape to match. NO CODE CHANGED IN THIS COMMIT — registration only, so the DUT is byte-identical.`
  Commit: `DUMP-HOOK-SANDBOX-PARITY.0 — one hook went to the sandbox and its sibling did not`

- ID: `DUMP-HOOK-SANDBOX-PARITY.1`
  Status: `done`
  Goal: `Repair src/ir/dedup.rs's dump hook to match its already-correct sibling: process-scoped sandbox, directory created, path printed.`
  Acceptance: `COPY THE SIBLING, DO NOT INVENT A SECOND CONVENTION — one mechanism, never two. src/ir/compact.rs already does exactly this and carries the two citations that explain each half: crate::paths::process_scratch for the repository-derived sandbox (VOLUME-DATA-LOCALITY.2) and the per-process suffix so two concurrent banking runs on one clone write two files rather than racing one (CI-GATE-HEALTH.10). THE PRINTED PATH IS PART OF THE REPAIR AND NOT A NICETY: the sandbox directory carries the writing process's PID, so a caller cannot construct the path and the hook is useless to a reader unless it prints where it wrote — which is exactly what the sibling does and what REVERIFY-EXECUTABILITY.4c2 needs in order to capture it. UPDATE THE DOC COMMENT ABOVE THE TEST, which currently tells a reader to lint anvil-seq-module-merged.sv as though it were in the working directory. VERIFY AT THE TREE, not by inspection: capture git status --porcelain --untracked-files=all either side of a run of the hook and require an empty diff, on a QUIESCENT tree — the contamination REVERIFY-EXECUTABILITY.4c1 recorded. This is a src/ change, so cargo check --all-targets, cargo test and scripts/hygiene.sh all run, and tests/snapshots.rs must stay byte-identical: the hook is test-only and gated behind an env var, so the emitted RTL cannot move and a snapshot change here would be a real finding.`
  Verification: `REPAIRED BY COPYING THE SIBLING, AND VERIFIED AT THE TREE RATHER THAN BY INSPECTION. THE DEFECT, REPRODUCED BEFORE THE EDIT: running the hook left a 963-byte untracked anvil-seq-module-merged.sv in the repository root. AFTER: it writes a per-process anvil-seq-module-dump directory under .cache/anvil-sandbox/ and PRINTS that path on stderr, and git status --porcelain --untracked-files=all captured either side of a run shows an EMPTY diff — the acceptance this leaf named, taken on a quiescent tree. THE PATTERN IS THE SIBLING'S, NOT A SECOND CONVENTION: crate::paths::process_scratch for the repository-derived sandbox, create_dir_all, write inside it, print the path, and both of the sibling's citations carried across in the comment — VOLUME-DATA-LOCALITY.2 for the sandbox and CI-GATE-HEALTH.10 for the per-process suffix that stops two concurrent banking runs racing one file. THE PRINTED PATH IS LOAD-BEARING rather than decorative: the directory carries the writing process's PID, so no caller can construct it and the hook is useless to a reader without the line. THE DOC COMMENT ABOVE THE TEST IS CORRECTED TOO — it told a reader to lint anvil-seq-module-merged.sv as though it sat in the working directory, which is exactly the belief that made the defect invisible. AND THE PINNED-LINT GATE CAUGHT THE FIRST DRAFT OF THAT COMMENT: scripts/hygiene.sh went RED on 4 instances of clippy's doc list item without indentation, because a continuation line opening with a plus sign reads as a markdown list item — a lint that is not in this workstation's default set, which is the whole reason 0107 pinned the toolchain and COMMIT.md reads the pin rather than remembering it. Reworded, hygiene EXIT 0 on 1.98.0. Checks: cargo check --all-targets exit 0; cargo test exit 0 with tests/snapshots.rs BYTE-IDENTICAL, which is the claim that matters for a src/ change — the hook is test-only and env-gated, so the emitted RTL cannot move and a snapshot change here would have been a real finding; scripts/hygiene.sh EXIT 0 on the toolchain ci.yml pins; bash scripts/check_doctrines.sh 12 of 12 PASS.`
  Commit: `DUMP-HOOK-SANDBOX-PARITY.1 — the dump goes to the sandbox, like its sibling`

- ID: `DUMP-HOOK-SANDBOX-PARITY.2`
  Status: `done`
  Goal: `Decide whether anything watches the class, with recorded acceptance admitted as a legitimate outcome.`
  Acceptance: `DELIBERATELY LAST, on REVERIFY-EXECUTABILITY.3's precedent: a detector designed while the known instance is unrepaired is fitted to a broken baseline. THE HONEST STARTING POSITION IS THAT NO PRE-COMMIT CHECK CAN SEE THIS — an untracked file created and deleted between two commits leaves no tree to inspect (0054 (d)), which is the same structural ground TOOLBOX.md section 9 states for author scratch. So the candidates are a LEXICAL check over source (does any write call site take a bare relative literal?), which IS re-derivable from tracked files and is what .0 measured, or recorded acceptance. STATE THE CRY-WOLF RATE BEFORE PROPOSING EITHER: the population is 1 of 54 today, and a check that fires on 1 in 54 write sites has to be right about what the other 53 are doing. Must also say what the check would NOT catch — a path built at run time from a variable, which is most of them.`
  Verification: `At d62999dc, the census below found zero bare ordinary string filenames in 98 matched calls across 101 tracked Rust files. Both bare-literal controls matched, and the detector found the historical write in 834d2804^:src/ir/dedup.rs. It also missed the variable control with the same filename. There were zero false alarms in the current census and no current matches from which to estimate the precision of future alarms. Retain the two runtime checks. Both named hooks ran through the producer from a clean checkout. They printed process-specific paths in .cache/anvil-sandbox with 434 B and 963 B files. Every tool invocation accepted both, and Git porcelain was empty before and after. The producer's six self-checks also passed. The two prerequisite and path-handling defects found during this work are scheduled in .3.`
  Commit: `DUMP-HOOK-SANDBOX-PARITY.2 — verify dump destinations`

- ID: `DUMP-HOOK-SANDBOX-PARITY.3`
  Status: `done`
  Goal: `Keep the dump re-verification outcomes distinct and support an on-volume sandbox directory with spaces.`
  Acceptance: `Exercise the helper's real entry point for acceptance, a downstream rejection, an unavailable prerequisite, and a bare invocation (0, 1, 2 and 9). Run both hooks with tools installed and ANVIL_SANDBOX_ROOT set to a checkout-local path containing spaces. Require four accepting invocations per hook and unchanged Git porcelain. Preserve the existing hook names, printed path and tool modes.`
  Verification: `Before repair, a successful Cargo stub with no dump line and a missing-tool stub each produced exit 1 through SystemExit(message). For the real bisim fixture in a directory with spaces, both Yosys commands also exited 1 because the directory was embedded in read_verilog. The entry point now maps prerequisite and OS errors to 2. It resolves relative dump paths against the Cargo working directory and runs the tools in the fixture directory with the hook's fixed filename. --self-test passed 9 checks including the missing path and tool (2), a downstream rejection (1), and no requested hook (9). With ANVIL_SANDBOX_ROOT set to the repo-relative .cache/scratch/dump-hook-sandbox-parity.2/sandbox with spaces, invoked --hook bisim and --hook seq from .cache/scratch/dump-hook-sandbox-parity.2. Both returned 0 with four accepting tool invocations and unchanged Git porcelain.`
  Commit: `DUMP-HOOK-SANDBOX-PARITY.3 — fix dump check outcomes`

## Current Frontier

None. Both hooks and their shared helper are verified.

## Write-site census

Run the following from the checkout root. The mask excludes comments and strings from
call discovery while preserving offsets into the original source for the literal check.

```bash
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts python3 - <<'PY'
import re
import subprocess
from pathlib import Path
from validator_rule_coverage import mask_non_code

writes = re.compile(r'\b(?:fs\s*::\s*write|File\s*::\s*create)\s*\(')
literal = re.compile(r'\s*"[^"/\\\r\n]+"\s*(?:,|\))')

def census(source):
    calls = list(writes.finditer(mask_non_code(source)))
    return len(calls), sum(bool(literal.match(source[call.end():])) for call in calls)

files = subprocess.check_output(['git', 'ls-files', '--', '*.rs'], text=True).splitlines()
counts = [census(Path(path).read_text()) for path in files]
print(len(files), *map(sum, zip(*counts)))
old = subprocess.check_output(['git', 'show', '834d2804^:src/ir/dedup.rs'], text=True)
print('old dedup:', census(old))
for source in [
    'fs::write("fixture.sv", rtl)',
    'File::create("fixture.sv")',
    'fs::write(dir.join("fixture.sv"), rtl)',
    'let name = "fixture.sv"; fs::write(name, rtl)',
    '// fs::write("fixture.sv", rtl)',
]:
    print(census(source), source)
PY
```

## Decisions

- `2026-12-07` (`.2`): Verify each published hook by running it and comparing Git porcelain
  before and after. The lexical census detects the old literal but cannot establish where a
  runtime path resolves, and the current census has no matches that justify a new gate.
- `2026-08-29` (`.0`): **A CONVENTION THAT EXISTS IN ONE PLACE AND NOT ITS SIBLING IS THE
  CHEAPEST DEFECT THERE IS, AND NOTHING LOOKS FOR IT.** The correct pattern is written out in
  `src/ir/compact.rs`, in-line, with both of its citations — the sandbox
  (`VOLUME-DATA-LOCALITY.2`) and the per-process suffix (`CI-GATE-HEALTH.10`). The repair
  therefore costs a copy, and the only reason it went unmade for as long as it did is that
  **nothing compares two call sites that do the same job**. This is the same shape
  [`0113`](../decisions/0113-two-tool-dependencies-cannot-share-one-exit-code.md)'s entry in
  `DEVELOPMENT_NOTES.md` records for a pinned needle — *a convention that exists in one place
  and not its sibling is cheaper to copy than to re-derive* — arriving in source rather than
  in a record.
- `2026-08-29` (`.0`): **THE DOCTRINE THAT LOOKS NEAREST IS STRUCTURALLY BLIND TO IT.**
  `NO-BOOT-VOLUME-REFS` matches absolute boot-volume path **shapes** in tracked files. A bare
  relative filename in a source literal has no shape to match, and the file it produces is
  untracked, so neither half of that check can reach it. Recorded here rather than left for
  `.2` to rediscover: the gap is structural, not an oversight in the check.

## Open Questions

- **Should the two hooks share one helper rather than two copies of four lines?** A
  `dump_sv(env_var, dir_name, file_name)` in `crate::paths` would make the convention
  impossible to half-apply. Not blocking `.1`, which should copy first and generalize only if a
  third hook appears — two instances is the weakest possible evidence for an abstraction.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-29` | `.0` | `REPRODUCED, not read: running the fact card's own published command leaves a 963-byte untracked anvil-seq-module-merged.sv in the repository root, matched by no .gitignore rule. Population measured over tracked .rs under src/, tests/ and examples/: 54 write call sites across 69 files, exactly 1 with a bare relative literal (src/ir/dedup.rs:1047), and 2 declared ANVIL_DUMP_* hooks of which the sibling is already correct.` | `Registered. The class is one instance with an in-tree correct pattern to copy. VOLUME-DATA-LOCALITY is done and its goal is off-volume writes, which this is not, so a new tree rather than a reopened one. NO-BOOT-VOLUME-REFS is structurally blind to it. Registration only — no src/ changed, so the DUT is byte-identical.` |
| `2026-08-29` | `.1` | `Reproduced before the edit (963-byte untracked file in the repo root) and verified after it at the TREE: git status --porcelain --untracked-files=all either side of a run shows an EMPTY diff. cargo check --all-targets exit 0; cargo test exit 0 with tests/snapshots.rs byte-identical; scripts/hygiene.sh EXIT 0 on 1.98.0, the toolchain ci.yml pins; check_doctrines.sh 12/12 PASS.` | `The hook now writes a per-process anvil-seq-module-dump directory under .cache/anvil-sandbox/ and prints it, matching its sibling exactly. hygiene.sh went RED on the first draft of the doc comment — 4 clippy doc list item without indentation, a lint absent from this workstation's default set — which is 0107's pin earning its keep. Population 1 of 54 to 0 of 54. REVERIFY-EXECUTABILITY.4c2 is unblocked.` |
| `2026-12-07` | `.2` | Write-site census and controls above, `python3 scripts/reverify_downstream_dump.py --self-test` and `--hook bisim` / `--hook seq`, with `git status --porcelain --untracked-files=all` before and after both hooks. | Zero bare literals in 98 calls, six self-checks passed, four tool accepts for each hook and empty Git status at both boundaries. |
| `2026-12-07` | `.3` | `--self-test` covers exit codes 1, 2 and 9. Run `--hook bisim` with empty `PATH` using the absolute Python executable to check missing Cargo. Both real `--hook` runs from scratch exercise a directory with spaces and compare before and after Git porcelain. | Nine self-checks passed, missing Cargo exited 2, both real tool runs exited 0 with four accepts each, and Git porcelain was unchanged. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` (registration) | `DUMP-HOOK-SANDBOX-PARITY.0 — one hook went to the sandbox and its sibling did not` | Registration only; found by `REVERIFY-EXECUTABILITY.4c2` by reproduction. |
| `.1` | `DUMP-HOOK-SANDBOX-PARITY.1 — the dump goes to the sandbox, like its sibling` | One `src/ir/dedup.rs` hook plus its doc comment. Unblocks [`REVERIFY-EXECUTABILITY.4c2`](REVERIFY-EXECUTABILITY.md). |
| `.2` | `DUMP-HOOK-SANDBOX-PARITY.2 — verify dump destinations` | Keep the runtime checks and schedule the two helper repairs in `.3`. |
| `.3` | `DUMP-HOOK-SANDBOX-PARITY.3 — fix dump check outcomes` | Return the documented prerequisite status and run tools in the fixture directory. |

## Changelog

- `2026-08-29` (`.1`): the hook writes into a process-scoped sandbox and prints the path,
  copied from its sibling rather than re-invented; the doc comment above the test is corrected
  too. Population **1 of 54 → 0 of 54**. `scripts/hygiene.sh` caught the first draft of that
  comment on a clippy lint absent from this workstation's default toolchain, which is
  [`0107`](../decisions/0107-cis-lint-toolchain-is-pinned-and-it-is-a-second-pin-not-the-msrv.md)'s
  pin earning its keep. `REVERIFY-EXECUTABILITY.4c2` is unblocked.

- `2026-08-29` (`.0`): Created task tree. Found by reproduction while
  `REVERIFY-EXECUTABILITY.4c2` was making `sequential-module-dedup`'s downstream-lint claim
  runnable: the card's published command drops an untracked `.sv` in the repository root,
  because `src/ir/dedup.rs` writes to a bare relative filename while its sibling hook in
  `src/ir/compact.rs` already writes into a process-scoped sandbox and prints the path.
