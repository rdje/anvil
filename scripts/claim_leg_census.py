#!/usr/bin/env python3
"""What this repository's PUBLISHED claims already say about the three claim-verification legs.

`CLAIM-VERIFICATION-ADOPTION.1a`. The standard (`CLAIM_VERIFICATION.md`) §5A proposes an
inline provenance tag on every published number — *"[rederive: … | falsify: … | durable:
NO — see #412]"* — and this repository has to decide whether that is a genuine addition or
a second mechanism for what its own task-leaf `Verification:` field already does
(`feedback_full_factorization`). **That decision is a measurement, not a preference**, and
this is its instrument: it reads the dominant publishing surface — the `Verification:`
field of every node in `docs/tasks/` — and reports, per leg, how many published fields
already name it.

THE THREE LEGS ARE MEASURED AT DIFFERENT STRENGTHS, AND SAYING SO IS THE POINT.

  leg 1  RE-DERIVE   LEXICAL, and an UPPER BOUND. The predicate is *"the field names a
                     runnable producer or a canonical toolchain command"*. A field that
                     merely MENTIONS `scripts/foo.py` in prose matches identically to one
                     that ran it, and no lexical rule separates them. The bias therefore
                     argues FOR the "already practised" reading, which is the direction
                     that flatters the conclusion this census is consulted for — so the
                     number is published as a ceiling and never as a count.

  leg 2  FALSIFY     LEXICAL, same caveat. The predicate is *"the field names a control"* —
                     `--self-test`, `negative_control.sh`, or any tracked `control_*`
                     script, the last DERIVED from `git ls-files` rather than typed, so a
                     control added tomorrow is in the vocabulary without an edit here.

  leg 3  DURABILITY  STRUCTURAL, and the only leg here that cannot be talked into passing.
                     Leg 3's own first question is *"is the producer tracked?"*, which is a
                     fact about the tree: every producer-shaped path a field names is
                     resolved against `git ls-files`. FOUR buckets —

                       tracked    every producer it names resolves at HEAD
                       retired    one does not resolve at HEAD but WAS tracked once, so
                                  `git show <rev>:<path>` still recovers it
                       untracked  one has never existed anywhere in history — the breach
                       none       it names NO producer at all, so no reader can re-run it

                     THE `retired` BUCKET IS NOT A SOFTENING, IT IS A CORRECTION, and it
                     was added because the first cut got this wrong: a three-bucket version
                     reported **9** breaches, of which **3 basenames** are checks this
                     repository deliberately retired — `check_diagnosis_evidence.sh` with
                     `CODE-CHANGE-EVIDENCE` at `0053`, `markdown_table_continuity_census.py`
                     into `check_markdown_tables.sh` at `MARKDOWN-TABLE-CONTINUITY.4`. Those
                     citations are re-runnable and `0056` already rules them legitimate, so
                     calling them breaches would have cried wolf on compliance. The
                     discriminator is git's own history — an oracle this census did not
                     build (`CLAIM_VERIFICATION.md` §3, leg 2).

                     The two breaches `CLAIM-VERIFICATION-ADOPTION.1` seeded (the mktemp
                     census, the metadata-corruption archaeology) are `none`-bucket claims:
                     ad-hoc shell leaves no path to cite. That bucket is therefore the
                     measurement the adoption actually needed, and it is structural.

WHY LEG 3 IS NOT MEASURED LEXICALLY, stated in advance rather than discovered. The obvious
predicate — *"does the field say whether the claim is watched?"* — is prose over prose, and
`0055` §(c) already measured what that is worth here: `measure_km_evidence.py`'s cheap
mention-predicate flags **0 of 128** and PASSES the one card known to have been wrong,
because two ordinary words happened to appear. A predicate that passes the case it was
built for is measuring nothing. So this census refuses the lexical form of leg 3 and takes
the structural one, which has an oracle (`git ls-files`) it did not build.

FLOORS, because an extractor that matches nothing reads exactly like a clean repository
(`TOOLBOX.md` §7): zero tree files, zero `Verification:` fields, zero PUBLISHED fields, or
an empty tracked-file universe each abort by name at **exit 2**, distinct from any verdict.

NOT A GATE. The exit code is instrument health. A repository where every published claim
names no producer prints at exit 0 — that is a finding for the owning leaf to rule on, not
a commit to block (`TOOLBOX.md` §10 draws this line for `--census` and `--debt`).

Deterministic: no clock, no randomness, no network. Reads the repository and git; mutates
nothing (`DOCTRINE_ENFORCEMENT.md` §4). Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts"))

import frontier_integrity as fi              # noqa: E402  tree_files() + NODE_ID, reused
import task_part_pressure_probe as tppp      # noqa: E402  node_fields(), the workflow contract

# The node field this census reads. NOT a literal choice: `node_fields()` derives the leaf
# record's field names from `docs/TASK_TREE.md`'s own `Node Rules` block, and the floor
# below fails if this name is not among them — so a workflow that renames the field breaks
# the census loudly instead of letting it measure an empty set.
EVIDENCE_FIELD = "Verification"

# `  Verification: `…`` — the one-line node field shape the workflow's Node Rules fence
# declares. Non-greedy on the id line is unnecessary; the value runs to the final backtick.
FIELD_RE = re.compile(r"^ {2}([A-Z][A-Za-z]*): `(.*)`\s*$")

# A value that has not been written yet. The workflow seeds both evidence fields with this.
UNPUBLISHED = "pending"

# A producer-shaped token: a path or bare basename ending in the two script kinds this
# repository actually runs. `.rs` is deliberately absent — a source file is not something a
# reader re-runs; `cargo test` is, and it is covered by the toolchain vocabulary below.
PRODUCER_RE = re.compile(r"(?:[A-Za-z0-9_./-]*/)?([A-Za-z0-9_-]+\.(?:py|sh))")

# THE TOOLCHAIN VOCABULARY IS AUTHORITATIVE, NOT A SHADOW (`0033` test 1): no set in this
# repository enumerates "what counts as a re-runnable command here", so there is nothing
# this list can silently fall out of date against. It is deliberately SHORT — every entry
# is a command a reader can run with no argument reconstruction.
TOOLCHAIN = (
    "cargo test", "cargo check", "cargo clippy", "cargo fmt", "cargo run", "cargo insta",
    "mdbook build", "git log", "git show", "git grep", "git ls-files", "git cat-file",
    "git merge-base", "git rev-list", "git diff",
)

# Leg 2's fixed half. Its DERIVED half — every tracked `control_*` basename — is added at
# run time, so a control added tomorrow enters the vocabulary without an edit here.
CONTROL_TOKENS = ("--self-test", "negative_control.sh")


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout


def tracked_files() -> set[str]:
    """Every tracked path. The oracle this census did not build (`CLAIM_VERIFICATION.md` §3)."""
    return {p for p in sh("git", "ls-files").splitlines() if p}


def historical_files() -> set[str]:
    """Every path ever ADDED, over all refs — one `git log` pass, ~0.3 s.

    This is what separates a RETIRED producer (recoverable with `git show`) from one that
    has never existed at all. Both are absent from `git ls-files`; only the second is a
    leg-3 breach, and `0056` already rules the first legitimate when its locator resolves.
    """
    return {p for p in sh("git", "log", "--all", "--pretty=format:", "--name-only",
                          "--diff-filter=A").splitlines() if p}


def control_vocabulary(tracked: set[str]) -> tuple[str, ...]:
    """Leg 2's vocabulary: the fixed tokens plus every tracked `control_*` basename."""
    derived = sorted({os.path.basename(p) for p in tracked
                      if os.path.basename(p).startswith("control_")})
    return CONTROL_TOKENS + tuple(derived)


def fields(paths: list[str]) -> list[dict]:
    """Every `Verification:` node field in the collection, with its node and file."""
    out: list[dict] = []
    for path in paths:
        node = None
        with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
            for line in fh:
                m = fi.NODE_ID.match(line.rstrip("\n"))
                if m:
                    node = m.group(1)
                    continue
                f = FIELD_RE.match(line.rstrip("\n"))
                if f and f.group(1) == EVIDENCE_FIELD and node:
                    out.append({"path": path, "node": node, "value": f.group(2)})
    return out


def score(value: str, tracked: set[str], controls: tuple[str, ...],
          historical: set[str]) -> dict:
    """One field against the three legs, leg 3 in four buckets.

    Worst-case wins: a field citing one live and one never-existing producer is a breach,
    because the reader still cannot re-run everything the claim rests on.
    """
    named = PRODUCER_RE.findall(value)
    live = {os.path.basename(p) for p in tracked}
    ever = {os.path.basename(p) for p in historical} | live

    resolved = [n for n in named if n in live]
    retired = [n for n in named if n not in live and n in ever]
    missing = [n for n in named if n not in ever]

    leg1 = bool(resolved) or bool(retired) or any(t in value for t in TOOLCHAIN)
    leg2 = any(t in value for t in controls)
    if not named:
        leg3 = "none"
    elif missing:
        leg3 = "untracked"
    elif retired:
        leg3 = "retired"
    else:
        leg3 = "tracked"
    return {"leg1": leg1, "leg2": leg2, "leg3": leg3,
            "named": named, "retired": retired, "unresolved": missing}


def census(tree_files: list[str], tracked: set[str],
           historical: set[str] | None = None) -> dict:
    """The three legs over the published population, with every floor named."""
    if historical is None:
        historical = historical_files()
    if not tree_files:
        raise Floor("no task tree files — the member derivation is broken, not the tree")
    if not tracked:
        raise Floor("the tracked-file universe is empty — `git ls-files` returned nothing")
    if not historical:
        raise Floor("no path was ever added in history — the `git log` reader is broken, "
                    "and without it every retired producer reads as a breach")
    if EVIDENCE_FIELD not in tppp.node_fields():
        raise Floor(f"`{EVIDENCE_FIELD}` is not a node field in docs/TASK_TREE.md's Node "
                    "Rules — the workflow renamed it and this census reads a ghost")

    all_fields = fields(tree_files)
    if not all_fields:
        raise Floor(f"no `{EVIDENCE_FIELD}:` field found in {len(tree_files)} tree file(s)"
                    " — the field extractor is broken")

    published = [f for f in all_fields if f["value"].strip().lower() != UNPUBLISHED]
    if not published:
        raise Floor(f"{len(all_fields)} field(s) found and NONE is published — either the "
                    "collection is empty of results or the published test is broken")

    controls = control_vocabulary(tracked)
    for f in published:
        f.update(score(f["value"], tracked, controls, historical))

    buckets = {"tracked": 0, "retired": 0, "untracked": 0, "none": 0}
    for f in published:
        buckets[f["leg3"]] += 1
    return {
        "trees": len(tree_files),
        "fields": len(all_fields),
        "published": len(published),
        "unpublished": len(all_fields) - len(published),
        "leg1": sum(1 for f in published if f["leg1"]),
        "leg2": sum(1 for f in published if f["leg2"]),
        "leg3": buckets,
        "controls_in_vocabulary": len(controls),
        "rows": published,
    }


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def report(res: dict, worst: int) -> None:
    n = res["published"]
    print(f"claim-legs: {res['trees']} tree(s), {res['fields']} `{EVIDENCE_FIELD}:` "
          f"field(s), {n} published ({res['unpublished']} still `{UNPUBLISHED}`); "
          f"leg-2 vocabulary {res['controls_in_vocabulary']} token(s)")
    print()
    print("== THE THREE LEGS == (denominator: the published fields, never the node count)")
    print(f"  leg 1  RE-DERIVE   {res['leg1']:>4} / {n}  "
          f"({100.0 * res['leg1'] / n:5.1f} %)   UPPER BOUND — a mention matches like a run")
    print(f"  leg 2  FALSIFY     {res['leg2']:>4} / {n}  "
          f"({100.0 * res['leg2'] / n:5.1f} %)   UPPER BOUND — same predicate class")
    b = res["leg3"]
    print(f"  leg 3  DURABILITY  structural, four buckets over the same {n}:")
    for name, note in (("tracked", "every producer it names resolves at HEAD"),
                       ("retired", "one was tracked once — `git show` recovers it (`0056`)"),
                       ("untracked", "one NEVER existed anywhere — the leg-3 breach"),
                       ("none", "names no producer — no reader can re-run it")):
        print(f"           {name:<10} {b[name]:>4} / {n}  "
              f"({100.0 * b[name] / n:5.1f} %)   {note}")
    print()

    breaches = [f for f in res["rows"] if f["leg3"] == "untracked"]
    if breaches:
        print(f"== NEVER-EXISTING PRODUCERS CITED == ({len(breaches)} field(s) — "
              "the leg-3 breach proper)")
        for f in breaches:
            print(f"  {f['node']:<52} {', '.join(sorted(set(f['unresolved'])))}")
        print()

    gone = [f for f in res["rows"] if f["leg3"] == "retired"]
    if gone:
        print(f"== RETIRED BUT RECOVERABLE == ({len(gone)} field(s) — NOT breaches)")
        for f in gone:
            print(f"  {f['node']:<52} {', '.join(sorted(set(f['retired'])))}")
        print()

    nones = [f for f in res["rows"] if f["leg3"] == "none"]
    if nones:
        print(f"== NO PRODUCER NAMED == ({len(nones)} field(s), worst {min(worst, len(nones))} "
              "by field length — the longest claims with nothing to re-run)")
        for f in sorted(nones, key=lambda r: -len(r["value"]))[:worst]:
            print(f"  {f['node']:<52} {len(f['value']):>7} B")
        print()

    print("NOT A GATE: the exit code is instrument health. Legs 1 and 2 are ceilings; only "
          "leg 3 is structural.")


# --------------------------------------------------------------------------- the control


def self_test() -> int:
    """Rung-R1 rows: constructed text and in-process rebinding, so no file is mutated and
    `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur (`0047`)."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    # S0 — THE REAL REPOSITORY FIRST (§7's saturated-instrument trap): if the live run is
    # already tripping a floor, no row below discriminates anything.
    try:
        live = census(fi.tree_files(), tracked_files())
        row("S0", live["published"] > 0, "the live repository clears every floor")
    except Floor as exc:
        row("S0", False, f"the live repository trips a floor: {exc}")

    TRACKED = {"scripts/frontier_integrity.py", "scripts/control_markdown_tables.sh",
               "docs/tasks/T.md"}
    # Ever-added but no longer at HEAD: the RETIRED class, in one name.
    HIST = TRACKED | {"scripts/was_retired.sh"}
    CTRL = control_vocabulary(TRACKED)

    # S1 — a field naming a TRACKED producer: leg 1 yes, leg 3 `tracked`.
    s1 = score("CHECKS: python3 scripts/frontier_integrity.py exit 0.", TRACKED, CTRL, HIST)
    row("S1", s1["leg1"] and s1["leg3"] == "tracked", "tracked producer ⇒ leg1 + `tracked`")

    # S2 — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): the same sentence with the
    # producer token removed must stop counting. A predicate that still passes here is
    # matching prose, not producers.
    s2 = score("CHECKS: the frontier check ran and exited 0.", TRACKED, CTRL, HIST)
    row("S2", (not s2["leg1"]) and s2["leg3"] == "none",
        "subject deleted ⇒ leg1 off and `none`")

    # S3 — a NEVER-EXISTING producer is the breach bucket.
    s3 = score("Measured with python3 scripts/does_not_exist.py.", TRACKED, CTRL, HIST)
    row("S3", s3["leg3"] == "untracked" and s3["unresolved"] == ["does_not_exist.py"],
        "never-existing producer ⇒ `untracked`, and it is NAMED")

    # S3b — THE CORRECTION THIS CENSUS SHIPPED WITH, held in both directions. A producer
    # absent from HEAD but present in history is `retired`, NOT a breach — and it still
    # earns leg 1, because `git show` re-runs it (`0056`).
    s3b = score("Measured with bash scripts/was_retired.sh.", TRACKED, CTRL, HIST)
    row("S3b", s3b["leg3"] == "retired" and s3b["leg1"],
        "retired-but-recoverable ⇒ `retired` + leg1, never a breach")

    # S3c — and the discriminator must be the HISTORY, not a spelling. The same field
    # against a history that never held it must flip to the breach bucket.
    s3c = score("Measured with bash scripts/was_retired.sh.", TRACKED, CTRL, TRACKED)
    row("S3c", s3c["leg3"] == "untracked",
        "same field, history swept away ⇒ `retired` becomes `untracked`")

    # S4 — pure prose reaches no leg at all. The two seeded breaches are this shape.
    s4 = score("It was carefully checked and the number is right.", TRACKED, CTRL, HIST)
    row("S4", not s4["leg1"] and not s4["leg2"] and s4["leg3"] == "none",
        "prose-only ⇒ no leg, `none` bucket")

    # S5 — leg 2 via the fixed vocabulary.
    s5 = score("--self-test 18 rows / 0 failed.", TRACKED, CTRL, HIST)
    row("S5", s5["leg2"], "`--self-test` ⇒ leg2")

    # S6 — leg 2 via the DERIVED half. `control_markdown_tables.sh` is in the vocabulary
    # only because it is in TRACKED, which is what makes the vocabulary live.
    s6 = score("bash scripts/control_markdown_tables.sh 15 rows.", TRACKED, CTRL, HIST)
    row("S6", s6["leg2"], "a tracked `control_*` basename ⇒ leg2 (derived half)")

    # S7 — THE SWEEP, and the row a leg returning a constant cannot pass. The SAME field is
    # scored against two universes and must land in two different buckets.
    empty_ctrl = control_vocabulary({"docs/tasks/T.md"})
    bare = {"docs/tasks/T.md"}
    s7a = score("python3 scripts/frontier_integrity.py", TRACKED, CTRL, HIST)
    s7b = score("python3 scripts/frontier_integrity.py", bare, empty_ctrl, bare)
    row("S7", s7a["leg3"] == "tracked" and s7b["leg3"] == "untracked",
        "one field, two universes ⇒ `tracked` then `untracked`")

    # S8 — leg 2's derived half must go with it. Sweeping the control out of the tracked
    # set must switch S6's verdict off; otherwise the vocabulary is hardcoded.
    s8 = score("bash scripts/control_markdown_tables.sh 15 rows.", bare, empty_ctrl, bare)
    row("S8", not s8["leg2"], "control swept out of the tree ⇒ leg2 off")

    # S9 — the toolchain vocabulary is a real second path to leg 1, and it does not leak
    # into leg 3: `cargo test` names no producer file, so the field stays `none`.
    s9 = score("cargo test green across the canonical seeds.", TRACKED, CTRL, HIST)
    row("S9", s9["leg1"] and s9["leg3"] == "none",
        "toolchain command ⇒ leg1 without a producer path")

    # S10 — WORST CASE WINS. A field citing one live and one never-existing producer is a
    # breach: the reader still cannot re-run everything the claim rests on.
    s10 = score("scripts/frontier_integrity.py and scripts/ghost.sh", TRACKED, CTRL, HIST)
    row("S10", s10["leg3"] == "untracked", "one live + one ghost ⇒ breach, not `tracked`")

    # F1..F5 — every floor, each by name, at exit 2 rather than a verdict.
    for rid, args, why in (
        ("F1", ([], TRACKED, HIST), "zero tree files"),
        ("F2", (["docs/tasks/TEMPLATE.md"], set(), HIST), "empty tracked universe"),
        ("F5", (["docs/tasks/TEMPLATE.md"], TRACKED, set()), "empty history"),
    ):
        try:
            census(*args)
            row(rid, False, f"{why} ⇒ floor did NOT fire")
        except Floor:
            row(rid, True, f"{why} ⇒ floor fires")

    # F3 — a tree file carrying no `Verification:` field at all.
    real_fields = fields
    try:
        globals()["fields"] = lambda paths: []
        try:
            census(["docs/tasks/T.md"], TRACKED, HIST)
            row("F3", False, "zero fields ⇒ floor did NOT fire")
        except Floor:
            row("F3", True, "zero fields ⇒ floor fires")

        # F4 — fields exist but every one is still `pending`: a population of zero results
        # must be refused, not reported as a clean 0/0.
        globals()["fields"] = lambda paths: [
            {"path": "docs/tasks/T.md", "node": "T.1", "value": UNPUBLISHED}]
        try:
            census(["docs/tasks/T.md"], TRACKED, HIST)
            row("F4", False, "all-`pending` ⇒ floor did NOT fire")
        except Floor:
            row("F4", True, "all-`pending` ⇒ floor fires (an empty population is vacuous)")
    finally:
        globals()["fields"] = real_fields

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<4} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"claim-legs --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--worst", type=int, default=10,
                    help="how many `none`-bucket fields to list (default 10)")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        res = census(fi.tree_files(), tracked_files())
    except Floor as exc:
        print(f"claim-legs: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.json:
        import json
        slim = {k: v for k, v in res.items() if k != "rows"}
        slim["untracked_citations"] = sorted(
            {n for f in res["rows"] for n in f["unresolved"]})
        print(json.dumps(slim, indent=2, sort_keys=True))
    else:
        report(res, args.worst)
    return 0


if __name__ == "__main__":
    sys.exit(main())
