# TASK-LEAF-COMMIT-SHADOW: every task-tree leaf records its commit hash twice, and 7 of the copies have already diverged

## Metadata

- Tree ID: `TASK-LEAF-COMMIT-SHADOW`
- Status: `done`
- Roadmap lane: Live-doc hygiene / task-tree record integrity
- Created: `2026-08-02`
- Last updated: `2026-12-07`
- Owner: repo-local task-tree workflow

## Goal

Each leaf in `docs/tasks/*.md` records the commit that completed it **in two places**: the leaf
record's `Commit:` field, and a row in the same file's `## Commit Log` table. Both are maintained by
hand, and they have drifted.

**Measured across all 82 trees before registering:**

| | count |
| --- | --- |
| leaf records | **625** |
| leaf records carrying a `Commit:` field | **424** |
| trees carrying a `## Commit Log` table | **81 of 82** |
| leaves marked `done` | **411** |
| leaves marked `done` **whose `Commit:` is still `pending`** | **7** |
| leaf field says `pending` while the tree's own Commit Log row names a hash | **1** (live) |

The 7 stale leaves are `COVERAGE-STEERED-GENERATION.4`, `LOCAL-REFERENCE-CACHE.3`,
`OVERFLOW-DESTINATION-INSTRUMENTATION.6/.7/.8/.10`, and `UNGATED-PRACTICE-AUDIT.1` — the last of
which is the live divergence: its leaf reads `pending` while its Commit Log row reads `0e4654f`.

**None of the seven were created by the session that found them.** They are pre-existing, spread
across four unrelated trees and many weeks, which is what makes this a class rather than an incident.

## Why this is a shadow, not a hygiene lapse

Decision [`0033`](../decisions/0033-shadow-enumeration-classification.md) classifies a hand-kept copy
of a fact that is derivable elsewhere as a **shadow**, whose repair is **R1 — delete the copy**. Two
independent derivations exist for a leaf's commit:

1. **The Commit Log table**, in 81 of 82 trees, which is *strictly richer* — it carries the hash, the
   commit subject, and a notes column the leaf field has no room for.
2. **Git history itself.** `.githooks/commit-msg` **rejects a subject that names no leaf**, so
   `git log --grep=<leaf id>` is a total, deterministic derivation, not a best-effort search. This is
   `COMMIT.md` task-tree rule 1's own statement: *"hashes can be backfilled into the tree later, but
   the leaf ID cannot"* — the leaf ID is the durable join key; the hash is a convenience cache.

`feedback_full_factorization` (**one mechanism, never two**) is decided against the second copy, and
the 7 stale leaves are the predicted consequence arriving on schedule.

`.1` tested the proposed Git derivation and found completed leaves whose commits use a
different ID. [Decision 0145](../decisions/0145-retain-historical-task-commit-references.md)
records the result and the narrower repair.

## How it was found — and why the finding is not "be more careful"

A session backfilling a hash into `BOOK-PARAGRAPH-BLOBS.4` wrote it into `.1`'s field instead: a
scripted replace matched the **first** `` Commit: `pending` `` in the file, and `.1`'s field was
`pending` **even though its Commit Log row already named `df7bc6e`**. The mis-target was possible
*because the shadow was already stale*. Fixing the typing does not remove the class; removing the
second copy does.

That episode also produced [[matched-mutation-is-not-the-intended-mutation]] — an asserted match
proves an edit *happened*, not that it happened *where you meant*. That card is the operating rule.
This tree is the structural repair underneath it.

## Non-Goals

- **Not a new doctrine check, and this is a decision rather than an omission.** Registering a gate
  that a `done` leaf must not carry `Commit: pending` would be **watching harder instead of removing
  the need** — the precedence [`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)
  sets and `DOCTRINE_ENFORCEMENT.md` §9 counts over-gating as a defect in its own right. A gate here
  would also **cry wolf**: `done` + `pending` is the *legitimate* state of a leaf between its work
  commit and its backfill commit, which is the false-alarm failure decisions `0038` and `0045`
  measured and disqualified. If `.1` concludes the field must stay, a gate becomes arguable again —
  and only then.
- **Not a change to the Commit Log table.** It is the surviving mechanism, not a subject of repair.
- **Not a history rewrite.** `0031`: stale fields are corrected forward, never amended away.
- **No `src/` change.** Docs-only ⇒ DUT byte-identical.

## Acceptance Criteria

- `.1` **decides** between R1 (delete the per-leaf `Commit:` field; the Commit Log table is the single
  mechanism) and the alternative it must state before choosing (keep the field and justify the second
  copy against `feedback_full_factorization`). The decision lands as a **decision record**, because it
  changes a repo-wide convention that 82 files and `COMMIT.md` task-tree rule 2 depend on.
- The **derivation is proven, not assumed**, before any field is deleted: for every leaf id, show that
  `git log --grep` resolves the completing commit, and state the exact residue — including leaves
  whose commits predate the `commit-msg` hook, and the rule that separates a work commit from its
  `backfill the landed commit hash` follow-up.
- If R1 lands, `docs/TASK_TREE_README.md` and `docs/tasks/TEMPLATE.md` are updated in the same slice —
  a convention that survives only in 82 already-written files is not a convention.
- The 7 stale leaves are resolved either way: repaired if the field stays, removed if it goes.

## Task Tree

- ID: `TASK-LEAF-COMMIT-SHADOW`
  Status: `done`
  Goal: `A leaf's completing commit is recorded once, and that record cannot go stale by hand.`
  Children: `.0` (register, **done**), `.1` (decide R1 vs keep, with the derivation proven), `.2` (execute the decision across 82 trees and the schema docs), `.3` (the container-status cascade — a second hand-kept record that goes stale silently)

- ID: `TASK-LEAF-COMMIT-SHADOW.0`
  Status: `done`
  Goal: `Register the finding with a denominator, before proposing any repair.`
  Acceptance: `Measured across every tree, not sampled: the denominator, the stale count, and the divergence count. States why a gate is NOT the first move, so a later session does not re-derive that.`
  Verification: `625 leaf records / 424 with a Commit: field / 411 done / 7 done-but-pending / 1 live leaf-vs-row divergence, across 82 trees. Ownership search run: MEMORY-ARCH checks decision indexing, TASK-TREE-OWNERSHIP checks co-staging, CHANGES-ENTRY-PLACEMENT checks entry position — none owns task-leaf field integrity, so this is a first mechanism, not a second.`
  Commit: `aaeb01c`

- ID: `TASK-LEAF-COMMIT-SHADOW.1`
  Status: `done`
  Goal: `Decide R1 (delete the per-leaf Commit: field) against the stated alternative, and prove the derivation before anything is deleted.`
  Acceptance: `A decision record. The derivation from git log --grep must be MEASURED over all 424 fields with the residue stated — commits predating the commit-msg hook, and the work-commit vs backfill-commit disambiguation rule. "Keep the field" is a legitimate outcome, but it must answer feedback_full_factorization rather than skip it.`
  Verification: `At aaeb01c^ the current parser finds 625 node records and 425 Commit fields across 81 task files. Requiring the backtick to close immediately after its status token reproduces 424 fields. The extra field belongs to BOOK-PARAGRAPH-BLOBS.3, whose split status contains prose inside the backticks. The 82nd Markdown file is TEMPLATE.md. At 849fcea6, 1109 completed leaves carry Commit fields: 974 with one exact non-backfill subject prefix, 66 with multiple, and 69 with none. The fields include 66 references to pre-hook commits and 60 references outside the candidate set, with possible overlap. A literal search has no hits for two leaves. The diff at 4aad8403 proves the completion of TRUST-HARDENING.8b under the .49 subject, and 997b0a62 proves the pre-hook Phase 8 spelling. Keep historical references under decision 0145. The seven current pending leaf fields are enumerated by the audit below.`
  Commit: `TASK-LEAF-COMMIT-SHADOW.1 — retain historical commit references`

- ID: `TASK-LEAF-COMMIT-SHADOW.2`
  Status: `done`
  Goal: `Resolve the stale references on mutable records under decision 0145.`
  Acceptance: `Review the original seven cases and the current pending leaf fields. Use the historical record and Git diff to identify a real completion before filling each stale reference. Keep each sealed record byte-identical and record any unresolved source explicitly. Review each edited node's exact ID and confirm that the verification and subject still identify the same work. Run the normal repository checks.`
  Verification: `Review of completed nodes found ten pending Commit fields, including three containers. For each, the named revision changes its exact record to done or adds a completed record. Replaced the eight mutable fields by structural ID across five files. Filled the IR node-order container's pending Verification with its two verified children and decision 0127. The two sealed files remain byte-identical. Their completion references are recorded below.`
  Commit: `TASK-LEAF-COMMIT-SHADOW.2 — repair stale commit references`
- ID: `TASK-LEAF-COMMIT-SHADOW.3`
  Status: `done`
  Goal: `Measure the container-status cascade across all 90 trees: containers left active/pending whose every descendant leaf is done, and decide whether a container status should be hand-kept at all.`
  Acceptance: `REGISTERED 2026-08-13 BY LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a, WHICH FOUND IT AND MAY NOT FIX IT. Sealing docs/tasks/STRUCTURED-EMISSION-EXPANSION.md exposed SIX containers reading active/pending -- .6b.2, .10, .10b, .12, .12b, .12b.2 -- whose every descendant leaf is done: a cascade nobody closed. That leaf left them exactly as landed and was right to (a rollover changes no node status, and a normalization pass over a task file is what TOOLBOX.md section 10 measured matching 22 landed records by accident), but the tree that owns docs/tasks/ containment is not the tree that owns record integrity. IT BELONGS HERE AND NOT IN A NEW TREE, and that correction is the registering leaf's own: .16b3a first reported this as needing a tree it could not register, because docs/TASK_TREE.md has no room for a row (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.12a). That framing was wrong -- the subject is a hand-kept task-record field that goes stale silently, which is EXACTLY this tree's goal in its own words, so it needs a LEAF in a tree that already has a row, not a tree of its own. A blocked intake path is not a licence to leave a finding unowned; look for the tree that already owns the subject first. WHAT THIS LEAF MUST PRODUCE: (1) THE DENOMINATOR FIRST, the discipline .0 set -- how many containers exist across all 90 trees, how many are non-done with every descendant leaf done, and how many trees are affected. Not sampled. (2) THE SHAPE TEST, decision 0033 rule (a) applied honestly: a container's status is DERIVABLE from its children (the Node Rules already say a container must not be done until every child is done, deferred or superseded), it is GROWTH-COUPLED (every closed child can change it), and it is SILENT (nothing fails when it drifts). If all three hold it is the same shadow as the Commit: field this tree already owns, and the same rung-R1 question applies: DELETE the hand-kept status and derive it, or keep it and gate it. (3) THE CONSEQUENCE FOR EVERY READER, because the status is read by more than a human: task_tree_digest.py's CLOSED_STATUSES decides which nodes are reported open, task_collection_seal_probe.py's TERMINAL_STATUSES decides the terminal/open split, and gen_task_index.py publishes the TREE status into an ENUMERATION-PARITY tuple. A derived container status changes what all three report. WHAT IT MAY NOT DO: it may not bulk-edit landed records to make a number look better -- that is the operation 0038 and 0031 forbid and TOOLBOX.md section 10 measured -- and it may not touch a leaf's status, which is authored evidence rather than a derivable roll-up.`
  Verification: `At 8160409b, 118 trees contain 375 container records. Child lists resolve for 369 of those. Among 69 active or pending containers, 35 across 17 files have every resolved descendant leaf done and a complete child list. Two active or pending lists use ranges and are excluded from that count. Of the 35 candidates, 18 are sealed. The 17 mutable candidates comprise seven finished subcontainers, two roots whose metadata was already done, and eight roots with ongoing scope. Corrected the nine verified statuses and filled the preset container's pending completion fields. Keep authored status because child completion is a prerequisite for container acceptance. The digest shows node status, the seal probe and index use tree metadata, and the frontier selects only leaves.`
  Commit: `TASK-LEAF-COMMIT-SHADOW.3 — reconcile completed container statuses`

## Current Frontier

None. The historical references and verified container statuses are reconciled.

## Historical commit audit

Run the census from the checkout root. Direct Commit Log rows are counted by
their first cell and grouped references may be absent from that count. An exact
subject candidate is only a starting point for the diff review.

```bash
PYTHONDONTWRITEBYTECODE=1 python3 - 'aaeb01c^' 849fcea6 <<'PY'
from collections import Counter, defaultdict
import re
import subprocess
import sys

NODE = re.compile(r'^- ID: `([^`]+)`[ \t]*$', re.M)
STATUS = re.compile(r'^  Status:[ \t]*`?([a-z_]+)', re.M)
FIELD = re.compile(r'^  Commit:[ \t]*(.+)$', re.M)
UNIT = re.compile(r'^([A-Z][A-Z0-9-]+(?:\.[0-9][0-9A-Za-z]*)+)(?:\s|$)')
SHORT_HASH = re.compile(r'^`?([0-9a-f]{7,40})(?:`|\s|$)')


def git(*args):
    return subprocess.check_output(['git', *args], text=True)


def read_history(rev):
    exact, titles = defaultdict(list), defaultdict(list)
    raw = git('log', '-z', '--format=%H%x00%s%x00%b', rev).split('\0')
    messages = []
    for sha, subject, body in zip(raw[0::3], raw[1::3], raw[2::3]):
        match = UNIT.match(subject)
        backfill = subject.lower().endswith('backfill the landed commit hash')
        if match and not backfill:
            exact[match[1]].append(sha)
        titles[subject].append(sha)
        messages.append(subject + '\n' + body)
    return exact, titles, messages


def refs(field, titles, hashes):
    first = SHORT_HASH.match(field)
    if first:
        return [sha for sha in hashes if sha.startswith(first[1])]
    return titles[field.strip().strip('`')]


def inspect(rev):
    exact, titles, messages = read_history(rev)
    hashes = [sha for group in titles.values() for sha in group]
    earlier = set(git('rev-list', '2d01e8eb^').splitlines())
    files = [p for p in git('ls-tree', '-r', '--name-only', rev, '--', 'docs/tasks').splitlines()
             if p.endswith('.md') and not p.endswith('/TEMPLATE.md')]
    rows = Counter(trees=len(files))
    pending = []
    for path in files:
        text = git('show', f'{rev}:{path}')
        name = path.removeprefix('docs/tasks/').removesuffix('.md')
        table = text.partition('\n## Commit Log\n')[2].split('\n## ', 1)[0]
        table_ids = set()
        for line in table.splitlines():
            if line.startswith('|'):
                left = line.split('|')[1].strip()
                first = re.match(r'^`?(\.[0-9][0-9A-Za-z.]*)`?(?:\s|$)', left)
                if first:
                    table_ids.add(name + first[1])
                for token in re.findall(r'`([^`]+)`', left):
                    if UNIT.fullmatch(token):
                        table_ids.add(token)
        nodes = NODE.split(text)
        for task, raw in zip(nodes[1::2], nodes[2::2]):
            record = re.split(r'^## ', raw, maxsplit=1, flags=re.M)[0]
            status, field = STATUS.search(record), FIELD.search(record)
            if not status:
                continue
            rows['node records'] += 1
            if not field:
                continue
            container = bool(re.search(r'^  Children:', record, re.M))
            rows['all commit fields'] += 1
            if re.match(r'^  Status: `[a-z_]+`', status[0] + record[status.end():]):
                rows['fields with a closed status span'] += 1
            rows['container fields' if container else 'leaf fields'] += 1
            if status[1] != 'done' or container:
                continue
            rows['done leaf fields'] += 1
            rows['table has a direct row' if task in table_ids else 'table has no direct row'] += 1
            candidates = exact[task]
            rows['exact start: zero' if not candidates else 'exact start: one' if len(candidates)==1 else 'exact start: many'] += 1
            rows['no substring hit'] += not any(task in message for message in messages)
            values = refs(field[1], titles, hashes)
            rows['prehook field reference'] += bool(set(values) & earlier)
            rows['reference outside exact start'] += bool(values) and not bool(set(values) & set(candidates))
            rows['missing both exact start and reference'] += not candidates and not values
            rows['exact field reference'] += bool(values)
            if field[1].strip('`') == 'pending':
                pending.append(task)
    print(rev)
    for name in sorted(rows):
        print(f'{name}: {rows[name]}')
    print('done-pending:', ', '.join(pending))

for revision in sys.argv[1:] or ['HEAD']:
    inspect(revision)
PY
```

## Container-status audit

Run the check at `8160409b` and at the current revision. The check follows
explicit child references. Abbreviated ranges, missing nodes, and cycles
are reported separately. A parent enters the candidate list only when its
entire descendant list resolves and every descendant leaf is done.

```bash
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts python3 - 8160409b <<'PY'
from collections import Counter, defaultdict
from pathlib import Path
import re
import subprocess
import sys

from frontier_integrity import parse_text, tree_status_text

CHILD = re.compile(r'(?<![A-Za-z0-9._-])((?:[A-Z][A-Z0-9-]+)?(?:\.[0-9][0-9A-Za-z]*)+)(?![A-Za-z0-9._-])')
RANGE = re.compile(r'`?\.[0-9][0-9A-Za-z.]*`?\s*(?:–|\.\.|\bthrough\b)\s*`?\.')


def git(*args):
    return subprocess.check_output(['git', *args], text=True)


def inspect(revision):
    paths = [path for path in git('ls-tree', '-r', '--name-only', revision, '--', 'docs/tasks').splitlines()
             if path.endswith('.md') and not path.endswith('/TEMPLATE.md')]
    database, statuses, locations = {}, {}, defaultdict(list)
    for path in paths:
        text = git('show', f'{revision}:{path}')
        database[path], _ = parse_text(text)
        statuses[path] = tree_status_text(text)
        for task in database[path]:
            locations[task].append(path)

    def terminal(path, task, trail):
        site = path, task
        if site in trail:
            return [], {f'cycle at {task}'}
        entry = database[path][task]
        if 'Children' not in entry:
            return [(task, entry.get('Status'))], set()
        children = entry['Children']
        if RANGE.search(children):
            return [], {f'range in {task}'}
        ids = CHILD.findall(re.sub(r'\([^)]*\)', '', children))
        if not ids:
            return [], {f'no list in {task}'}
        root = task.split('.')[0]
        leaves, unknown = [], set()
        for child in ids:
            if child.startswith('.'):
                child = root + child
            if child in database[path]:
                child_path = path
            elif len(locations[child]) == 1:
                child_path = locations[child][0]
            else:
                unknown.add(child)
                continue
            below, issues = terminal(child_path, child, trail | {site})
            leaves.extend(below)
            unknown.update(issues)
        return leaves, unknown

    totals = Counter(trees=len(paths))
    candidate_files = set()
    for path in paths:
        for task, entry in database[path].items():
            if 'Children' not in entry:
                continue
            totals['containers'] += 1
            leaves, unknown = terminal(path, task, set())
            status = entry.get('Status')
            totals['unresolved lists'] += bool(unknown)
            finished_leaves = not unknown and leaves and all(state == 'done' for _, state in leaves)
            if finished_leaves and status != 'done':
                totals[f'all leaves done, status {status}'] += 1
            if status in ('active', 'pending'):
                totals['active or pending'] += 1
                if unknown:
                    print('unresolved', Path(path).stem, task, ', '.join(sorted(unknown))[:160])
                    totals['unresolved active or pending'] += 1
                elif finished_leaves:
                    candidate_files.add(path)
                    print('all leaves done', statuses[path], task, len(set(leaves)))
                    totals['all leaves done, active or pending'] += 1
                    totals['sealed candidates' if statuses[path] == 'sealed' else 'mutable candidates'] += 1
    totals['trees with candidates'] = len(candidate_files)
    print(dict(sorted(totals.items())))

inspect(sys.argv[1] if len(sys.argv) > 1 else 'HEAD')
PY
```

| Reconciled container | Completion evidence |
| --- | --- |
| `AGGREGATE-ARRAY-PACKING` | Tree metadata and all five leaves already read `done`. |
| `CONE-DECOMPOSITION` | Tree metadata and all seven leaves already read `done`. |
| `DOWNSTREAM-ADAPTER-EXPANSION.2a` | Registry, catalogue resource, and validation routing are complete through `9980ceeb`. |
| `IDENTITY-DEEPENING.3b.2` | The implementation and verification children both close, through `fcddc1c1`. |
| `KNOB-ERGONOMICS-AND-PRESETS.2` | `d7310879` lands the final catalogue child while the preset documentation is already done. |
| `REVERIFY-EXECUTABILITY.3` | The measurement and ruling both close through `77b97565`. |
| `SEMANTIC-INTROSPECTION-EXPANSION.12b` | The analysis and its MCP surface close through `ea28272a`. |
| `SEMANTIC-INTROSPECTION-EXPANSION.13b` | The analysis and its MCP surface close through `b2fa0cff`. |
| `TRUST-HARDENING.15` | Packaging, maintenance documentation, and the dependency check close through `689d3d98`. |

## Decisions

- `2026-12-07` (`.3`): Retain authored container status. A child rollup can find
  candidates. The container's own goal determines when to close it. Open-ended
  roots can stay active after all currently listed children are complete.
- `2026-12-07` (`.1`): Preserve historical completion references. Exact subject prefixes
  are a useful candidate search. Alias and cross-leaf completions require the authored
  reference or a direct check of the historical task diff. See decision 0145.
- `2026-08-02` (registration): **Measured before registering, with a denominator.** *"I mistyped a
  backfill twice"* is an incident; **7 stale leaves of 411 done, across four unrelated trees and many
  weeks, none authored by the session that found them** is a class. Without the denominator this
  would have been filed as carelessness and closed with a resolution to be careful.
- `2026-08-02` (registration): **A gate was considered first and rejected first.** The obvious repair
  — fail the commit when a `done` leaf carries `Commit: pending` — is rejected on two independent
  grounds: it watches a hand-maintained duplicate instead of removing it (`0047`), and it cries wolf
  on the legitimate window between a work commit and its backfill (`0038` / `0045`). Recorded so the
  option is visibly *decided*, not overlooked.
- `2026-08-02` (registration): **Registered rather than repaired in passing.** Repairing the 7 stale
  fields would have been a two-minute edit that left the mechanism that produces them intact — and
  the repo would have looked clean while the class stayed live.

## Verified completion references

For each row, compare the task record at the revision and its parent. The exact
node either appears with status `done` or changes to that status in the commit.
`git show REV -- docs/tasks/TREE.md` shows the change. Sealed records retain their
original fields and use this table as a subsequent clarification.

| Task | Completion commit | Reference |
| --- | --- | --- |
| `COVERAGE-STEERED-GENERATION.4` | `1b855897` | Updated its field to the commit that completed child `.4c` and closed the container. |
| `IR-NODE-ORDER-CLAIM.2` | `0eec5096` | Updated its field to the commit that completed `.2b` and closed the container. |
| `LOCAL-REFERENCE-CACHE.3` | `8a6dcf30` | Updated the field for the completed reference-cache policy decision. |
| `OVERFLOW-DESTINATION-INSTRUMENTATION.6` | `bb446fcf` | Updated the field to the long-line repair. |
| `OVERFLOW-DESTINATION-INSTRUMENTATION.7` | `6b00357b` | Updated the field to the table-rendering repair. |
| `OVERFLOW-DESTINATION-INSTRUMENTATION.8` | `567d2846` | Updated the field to the index classification. |
| `OVERFLOW-DESTINATION-INSTRUMENTATION.10` | `dd3aadc4` | Updated the field to the push-cadence record. |
| `UNGATED-PRACTICE-AUDIT.1` | `0e4654fe` | Updated the field to agree with the Commit Log and the status transition. |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4b` | `593efd4e` | Sealed. Its `.4b2` commit closed the container. |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.48` | `7870e47c` | Sealed. This commit completed the byte and line axis ruling. |

## Open Questions

- **Is `git log --grep=<leaf id>` genuinely total?** The `commit-msg` hook makes it so *going
  forward*; leaves completed before the hook existed may not be reachable. `.1` must measure the
  residue rather than assume it is empty.
- **How is a work commit told from its backfill?** Both subjects name the same leaf, so a naive
  `--grep` returns 2–3 commits per leaf. The rule (oldest match, or "subject does not end in
  *backfill the landed commit hash*") must be stated and measured, not inferred at read time.
- **Does the Commit Log table need the same scrutiny?** It is the surviving mechanism under R1, so a
  divergence *inside* it would be unrecoverable. `.1` should count rows against completed leaves.

## Blockers

- `.1` scoped the repair to mutable records. The sealed-member restriction below remains
  in force, and no longer blocks `.2`.
- **`.2`'s sweep can no longer assume every member of `docs/tasks/` is writable, and it is one of them that changed.** `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` was `sealed` `2026-08-13` ([`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md)) and carries **56** `Commit:` fields. A sealed file may not be written, so a mechanical deletion across *all* trees must either **exclude** that member — leaving the collection inconsistent on the very field the sweep normalizes — or **breach** the seal. **Blocks `.2`, not `.1`.** *Unblock condition:* `.1`'s decision record states which, and if it excludes, states how a reader of the sealed file knows the field there is pre-sweep. Found while auditing `0064`'s cost claim, recorded at [`0065`](../decisions/0065-a-shared-host-is-not-a-shared-leaf.md) §(d) — the general form is that **sealing a member removes it from the domain of every registered sweep over the collection**, which a rollover costing only its own bytes does not surface.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-02` | `.0` | `Measured over all 82 docs/tasks/*.md (TEMPLATE.md excluded): 625 leaf records, 424 carrying a Commit: field, 411 marked done, 7 done-but-pending, 1 live leaf-vs-Commit-Log divergence (UNGATED-PRACTICE-AUDIT.1: leaf pending, row 0e4654f). 81 of 82 trees carry a Commit Log table. Ownership search run against MEMORY-ARCH, TASK-TREE-OWNERSHIP and CHANGES-ENTRY-PLACEMENT: none owns task-leaf field integrity.` | `registered` (docs-only; DUT byte-identical) |
| `2026-12-07` | `.1` | Audit at `aaeb01c^` and `849fcea6`, plus direct Git lookups for the alias and pre-hook completion. | A subject-prefix search leaves 69 of 1109 completed leaf fields without a candidate and 66 with multiple. Preserve the authored references. |
| `2026-12-07` | `.2` | Compared each named node at the completion commit and its parent, reran the pending-field census and checked both sealed-file diffs. | Eight mutable fields corrected. The only two pending fields in completed records belong to the unchanged sealed files, whose commits are recorded above. |
| `2026-12-07` | `.3` | Resolve declared child lists, read the completion evidence for each mutable candidate, and verify exact node status and repository frontiers. | Nine statuses repaired. Eight open-ended roots retain their state. The original six examples and twelve other candidates are in sealed files. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` (registration) | `aaeb01c` — `TASK-LEAF-COMMIT-SHADOW.0 — register the twice-recorded leaf commit hash` | Docs-only. `.0` is this repo's registration-commit convention, required because `.githooks/commit-msg` rejects a subject naming no leaf. |
| `.1` | `TASK-LEAF-COMMIT-SHADOW.1 — retain historical commit references` | Record the lookup limits and the decision to preserve the references. |
| `.2` | `TASK-LEAF-COMMIT-SHADOW.2 — repair stale commit references` | Update eight mutable task records and document the two sealed references. |
| `.3` | `TASK-LEAF-COMMIT-SHADOW.3 — reconcile completed container statuses` | Close nine verified mutable containers and clarify the status rule. |

## Changelog

- `2026-08-13`: **`.3` registered** by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` —
  the container-status cascade, a second hand-kept task-record field that goes stale silently.
  It was first reported as needing a tree of its own, which was the wrong frame: the subject is
  this tree's goal in its own words, so it needs a **leaf** here rather than a row
  `docs/TASK_TREE.md` currently has no bytes for (`.12a`).
- `2026-08-02`: Created from a measurement taken while backfilling a hash into the wrong leaf. Each
  leaf records its completing commit **twice** — in the leaf's `Commit:` field and in the tree's
  `## Commit Log` row — and **7 of 411 done leaves** carry a stale `pending` field, one of them
  contradicting its own Commit Log row. The duplicate is a
  [`0033`](../decisions/0033-shadow-enumeration-classification.md) **shadow**: the Commit Log table
  is strictly richer, and `git log --grep` is a total derivation because `.githooks/commit-msg`
  rejects a subject that names no leaf. A gate was **considered and rejected first** — it would watch
  a hand-maintained copy instead of removing it (`0047`), and would cry wolf on the legitimate window
  between a work commit and its backfill (`0038`/`0045`). The repair is therefore **R1 — delete the
  copy** — but only after `.1` proves the derivation is total and states its residue.
