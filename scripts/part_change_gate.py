#!/usr/bin/env python3
"""The per-part change gate — what a commit CHANGES in one part, and the assertions over it.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3`, run as one leg of `MEMORY-ARCH` and NOT as a
twelfth doctrine: decision `0065` §(b) binds both this leg and `UNGATED-PRACTICE-AUDIT.10` to
that host on the `.26` precedent, and a twelfth id carrying either subject falsifies `0065`
rather than implementing it. `MEMORY-ARCH` already owns the structural well-formedness of
layer B, and `check_task_tree_ownership.sh` exits 0 early on a no-code commit — precisely the
commit class that edits these files — so a leg there would be dead on arrival.

ASSERTION 1 — a task file's `- Last updated:` field may not GROW.
`docs/TASK_TREE.md` *Required Task File Sections* asks Metadata for a *last updated date*,
*"overwritten in place and never grown"*. Decision `0063` could only write that as prose, and
named its own gap in §(f): *"the next author who appends a `Previously` link gets a green
commit."* Replayed through this predicate over every commit that touched the collection
(`--replay`, so the figure is re-derivable rather than recollected): **248 of 314 at-risk
rewrites grew the field — 79.0 %, +72,360 B across 44 parts.**

**That is a RATE, and it is stated as one because the bare count was not enough to reason
with.** `-2.24` corrected this method after `0067` used the count to publish a claim that does
not hold: *"every commit since is clean — that is E1 working."* The window it read had **zero
exposure**. Of the field edits since the rule landed, every one was a bare `YYYY-MM-DD` token
swap, which is byte-neutral **by construction** and cannot violate a growth predicate however
it is written. A clean window with nothing in it is `DOCTRINE_ENFORCEMENT.md` §9's vacuous
pass, and printing a numerator with no population is what made the claim unfalsifiable. So the
replay now reports its denominator and refuses the reading: an all-neutral window prints
`EXPOSURE TO THE PREDICATE IS ZERO` rather than a clean bill.

The honest justification for this leg is therefore the rate, not the observance: **four times
in five, someone who rewrote that field's narrative grew it.** E1's ceiling (`0047`: a helper
cannot compel its own use) is why a gate exists at all; it is not evidence that E1 had been
working.

GRANDFATHERED BY CONSTRUCTION, so no pinned set is needed (unlike `EVIDENCE-CITATIONS` §1):
the baseline is whatever landed, read from git per part, so the two frozen chains at 33,890 B
and 21,782 B can never be a breach. `0038` / `0031` forbid retro-editing them, and this check
would fail its own baseline if anyone tried to earn headroom that way.

THREE PREMISE CORRECTIONS, each measured before the predicate was written, because the
adopted acceptance requires re-confirming rather than inheriting:

1. **The predicate is over the FIELD REGION, not "its `- Last updated:` line".**
   `docs/tasks/DIFFERENTIAL-SIMULATION.md` carries **two** such lines, so the singular is not
   well-defined — and a per-line predicate is escapable by appending a *new* line instead of
   growing an existing one. That is a **third syntax** for the same defect, after the `+`/`;`
   accretion inside one parenthetical (`SEMANTIC-INTROSPECTION-EXPANSION`, the widest at
   33,890 B) and the `Previously …` chain (2 of 92 fields). Writing the predicate against the
   sum over the region is `0063` §(a)'s own rule — *against the CONTRACT, never against the
   syntax the worst instance happens to use* — applied to a syntax `0063` had not yet seen.

2. **The assertion is ONE-SIDED, and that is measured rather than assumed.** History holds
   **66 shrink events across 27 parts**, and inspecting them shows what they are: the
   contract's own *overwrite in place* producing a shorter value (`0882141`: a 135 B field
   replaced by a 127 B one). A two-sided predicate would fire on compliance. `0063` §(d)'s
   *"a shrinking number is a failure"* is a claim about the **aggregate** `## metadata`
   figure, where a shrink means something was deleted — not about one part's field.

3. **The census is 92 field lines over 91 parts, 72,716 B** (`--census`), not the 90 fields
   the adopted acceptance quotes: the count moved with two rollovers and was already off by
   two when written. The whole `docs/tasks/` directory holds a 93rd line, in `TEMPLATE.md`,
   which is not a part. Nothing in the predicate depends on any of these numbers — which is
   why they are recorded here and nowhere the gate reads.

THE COMPARISON BASIS IS DECIDED AND NAMED — the trap the adopted acceptance demands be
answered, since worktree / index / `--cached` differ on a partially-staged commit:

    staged   the index differs from HEAD  ->  before = HEAD,    after = the INDEX
    tip      the index matches HEAD       ->  before = HEAD~1,  after = HEAD
    none     no HEAD~1 and a clean index  ->  nothing is comparable; every part is exempt

**The index, never the worktree**, because the index is what lands: an unstaged growth is not
in the commit, and failing on it would block a commit for a change it does not contain.

**The `tip` fallback is what keeps the check from passing vacuously at the one layer that
cannot be bypassed.** After the commit — which is every CI checkout and every clean tree —
worktree, index and HEAD are the same object, so a *worktree vs HEAD* comparison is
identically empty and would report green for every part forever. That is
`DOCTRINE_ENFORCEMENT.md` §9's vacuity failure arriving at E4. Comparing HEAD against HEAD~1
there asks the same question about the same change, one commit later.

**Honest limit, stated rather than discovered:** the `tip` basis reads the TIP commit only. A
growth in an earlier commit of a multi-commit push is caught by that commit's own pre-commit
run, and if the hook was bypassed it is not re-examined here. Narrowing that would need a
range, and a range needs a remote ref this check may not depend on (§4(3): deterministic,
network-free). On a merge commit `HEAD~1` is the first parent, so the basis widens to the
whole merged branch — wider than one commit, never narrower, so it cannot hide a growth.

A NEW part is EXEMPT and must be: it has no `before` blob, and a gate that failed there would
fail the commit that registers a tree. A part that exists in `before` and carries **no** field
is *not* exempt — that class is measured empty today (91 of 91 parts carry one), and reaching
it requires the retro-edit `0038` / `0031` already forbid, so exempting it would open a
two-commit laundering path — delete the field, then re-grow from zero — for no live benefit.

FLOORS, because a selector that matches nothing reads exactly like a clean repository
(`TOOLBOX.md` §7). An empty part universe, a universe in which no part carries the field at
all, and a basis whose own diff is empty each abort by name with **exit 2**, distinct from a
breach's **exit 1** (`TOOLBOX.md` §6: `1` fired · `0` silent · anything else the check is
broken).

REUSED BY `UNGATED-PRACTICE-AUDIT.10`, which is why the harness is separated from the
assertion (`0065` §(c)): `resolve_basis()` and `part_pairs()` answer *"what did this change do
to this part?"* for both checks. The capacity leg measures the update quantum at the before
revision and checks proposed growth. A reciprocal seal and successor in the same comparison
lets the rollover proceed through the other repository checks.

Deterministic: no clock, no randomness, no network. Reads the repository and git; mutates
nothing (`DOCTRINE_ENFORCEMENT.md` §4). Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass

from frontier_integrity import tree_status_text
from gen_task_index import continuation_fields
from live_doc_inventory import update_profile
from task_part_pressure_probe import REGISTRY, registry_record, rollover_policy, verdict

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The part universe. `docs/tasks/TEMPLATE.md` is the copy-source for a new tree, not a tree:
# `frontier_integrity.py` excludes it for the same reason.
PART_PATHSPEC = "docs/tasks"
TEMPLATE = "docs/tasks/TEMPLATE.md"

# The subject, as a line prefix. Matched at the start of a line so a `- Last updated:` quoted
# inside prose or a fenced block cannot be read as the field.
FIELD_PREFIX = b"- Last updated:"

BASIS_STAGED = "staged"
BASIS_TIP = "tip"
BASIS_NONE = "none"

TAG = "part-change"

EXIT_OK = 0
EXIT_BREACH = 1
EXIT_INSTRUMENT = 2


@dataclass(frozen=True)
class RolloverCapacity:
    ceiling: int
    policy: dict
    quanta: dict[str, int]


# --------------------------------------------------------------------------- git plumbing


def _run(args: list[str]) -> subprocess.CompletedProcess:
    return subprocess.run(args, cwd=ROOT, capture_output=True)


def _text(args: list[str]) -> str:
    proc = _run(args)
    if proc.returncode != 0:
        return ""
    return proc.stdout.decode("utf-8", "replace")


def blob(spec: str) -> bytes | None:
    """The bytes at a git spec, or None when the spec names nothing.

    `spec` is `HEAD:<path>`, `HEAD~1:<path>` or `:<path>` (the index). None is the answer for
    a path that does not exist on that side — a new part, or one staged for deletion.
    """
    proc = _run(["git", "cat-file", "blob", spec])
    return proc.stdout if proc.returncode == 0 else None


def _has_rev(rev: str) -> bool:
    return _run(["git", "rev-parse", "--verify", "--quiet", rev]).returncode == 0


def resolve_basis() -> str:
    """Which pair this invocation compares. See the module docstring for the ruling."""
    if _has_rev("HEAD"):
        # `--quiet` exits 1 when the index differs from HEAD, i.e. something is staged.
        if _run(["git", "diff", "--cached", "--quiet", "HEAD"]).returncode != 0:
            return BASIS_STAGED
        if _has_rev("HEAD~1"):
            return BASIS_TIP
        return BASIS_NONE
    # No commit at all: an index with content is still comparable against the empty tree.
    if _run(["git", "diff", "--cached", "--quiet"]).returncode != 0:
        return BASIS_STAGED
    return BASIS_NONE


def revs_for(basis: str) -> tuple[str, str] | None:
    """The (before, after) revs a basis names. `""` as `after` means the INDEX."""
    if basis == BASIS_STAGED:
        return ("HEAD" if _has_rev("HEAD") else "", "")
    if basis == BASIS_TIP:
        return ("HEAD~1", "HEAD")
    return None


def _diff_between(before_rev: str, after_rev: str, pathspec: str | None) -> list[str]:
    args = ["git", "diff", "--name-only", "--no-renames"]
    if after_rev == "":
        args.append("--cached")
        if before_rev:
            args.append(before_rev)
    else:
        args += [before_rev, after_rev]
    if pathspec:
        args += ["--", pathspec]
    return [p for p in _text(args).splitlines() if p]


def selector_is_live(basis: str) -> bool:
    """The basis's OWN diff, unrestricted by path, must be non-empty.

    A staged basis means the index differs from HEAD, and a tip basis names a commit that
    changed something, so an empty answer here is the diff plumbing failing rather than a
    quiet repository — and it is the one failure that would make every path below vacuous.
    """
    revs = revs_for(basis)
    return revs is None or bool(_diff_between(revs[0], revs[1], None))


def part_paths() -> list[str]:
    """The part universe, derived from the index and never from a list."""
    return sorted(p for p in _text(["git", "ls-files", PART_PATHSPEC]).splitlines()
                  if p.endswith(".md") and p != TEMPLATE)


def pairs_between(before_rev: str, after_rev: str) -> list[tuple[str, bytes | None,
                                                                bytes | None]]:
    """(path, before, after) for every part that differs between two revs — the harness.

    `UNGATED-PRACTICE-AUDIT.10` attaches to this. `before is None` is a new part; `after is
    None` is a removal, which no size assertion governs. `after_rev == ""` reads the index.
    """
    out = []
    for path in _diff_between(before_rev, after_rev, PART_PATHSPEC):
        if not path.endswith(".md") or path == TEMPLATE:
            continue
        out.append((path,
                    blob("%s:%s" % (before_rev, path)) if before_rev else None,
                    blob("%s:%s" % (after_rev, path))))
    return out


def part_pairs(basis: str) -> list[tuple[str, bytes | None, bytes | None]]:
    """The harness scoped to what THIS invocation is about (see the basis ruling above)."""
    revs = revs_for(basis)
    return [] if revs is None else pairs_between(*revs)


# ------------------------------------------------------------------- the field, as a region


def field_bytes(content: bytes) -> int:
    """Total bytes of the `- Last updated:` REGION — every such line, not the first.

    Premise correction 1: one tracked part carries two of these lines, so the singular is
    undefined there, and a per-line predicate is escapable by appending a new line.
    """
    return sum(len(line) for line in content.split(b"\n")
               if line.startswith(FIELD_PREFIX))


def field_lines(content: bytes) -> int:
    return sum(1 for line in content.split(b"\n") if line.startswith(FIELD_PREFIX))


def last_updated_growth(before: bytes | None,
                        after: bytes | None) -> tuple[int, int, int, int] | None:
    """The assertion, as a pure predicate over one part. None means no breach.

    Returns (before_bytes, after_bytes, before_lines, after_lines) on growth. One-sided by
    measurement (premise correction 2): a shrink is the contract's own overwrite in place.
    """
    if before is None or after is None:
        return None
    was, now = field_bytes(before), field_bytes(after)
    if now <= was:
        return None
    return (was, now, field_lines(before), field_lines(after))


# ------------------------------------------------------------------------------- the check


def capacity_for_basis(basis: str, pairs: list) -> RolloverCapacity | None:
    revisions = revs_for(basis)
    growing = [path for path, before, after in pairs
               if before is not None and after is not None and len(after) > len(before)]
    if not growing or not revisions or not revisions[0]:
        return None
    before_revision = revisions[0]
    raw_registry = blob(f"{before_revision}:{REGISTRY}")
    if raw_registry is None:
        raise ValueError(f"{REGISTRY} is unavailable at {before_revision}")
    per_part = registry_record(json.loads(raw_registry))["limits"]["per_part"]
    policy = rollover_policy(per_part)
    ceiling = per_part["ceiling"]["bytes"]
    quanta = {path: update_profile(path, revision=before_revision)["p90"] for path in growing}
    return RolloverCapacity(ceiling, policy, quanta)


def is_rollover(path: str, proposed: str, updated: dict[str, bytes]) -> bool:
    if tree_status_text(proposed) != "sealed":
        return False
    successor = continuation_fields(proposed).get("successor")
    if not successor:
        return False
    successor_path = f"{PART_PATHSPEC}/{successor}.md"
    if successor_path == path or successor_path not in updated:
        return False
    successor_text = updated[successor_path].decode("utf-8")
    predecessor = os.path.splitext(os.path.basename(path))[0]
    return (tree_status_text(successor_text) == "active"
            and continuation_fields(successor_text).get("continues") == predecessor)


def rollover_findings(pairs: list, capacity: RolloverCapacity) -> list[tuple[str, int, int]]:
    updated = {path: after for path, _, after in pairs if after is not None}
    findings = []
    for path, before, after in pairs:
        quantum = capacity.quanta.get(path)
        if not quantum or before is None or after is None or len(after) <= len(before):
            continue
        if tree_status_text(before.decode("utf-8")) == "sealed":
            continue
        headroom = capacity.ceiling - len(after)
        row = {"txns": headroom / quantum, "seal": {"sealed": False}}
        if verdict(row, capacity.policy) != "ROLLOVER":
            continue
        if not is_rollover(path, after.decode("utf-8"), updated):
            findings.append((path, headroom, quantum))
    return findings


def check(*, pairs: list | None = None, universe: list[tuple[str, int]] | None = None,
          basis: str | None = None, selector_live: bool | None = None,
          capacity: RolloverCapacity | None = None,
          verbose: bool = True) -> int:
    """Run every leg. Every input is injectable, which is what makes the control rung R1.

    Exit 0 silent · 1 breach · 2 the instrument or its universe is broken (`TOOLBOX.md` §6).
    """
    if basis is None:
        basis = resolve_basis()
    if selector_live is None:
        selector_live = selector_is_live(basis)
    if universe is None:
        universe = []
        for path in part_paths():
            try:
                with open(os.path.join(ROOT, path), "rb") as fh:
                    universe.append((path, field_bytes(fh.read())))
            except OSError:
                continue
    use_repository = pairs is None
    if use_repository:
        pairs = part_pairs(basis)

    def floor(msg: str) -> int:
        print("%s: FLOOR — %s" % (TAG, msg), file=sys.stderr)
        return EXIT_INSTRUMENT

    if not universe:
        return floor("0 parts in the universe; the selector is broken, not the repository")
    carrying = [p for p, n in universe if n > 0]
    if not carrying:
        return floor("no part of %d carries a `%s` field; the extractor is broken, not the "
                     "repository" % (len(universe), FIELD_PREFIX.decode()))
    if not selector_live:
        return floor("basis `%s` reports an empty diff of its own; the diff plumbing is "
                     "broken, not the repository" % basis)

    findings = []
    for path, before, after in pairs:
        grown = last_updated_growth(before, after)
        if grown is not None:
            findings.append((path, grown))

    try:
        if use_repository:
            capacity = capacity_for_basis(basis, pairs)
        rollover = rollover_findings(pairs, capacity) if capacity else []
    except (SystemExit, OSError, ValueError, TypeError, KeyError, subprocess.CalledProcessError) as exc:
        return floor(f"rollover capacity comparison unavailable: {exc}")

    failed = bool(findings or rollover)
    if verbose:
        for path, (was, now, was_n, now_n) in findings:
            print("%s: %s: the `- Last updated:` field grew %d -> %d B (+%d) over %d -> %d "
                  "line(s) — `docs/TASK_TREE.md` asks Metadata for a DATE, overwritten in "
                  "place and never grown (decision 0063)"
                  % (TAG, path, was, now, now - was, was_n, now_n), file=sys.stderr)
        if findings:
            print("%s:   The completion narrative belongs where COMMIT.md step 2 puts it: "
                  "the leaf's `Verification:`, the `## Verification Log`, the `## Commit "
                  "Log` and the commit message. 0063 §(c) measured 77.3 %% of this field's "
                  "content already there." % TAG, file=sys.stderr)
            print("%s:   Overwrite the date token in place. Do NOT shrink a landed field to "
                  "make room — that is the retro-edit 0038 and 0031 forbid." % TAG,
                  file=sys.stderr)
        for path, headroom, quantum in rollover:
            print(f"{TAG}: {path}: {headroom} B would remain with a {quantum} B update "
                  "quantum. Seal the part and establish its successor in this change.",
                  file=sys.stderr)
        line = ("%s: %s: basis `%s`, %d part(s) changed of %d in the universe, %d carrying "
                "the field, %d growth and %d rollover violation(s)"
                % (TAG, "FAIL" if failed else "ok", basis, len(pairs), len(universe),
                   len(carrying), len(findings), len(rollover)))
        print(line, file=sys.stderr if failed else sys.stdout)
    return EXIT_BREACH if failed else EXIT_OK


def field_lines_of(content: bytes) -> list[bytes]:
    return [line for line in content.split(b"\n") if line.startswith(FIELD_PREFIX)]


# An ISO date token. Normalising it is what separates *the edit the contract prescribes* from
# *an edit that merely happened to preserve the byte count* — two things a byte comparison
# alone reads as identical, and mislabelling them is the same imprecision `-2.24` is repairing.
DATE_TOKEN = re.compile(rb"\d{4}-\d{2}-\d{2}")


def edit_kind(before: bytes, after: bytes) -> str:
    """Classify one field edit: `none` · `date-only` · `neutral-rewrite` · `rewrite`."""
    fb, fa = field_lines_of(before), field_lines_of(after)
    if fb == fa:
        return "none"
    blank = b"<date>"
    if [DATE_TOKEN.sub(blank, x) for x in fb] == [DATE_TOKEN.sub(blank, x) for x in fa]:
        return "date-only"          # the one edit the contract prescribes; byte-neutral
    if field_bytes(before) == field_bytes(after):
        return "neutral-rewrite"    # different prose, same length — cannot fire either
    return "rewrite"                # the only population a growth predicate can fire on


def replay(since: str | None = None) -> int:
    """Replay commits that touched the part collection through THIS predicate.

    The class figure quoted in the docstring is re-derived here rather than recollected
    (`.28`'s lesson: a break-attempt in scratch is a recollection, not a control). It is also
    the strongest available evidence that the predicate is live: it fires on real history, not
    only on constructed pairs.

    IT REPORTS THE DENOMINATOR, AND THAT WAS ADDED AT `-2.24` BECAUSE ITS ABSENCE PRODUCED A
    FALSE CLAIM IN THIS INSTRUMENT'S OWN LANDING SLICE. `0067` published *"every commit since
    is clean — that is E1 working"* on a window in which **nothing had been exposed**: the
    only two field edits since the rule landed were bare `YYYY-MM-DD` token swaps, which are
    byte-neutral **by construction** and cannot violate a growth predicate at all. A clean
    window with zero exposure is `DOCTRINE_ENFORCEMENT.md` §9's vacuous pass, and a count
    printed without its population is exactly what makes such a claim unfalsifiable. So the
    walk now reports what it always visited:

        touches            part-touches with a blob on both sides
        field edits        touches whose `- Last updated:` TEXT changed at all  <- exposure
          . date-only      byte-neutral; the one edit the contract permits, and the only
                           kind that CANNOT fire the predicate however it is written
          . rewrites       a real narrative edit — the population growth is a rate over

    `--since <rev>` derives a window instead of counting one by hand: `0067` said *"the five
    commits since"* and the true number was **seven** by the time that slice ended, because
    writing the sentence added two — `0051`'s stale-on-arrival failure arriving in prose
    rather than in a field.

    Diagnostic, not a gate leg: it is O(commits) `git` calls and reports the past, which no
    commit can repair (`0038` / `0031` forbid retro-editing it).
    """
    rng = "%s..HEAD" % since if since else "HEAD"
    commits = _text(["git", "log", "--reverse", "--format=%H", rng,
                     "--", PART_PATHSPEC]).split()
    if not commits:
        print("%s: FLOOR — 0 commits touched %s in %s" % (TAG, PART_PATHSPEC, rng),
              file=sys.stderr)
        return EXIT_INSTRUMENT
    grew: list[tuple[str, str, int, int]] = []
    shrank: list[tuple[str, str, int, int]] = []
    kinds = {"date-only": 0, "neutral-rewrite": 0, "rewrite": 0}
    touches = new_parts = 0
    for sha in commits:
        if not _has_rev(sha + "^"):
            continue
        for path, before, after in pairs_between(sha + "^", sha):
            if before is None:
                new_parts += 1
                continue
            if after is None:
                continue
            touches += 1
            kind = edit_kind(before, after)
            if kind == "none":
                continue
            kinds[kind] += 1
            was, now = field_bytes(before), field_bytes(after)
            if now > was:
                grew.append((sha, path, was, now))
            elif now < was:
                shrank.append((sha, path, was, now))
    exposure = sum(kinds.values())
    # THE DENOMINATOR IS `rewrite`, NOT `exposure`: a date swap and an equal-length rewrite are
    # byte-neutral, so they CANNOT fire the predicate however they are written. Counting them
    # in would deflate the rate with edits that were never at risk.
    at_risk = kinds["rewrite"]
    g_files = len({p for _, p, _, _ in grew})
    s_files = len({p for _, p, _, _ in shrank})
    print("window: %s   commits touching %s: %d   new parts: %d"
          % (rng, PART_PATHSPEC, len(commits), new_parts))
    print("touches: %d   field edits (EXPOSURE): %d   date-only: %d, equal-length rewrites: "
          "%d, AT-RISK rewrites: %d"
          % (touches, exposure, kinds["date-only"], kinds["neutral-rewrite"], at_risk))
    if at_risk:
        print("GROWTH  events: %4d of %d at-risk (%.1f %%) over %d part(s), +%d B  <- the "
              "class this gate closes" % (len(grew), at_risk, 100.0 * len(grew) / at_risk,
                                          g_files, sum(n - w for _, _, w, n in grew)))
        print("SHRINK  events: %4d of %d at-risk (%.1f %%) over %d part(s), -%d B  <- the "
              "contract's own overwrite in place; NOT asserted"
              % (len(shrank), at_risk, 100.0 * len(shrank) / at_risk, s_files,
                 sum(w - n for _, _, w, n in shrank)))
    else:
        print("EXPOSURE TO THE PREDICATE IS ZERO in this window: %d field edit(s), all of "
              "them byte-neutral, so the predicate was never given a chance to fire. A clean "
              "result here is VACUOUS and must not be read as observance "
              "(DOCTRINE_ENFORCEMENT.md §9)." % exposure)
    if grew:
        sha, path, was, now = grew[-1]
        print("last GROWTH event: %s  %s  %d -> %d B" % (sha[:7], path, was, now))
        print("  (%s)" % _text(["git", "log", "-1", "--format=%s", sha]).strip())
    return EXIT_OK


def census() -> int:
    """The field census over the universe — the premise measurement, re-runnable."""
    rows = []
    for path in part_paths():
        with open(os.path.join(ROOT, path), "rb") as fh:
            content = fh.read()
        rows.append((field_bytes(content), field_lines(content), path))
    if not rows:
        print("%s: FLOOR — 0 parts" % TAG, file=sys.stderr)
        return EXIT_INSTRUMENT
    rows.sort(reverse=True)
    total = sum(r[0] for r in rows)
    lines = sum(r[1] for r in rows)
    ordered = sorted(r[0] for r in rows)
    mid = len(ordered) // 2
    median = ordered[mid] if len(ordered) % 2 else (ordered[mid - 1] + ordered[mid]) // 2
    print("basis: %s" % resolve_basis())
    print("parts: %d   field lines: %d   total: %d B   median: %d B"
          % (len(rows), lines, total, median))
    for size, n, path in rows[:5]:
        print("  %8d B  %d line(s)  %s" % (size, n, path))
    multi = [(p, n) for size, n, p in rows if n > 1]
    for path, n in multi:
        print("  MULTI-LINE FIELD: %s carries %d `- Last updated:` lines — the region, not "
              "the line, is the subject" % (path, n))
    absent = [p for size, n, p in rows if n == 0]
    for path in absent:
        print("  NO FIELD: %s — `docs/TASK_TREE.md` requires it" % path)
    return EXIT_OK


# -------------------------------------------------------------------------- the control


def self_test() -> int:
    """Rung R1 (`0047`) throughout: every carrier is a constructed pair or an injected
    parameter held in memory, so there is no substitution to mis-type and
    `negative_control.sh`'s `exit 9` — *the experiment did not run* — cannot occur.

    Each row declares an EXIT CODE and the observed code is discriminated against it:
    `0` silent · `1` fired · `2` instrument, and anything else is the check being broken
    (`TOOLBOX.md` §6, where conflating a crash with a verdict cost another control four
    unearned PASSes)."""
    from unittest.mock import patch

    rows: list[tuple[str, bool]] = []

    def case(rid: str, want: int, desc: str, **kw) -> None:
        kw.setdefault("universe", [("docs/tasks/T.md", 77)])
        kw.setdefault("basis", BASIS_STAGED)
        kw.setdefault("selector_live", True)
        try:
            got = check(verbose=False, **kw)
        except Exception as exc:                                  # noqa: BLE001
            got, desc = -1, "%s  [raised %s]" % (desc, type(exc).__name__)
        ok = got == want
        rows.append((rid, ok))
        print("  [%s] %-4s want exit %d, got %d  %s"
              % ("PASS" if ok else "FAIL", rid, want, got, desc))

    def part(field_lines_text: list[str], tail: str = "body\n") -> bytes:
        head = "# T\n\n## Metadata\n\n- Tree ID: `T`\n"
        return (head + "".join(l + "\n" for l in field_lines_text) + tail).encode()

    date = "- Last updated: `2026-08-14`"
    prev = date + " (`.1` done) Previously `2026-08-13` (`.0` done)"
    accreted = date + " (`.1` done; `.2` done; `.3` done + closes the container)"

    # THE UNMUTATED TREE FIRST, against §7's saturated-instrument trap: an instrument that
    # fires on everything proves nothing by firing on the mutation.
    real = check(verbose=False)
    rows.append(("S0", real == EXIT_OK))
    print("  [%s] S0   want exit %d, got %d  the REAL repository is silent before any row "
          "runs" % ("PASS" if real == EXIT_OK else "FAIL", EXIT_OK, real))

    one = part([date])
    case("S1", EXIT_OK, "an unchanged field is SILENT",
         pairs=[("docs/tasks/T.md", one, one)])
    case("S2", EXIT_OK, "the DATE TOKEN overwritten in place is SILENT — byte-neutral, and "
                        "the one edit the contract requires",
         pairs=[("docs/tasks/T.md", part(["- Last updated: `2026-08-13`"]), one)])
    case("S3", EXIT_BREACH, "an appended `Previously` link FIRES — 0063 §(f)'s named gap",
         pairs=[("docs/tasks/T.md", one, part([prev]))])
    case("S4", EXIT_BREACH, "`+`/`;` ACCRETION inside one parenthetical FIRES with no "
                            "`Previously` anywhere — the widest field in the collection uses "
                            "this syntax, and a rule aimed at the other one would miss it "
                            "(0063 §(a))",
         pairs=[("docs/tasks/T.md", one, part([accreted]))])
    case("S5", EXIT_BREACH, "a SECOND `- Last updated:` line FIRES — premise correction 1; a "
                            "per-line predicate would be silent here",
         pairs=[("docs/tasks/T.md", one, part([date, date]))])
    case("S6", EXIT_OK, "a SHRINK is SILENT — 66 live events, all the contract's own "
                        "overwrite in place (premise correction 2)",
         pairs=[("docs/tasks/T.md", part([prev]), one)])
    case("S7", EXIT_OK, "a NEW part (no `before` blob) is SILENT — registering a tree may not "
                        "fail the gate that registers it",
         pairs=[("docs/tasks/T.md", None, part([accreted]))])
    case("S8", EXIT_OK, "body growth with the date unchanged is silent in the date-field check",
         pairs=[("docs/tasks/T.md", one, part([date], tail="x" * 4096))])
    case("S9", EXIT_OK, "a removed part (no `after` blob) is SILENT — no size assertion "
                        "governs a removal",
         pairs=[("docs/tasks/T.md", one, None)])
    case("S10", EXIT_BREACH, "growth in the SECOND of two parts FIRES — the loop is not "
                             "short-circuited by a clean first part",
         pairs=[("docs/tasks/A.md", one, one), ("docs/tasks/B.md", one, part([prev]))])

    # FLOORS. Each is DOCTRINE_ENFORCEMENT.md §9's "delete the subject and re-run it" against
    # a different half of the instrument: with the subject gone the answer must be exit 2, not
    # the exit 0 that would read as a clean repository.
    case("F1", EXIT_INSTRUMENT, "an EMPTY UNIVERSE floors (exit 2, never 1) — a broken "
                                "selector must not read as a clean tree",
         universe=[], pairs=[("docs/tasks/T.md", one, part([prev]))])
    case("F2", EXIT_INSTRUMENT, "DELETE THE SUBJECT: a universe where no part carries the "
                                "field floors — the §9 probe, and the row that stops this "
                                "leg passing vacuously",
         universe=[("docs/tasks/T.md", 0), ("docs/tasks/U.md", 0)],
         pairs=[("docs/tasks/T.md", one, part([prev]))])
    case("F3", EXIT_INSTRUMENT, "a basis whose OWN diff is empty floors — the vacuity path a "
                                "worktree-vs-HEAD comparison would take at CI",
         selector_live=False, pairs=[("docs/tasks/T.md", one, part([prev]))])
    case("F4", EXIT_OK, "one part carrying the field is enough universe — the floor is "
                        "positive, not total, so it cannot cry wolf",
         universe=[("docs/tasks/T.md", 77), ("docs/tasks/U.md", 0)],
         pairs=[("docs/tasks/T.md", one, one)])
    case("F5", EXIT_OK, "basis `none` (no HEAD~1, clean index) examines nothing and is "
                        "SILENT rather than floored — a root commit is not a defect",
         basis=BASIS_NONE, pairs=[])

    # THE BASIS RESOLVER, swept as a parameter: the ruling is only real if each value reaches
    # a different pair, and F3 already proved the vacuous one is refused.
    case("B1", EXIT_BREACH, "basis `tip` reaches the same predicate — the leg that keeps E4 "
                            "from reading green forever",
         basis=BASIS_TIP, pairs=[("docs/tasks/T.md", one, part([prev]))])

    active = part([date, "- Status: `active`"])
    task_path = "docs/tasks/T.md"
    successor_path = "docs/tasks/T-2.md"
    policy = {"rollover": 1, "warning": 2}
    capacity = RolloverCapacity(len(active) + 32, policy, {task_path: 16})
    for label, growth, want in (("C1", 15, EXIT_OK), ("C2", 16, EXIT_OK), ("C3", 17, EXIT_BREACH)):
        case(label, want, f"ordinary growth leaves {32 - growth} B of headroom",
             pairs=[(task_path, active, active + b"x" * growth)], capacity=capacity)
    sealed = part([date, "- Status: `sealed`", "- Successor: `T-2`"])
    successor = part([date, "- Status: `active`", "- Continues: `T`"])
    successor = successor.replace(b"Tree ID: `T`", b"Tree ID: `T-2`", 1)
    capacity = RolloverCapacity(len(sealed) + 8, policy, {task_path: 16})
    case("C4", EXIT_BREACH, "a sealing declaration needs a changed reciprocal successor",
         pairs=[(task_path, active, sealed)], capacity=capacity)
    case("C5", EXIT_OK, "the reciprocal successor allows the seal to use its reserve",
         pairs=[(task_path, active, sealed), (successor_path, None, successor)], capacity=capacity)
    unrelated = successor.replace(b"Continues: `T`", b"Continues: `OTHER`", 1)
    case("C6", EXIT_BREACH, "a successor naming a different predecessor does not qualify",
         pairs=[(task_path, active, sealed), (successor_path, None, unrelated)], capacity=capacity)
    case("C7", EXIT_OK, "reducing the part can recover headroom",
         pairs=[(task_path, active + b"x" * 100, active)], capacity=capacity)

    # Exercise selection, blob pairing and policy loading through the normal entry point.
    # Only the Git responses and history measurement are supplied by the fixture.
    per_part = {
        "ceiling": {"bytes": capacity.ceiling},
        "rollover": {
            "axis": "transactions", "warning_transactions": 2,
            "rollover_required_transactions": 1,
        },
    }
    registry_bytes = json.dumps({"surfaces": [
        {"path": f"{PART_PATHSPEC}/", "limits": {"per_part": per_part}},
    ]}).encode()
    growth = active + b"x" * (len(sealed) - len(active))
    for label, staged, is_seal in (("R1", True, False), ("R2", True, True),
                                   ("R3", False, False), ("R4", False, True)):
        before_rev, after_rev = ("HEAD", "") if staged else ("HEAD~1", "HEAD")
        diff_args = ("--cached", "HEAD") if staged else ("HEAD~1", "HEAD")
        proposed = {task_path: sealed, successor_path: successor} if is_seal else {task_path: growth}
        changed = "\n".join(proposed).encode()
        diff = ("git", "diff", "--name-only", "--no-renames", *diff_args)
        results = {
            ("git", "rev-parse", "--verify", "--quiet", "HEAD"): b"parent" if staged else b"tip",
            ("git", "rev-parse", "--verify", "--quiet", "HEAD~1"): b"parent",
            ("git", "diff", "--cached", "--quiet", "HEAD"): None if staged else b"",
            diff: changed,
            (*diff, "--", PART_PATHSPEC): changed,
            ("git", "cat-file", "blob", f"{before_rev}:{REGISTRY}"): registry_bytes,
            ("git", "cat-file", "blob", f"{before_rev}:{task_path}"): active,
            ("git", "cat-file", "blob", f"{before_rev}:{successor_path}"): None,
            **{("git", "cat-file", "blob", f"{after_rev}:{path}"): body
               for path, body in proposed.items()},
        }

        def git_response(args: list[str]) -> subprocess.CompletedProcess:
            output = results[tuple(args)]
            return subprocess.CompletedProcess(args, int(output is None), stdout=output or b"")

        route = BASIS_STAGED if staged else BASIS_TIP
        outcome = "allows a reciprocal seal" if is_seal else "rejects low headroom"
        with (
            patch(f"{__name__}._run", side_effect=git_response),
            patch(f"{__name__}.update_profile", return_value={"p90": 16}) as profile,
        ):
            case(label, EXIT_OK if is_seal else EXIT_BREACH, f"{route} {outcome}",
                 basis=None, selector_live=None)
            profile.assert_called_once_with(task_path, revision=before_rev)

    live_basis = resolve_basis()
    ok = live_basis in (BASIS_STAGED, BASIS_TIP, BASIS_NONE)
    rows.append(("B2", ok))
    print("  [%s] B2   want a declared basis, got `%s`  the resolver returns one of the "
          "three named values on the real repository"
          % ("PASS" if ok else "FAIL", live_basis))

    failed = [rid for rid, good in rows if not good]
    print()
    print("%d row(s); %d failed%s" % (len(rows), len(failed),
                                      (": " + ", ".join(failed)) if failed else ""))
    return EXIT_BREACH if failed else EXIT_OK


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--self-test", action="store_true",
                    help="negative control: prove each leg fires and stays silent (rung R1)")
    ap.add_argument("--census", action="store_true",
                    help="the field census over the part universe (the premise measurement)")
    ap.add_argument("--replay", action="store_true",
                    help="replay the date-field predicate with its history denominator")
    ap.add_argument("--since", metavar="REV",
                    help="scope --replay to REV..HEAD, so a window is derived and not "
                         "hand-counted")
    ap.add_argument("--basis", choices=(BASIS_STAGED, BASIS_TIP, BASIS_NONE),
                    help="force the comparison basis instead of resolving it")
    args = ap.parse_args()
    if sum((args.self_test, args.census, args.replay)) > 1:
        print("%s: --self-test, --census and --replay are exclusive" % TAG, file=sys.stderr)
        return EXIT_INSTRUMENT
    if args.self_test:
        print(__doc__.split("\n")[0])
        print()
        return self_test()
    if args.census:
        return census()
    if args.replay:
        return replay(args.since)
    if args.since:
        print("%s: --since scopes --replay; pass both" % TAG, file=sys.stderr)
        return EXIT_INSTRUMENT
    return check(basis=args.basis)


if __name__ == "__main__":
    raise SystemExit(main())
