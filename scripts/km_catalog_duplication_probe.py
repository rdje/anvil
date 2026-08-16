#!/usr/bin/env python3
"""WHAT AN **id-KEYED** LOOKUP COSTS NOW THAT THE ONLY id-KEYED SURFACE IS GONE.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5c` / `-2.5c1` / `-2.5c2`, and the containment
doctrine's rule 5: *"content already present in a richer canonical source is proved
duplicate, then removed **with a link** rather than copied into another store"*.

**TWO OF THIS PROBE'S THREE LEGS RETIRED WITH THE SECTION THEY LICENSED THE REMOVAL OF, and
that is recorded here rather than left for a reader to infer from a shorter report.** It was
written to prove the map's `Facts (by id)` catalog a duplicate of the fact cards, and it did:

  REPRODUCTION  structural, an INDEPENDENT second parse — **169 of 169** entries reproduced
                byte for byte from their own card's front matter, 0 differing, 0 orphans.
  RESIDUE       lexical, an upper bound — **0 of 4,184** catalog words survived against the
                cards; the **7** surviving against a card's own file were the `source:`
                pointer and nothing else.

`-2.5c1` ruled on that proof ([`0078`](../docs/decisions/0078-a-proved-duplicate-is-removed-with-a-rule-not-a-smaller-table.md))
and `-2.5c2` executed it, so both legs now have **no subject**. Their last live readings are
the two paragraphs above and that record; the code is retrievable from git history at the
commit before the removal. **Keeping them as a `0` would be the worse outcome**: an
extractor with nothing to extract reports exactly what a clean surface reports, which is the
vacuity `TOOLBOX.md` §7 refuses.

  ROUTE         — THE LEG RULE 5 ACTUALLY TURNS ON, and the only one whose subject outlived
                  the removal. A proved duplicate is removed *with a link*, so the question
                  is what an **id-keyed** lookup costs once the id-keyed surface is gone. The
                  question shards are keyed by QUESTION. This leg measures whether the
                  filename convention is total, whether the RULE that replaced the table is
                  **injective**, and how many `[[id]]` cross-links depend on it.

                  TOTALITY IS NOT SUFFICIENCY, and reporting only the first cost this leg
                  its own finding (`-2.5c1`). *"Every id matches some filename"* is what
                  `id_is_basename` + `id_is_basename_suffix` answer, and a lookup that
                  returns THREE files satisfies it while resolving nothing: `mux-if-emit`
                  is a hyphen-suffix of `case-mux-if-emit` and of `casez-mux-if-emit`, all
                  three live cards. So the rule is **exact-match-first**, and the leg
                  asserts what a table gives for free — that each id resolves to EXACTLY ONE
                  file and that file is the fact's own. The naive, precedence-free glob is
                  measured beside it, because the gap between the two IS the reason
                  precedence is part of the rule.

**THE RULE IS ALSO GATED, and this probe is not that gate.** `check_knowledge_map.sh` check
5 asserts total + injective + own-file on every commit and in CI. What lives here is the
part a pass/fail cannot carry: the precedence contrast, the structural cause, and the
`[[id]]` cross-link population `-2.36` owns.

FLOORS, because an extractor that matches nothing reads exactly like a clean repository
(`TOOLBOX.md` §7). Two are ORACLES THIS PROBE DID NOT BUILD, both written by the generator
into the map's own header: the declared fact count and the declared scan directories. A
probe that parsed a different set from the one the map was generated over would otherwise
report a comfortable zero. Every floor aborts at **exit 2**, distinct from any verdict.

NOT A GATE. The exit code is instrument health.

Deterministic: no clock, no randomness, no network; every grouping is sorted before it is
printed. Paths are repository-root-relative.
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The generator writes both of these into the map header. They are the two oracles below.
HEADER_FACTS_RE = re.compile(r"\*\*(\d+)\*\* facts")
HEADER_DIRS_RE = re.compile(r"front-matter in: `([^`]+)`")



class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def read(path: str) -> str:
    with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as fh:
        return fh.read()


# --------------------------------------------------------------------------- the parse
def _strip(s: str) -> str:
    s = s.strip()
    if s.startswith('"'):
        s = s[1:]
    if s.endswith('"'):
        s = s[:-1]
    return s


def parse_front_matter(text: str) -> tuple[dict[str, str], list[str]]:
    """`(scalars, answers)` from the constrained YAML subset the bundle declares.

    AN INDEPENDENT RE-IMPLEMENTATION, ON PURPOSE — it is how the retired REPRODUCTION leg
    avoided comparing the generator with itself, and it survives because the ROUTE leg still
    needs to know which files are facts and what their ids are.
    """
    lines = text.split("\n")
    if not lines or not re.match(r"^---[ \t]*$", lines[0]):
        return {}, []
    vals: dict[str, str] = {}
    answers: list[str] = []
    curkey = ""
    for ln in lines[1:]:
        if re.match(r"^---[ \t]*$", ln):
            break
        block = re.match(r"^[ \t]+-[ \t]+(.*)$", ln)
        if block:
            v = _strip(block.group(1))
            if curkey == "answers" and v:
                answers.append(v)
            continue
        kv = re.match(r"^([A-Za-z_][A-Za-z0-9_]*):(.*)$", ln)
        if kv:
            key, rest = kv.group(1), _strip(kv.group(2))
            curkey = key
            if re.match(r"^\[.*\]$", rest):
                for item in rest[1:-1].split(","):
                    item = _strip(item)
                    if item and key == "answers":
                        answers.append(item)
                curkey = ""
            elif rest:
                vals[key] = rest
                curkey = ""
    return vals, answers


def map_header(text: str) -> tuple[int, list[str]]:
    """The two oracles the GENERATOR wrote into the map — never re-typed here."""
    # The oracles live in the generated header block, above the first `## ` section. Bounded
    # deliberately: reading the whole file would let a chance match anywhere in the root view
    # stand in for a declaration the generator did not make.
    head = text.split("\n## ", 1)[0]
    mf = HEADER_FACTS_RE.search(head)
    md = HEADER_DIRS_RE.search(head)
    if not mf:
        raise Floor("the map header declares no fact count — the oracle this probe floors "
                    "on is gone, or the extractor is broken")
    if not md:
        raise Floor("the map header names no scan directories — this probe would then be "
                    "scanning a set of its own choosing and calling the agreement a result")
    return int(mf.group(1)), md.group(1).split()


def collect(map_path: str = "KNOWLEDGE_MAP.md") -> dict:
    text = read(map_path)
    declared_facts, scan_dirs = map_header(text)

    facts: dict[str, tuple[dict[str, str], list[str], str]] = {}
    for d in scan_dirs:
        for f in sorted(glob.glob(os.path.join(ROOT, d, "*.md"))):
            rel = os.path.relpath(f, ROOT)
            vals, answers = parse_front_matter(read(rel))
            if not answers:
                continue
            facts[vals.get("id") or rel] = (vals, answers, rel)

    if not facts:
        raise Floor(f"no facts parsed under {' '.join(scan_dirs)} — the front-matter "
                    "extractor matched nothing, which is not the same as a clean catalog")
    if len(facts) != declared_facts:
        raise Floor(f"parsed {len(facts)} facts where the map header declares "
                    f"{declared_facts} — this probe is reading a different set from the one "
                    "the map was generated over, so no comparison below is meaningful")
    return {"map": map_path, "text": text, "facts": facts, "scan_dirs": scan_dirs}


# --------------------------------------------------------------------------- the legs
def resolve(fid: str, candidates: list[str]) -> tuple[str, list[str]]:
    """The RULE that replaces a stored id→path table: EXACT basename first, then a
    hyphen-separated suffix. Returns the branch taken and every file it matched — the
    caller decides, because *how many* it matched is the whole question (`-2.5c1`)."""
    exact = [p for p in candidates if os.path.basename(p) == f"{fid}.md"]
    if exact:
        return "exact", exact
    return "suffix", [p for p in candidates if os.path.basename(p).endswith(f"-{fid}.md")]


def route(bundle: dict) -> dict:
    """What an ID-KEYED lookup costs once the only id-keyed surface is gone."""
    facts = bundle["facts"]

    # The candidate universe is every `.md` the GENERATOR scans — not the fact set, because
    # the rule resolves INTO a directory that also holds non-facts (an index, a README, a
    # record carrying no `answers:`), and a rule that can land on one of those is not a
    # replacement for a table that could not.
    candidates: list[str] = []
    for d in bundle["scan_dirs"]:
        candidates += [os.path.relpath(p, ROOT)
                       for p in sorted(glob.glob(os.path.join(ROOT, d, "*.md")))]
    if not candidates:
        raise Floor("no `.md` candidates under the scan dirs — the resolution rule below "
                    "would report a comfortable zero over an empty universe")

    rule_exact = rule_suffix = 0
    rule_none: list[str] = []
    rule_ambiguous: list[str] = []
    rule_wrong: list[str] = []
    naive_ambiguous: list[str] = []
    for fid, (_v, _a, rel) in sorted(facts.items()):
        branch, hits = resolve(fid, candidates)
        if not hits:
            rule_none.append(fid)
        elif len(hits) > 1:
            rule_ambiguous.append(f"{fid} -> {', '.join(hits)}")
        elif hits[0] != rel:
            rule_wrong.append(f"{fid} -> {hits[0]} (own file is {rel})")
        elif branch == "exact":
            rule_exact += 1
        else:
            rule_suffix += 1
        # The same rule WITHOUT precedence — one glob, both branches consulted at once.
        flat = [p for p in candidates
                if os.path.basename(p) in (f"{fid}.md",) or
                os.path.basename(p).endswith(f"-{fid}.md")]
        if len(flat) != 1:
            naive_ambiguous.append(f"{fid} -> {', '.join(flat) if flat else '(nothing)'}")

    # The structural cause, reported beside the symptom so a reader is not left to infer it.
    ids = sorted(facts)
    suffix_pairs = [f"'{a}' is a hyphen-suffix of '{b}'"
                    for a in ids for b in ids if a != b and b.endswith("-" + a)]

    by_convention = by_prefix = unresolvable = 0
    odd: list[str] = []
    for fid, (_v, _a, rel) in sorted(facts.items()):
        base = os.path.basename(rel)[:-3]
        if base == fid:
            by_convention += 1
        elif base.endswith("-" + fid):
            by_prefix += 1
        else:
            unresolvable += 1
            odd.append(f"{fid} -> {rel}")

    # THE CROSS-LINK COUNT IS A DECLARED OVER-COUNT, and the bias is deliberate because it
    # argues AGAINST the comfortable reading (fewer links ⇒ an easier removal). A lexical
    # scan cannot tell a link from prose ABOUT the link syntax, and the false positive is
    # live rather than hypothetical: writing this leaf up put the literal placeholder in
    # three tracked files, so `id` became a "dangling target" of the leg measuring it —
    # `0071`'s *mention is not invocation* on a third axis. The template's own `other-id` /
    # `other-fact-id` are the same class. Dangling targets are therefore reported BY NAME as
    # CANDIDATES for a reader to classify, never published as a defect count.
    out = sh("git", "grep", "-oh", "-E", r"\[\[[a-z0-9-]+\]\]", "--", "*.md")
    targets = sorted({ln.strip()[2:-2] for ln in out.split() if ln.startswith("[[")})
    if not targets:
        raise Floor("no `[[id]]` cross-links found anywhere — the ROUTE leg's whole subject "
                    "is missing, so its zero would be an artifact of the extractor")
    resolved = [t for t in targets if t in facts]
    dangling = [t for t in targets if t not in facts]
    return {"facts": len(facts),
            "candidates": len(candidates),
            "non_fact_candidates": len(candidates) - len(facts),
            "id_is_basename": by_convention,
            "id_is_basename_suffix": by_prefix,
            "id_resolves_to_no_filename": unresolvable,
            "rule_exact": rule_exact,
            "rule_suffix": rule_suffix,
            "rule_resolves_none": rule_none,
            "rule_ambiguous": rule_ambiguous,
            "rule_wrong_file": rule_wrong,
            "naive_ambiguous": naive_ambiguous,
            "hyphen_suffix_id_pairs": suffix_pairs,
            "odd": odd[:10],
            "xlink_occurrences": len(out.split()),
            "xlink_targets": len(targets),
            "xlink_resolved": len(resolved),
            "xlink_dangling": dangling}


def measure(map_path: str = "KNOWLEDGE_MAP.md") -> dict:
    bundle = collect(map_path)
    return {"map": map_path,
            "file_bytes": len(bundle["text"].encode("utf-8")),
            "facts": len(bundle["facts"]),
            "scan_dirs": bundle["scan_dirs"],
            "route": route(bundle)}


# --------------------------------------------------------------------------- reporting
def report(res: dict) -> None:
    print(f"{res['map']}: {res['file_bytes']:,} B over {res['facts']} fact(s)")
    print(f"  scan dirs (from the map's own header): {' '.join(res['scan_dirs'])}")

    t = res["route"]
    print("\nLEG 3 — ROUTE (what rule 5's *removed WITH A LINK* has to provide)")
    print(f"  fact id == its filename                    : {t['id_is_basename']} of {t['facts']}")
    print(f"  fact id is a SUFFIX of its filename        : {t['id_is_basename_suffix']}")
    print(f"  fact id matches no filename at all         : {t['id_resolves_to_no_filename']}")
    for o in t["odd"]:
        print(f"      {o}")

    print("  THE RULE (exact basename `<id>.md`, ELSE hyphen-suffix `*-<id>.md`) over "
          f"{t['candidates']} candidate\n  `.md` under the scan dirs, of which "
          f"{t['non_fact_candidates']} carry no `answers:` and are reachable by mistake:")
    print(f"    resolves to EXACTLY ONE, and it is the fact's OWN file "
          f": {t['rule_exact'] + t['rule_suffix']} of {t['facts']} "
          f"(exact {t['rule_exact']} / suffix {t['rule_suffix']})")
    print(f"    resolves to NOTHING                                    "
          f": {len(t['rule_resolves_none'])}"
          + (f"  ({', '.join(t['rule_resolves_none'][:5])})" if t["rule_resolves_none"] else ""))
    print(f"    resolves to MORE THAN ONE                              "
          f": {len(t['rule_ambiguous'])}")
    for a in t["rule_ambiguous"][:5]:
        print(f"        {a}")
    print(f"    resolves to the WRONG file                             "
          f": {len(t['rule_wrong_file'])}")
    for w in t["rule_wrong_file"][:5]:
        print(f"        {w}")
    print("    WITHOUT precedence — one glob, both branches at once    "
          f": {len(t['naive_ambiguous'])} not exactly one")
    for n in t["naive_ambiguous"][:5]:
        print(f"        {n}")
    print(f"    ids that are a hyphen-suffix of another id (the cause) "
          f": {len(t['hyphen_suffix_id_pairs'])}")
    for p in t["hyphen_suffix_id_pairs"][:5]:
        print(f"        {p}")
    print("      PRECEDENCE IS PART OF THE RULE, NOT A DETAIL: the suffix branch alone is "
          "ambiguous\n      wherever one id is a hyphen-suffix of another, and it is the "
          "exact branch that\n      separates them. A table gave uniqueness for free; a rule "
          "has to assert it.")

    print(f"  `[[id]]` cross-links                       : {t['xlink_occurrences']} "
          f"occurrence(s) over {t['xlink_targets']} distinct target(s)")
    print(f"    resolve to a fact                        : {t['xlink_resolved']}")
    print(f"    resolve to nothing — CANDIDATES, not a defect count : "
          f"{len(t['xlink_dangling'])}"
          + (f"  ({', '.join(t['xlink_dangling'])})" if t["xlink_dangling"] else ""))
    print("      a lexical scan cannot tell a LINK from prose about the link SYNTAX; the "
          "template's\n      own placeholders and this leg's own write-up both land here.")

    print("\nNOT A GATE: this exit code is instrument health (a floor is 2), never the "
          "repository's\ncompliance. The duplicate is PROVED and acted on; what is left is the "
          "route.")


# --------------------------------------------------------------------------- control
def self_test() -> int:
    """Rung-R1 rows: constructed text and in-process rebinding, so no file is mutated and
    `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur (`0047`)."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    # S0 — THE REAL REPOSITORY FIRST (`TOOLBOX.md` §7's saturated-instrument trap): every
    # floor must be clear before any row below is allowed to mean anything.
    try:
        live = measure()
        row("S0", live["facts"] > 0,
            "the live repository clears every floor")
    except Floor as exc:
        live = None
        row("S0", False, f"the live repository trips a floor: {exc}")

    CARD = ("---\nid: x-fact\ntitle: A title\nanswers:\n  - how do I x\n  - why x\n"
            "date: 2026-01-01\nstatus: accepted\nevidence: some ev\nreverify: run it\n"
            "---\nbody\n")

    # S1 — THE PARSE, on every shape the bundle's constrained YAML subset declares.
    vals, ans = parse_front_matter(CARD)
    row("S1", vals["id"] == "x-fact" and ans == ["how do I x", "why x"],
        "the block-list and scalar forms both parse")
    row("S1b", parse_front_matter("no front matter\n") == ({}, []),
        "a file with no front matter yields no fact")
    v2, a2 = parse_front_matter("---\nid: y\nanswers: [a, b]\n---\n")
    row("S1c", a2 == ["a", "b"], "the inline-list form parses")

    # S3 — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9), RETARGETED. It used to remove
    # the `## Facts (by id)` heading and require a floor; that section no longer exists, so
    # the row was rewritten against the surviving structural reader rather than deleted —
    # the map header's own scan-directory declaration, without which this probe would be
    # scanning a set of its own choosing and calling the agreement a result.
    real_read = read
    try:
        globals()["read"] = lambda p: ("# Knowledge Map\n\n> **168** facts\n"
                                       "> no directories declared here\n") \
            if p == "KNOWLEDGE_MAP.md" else real_read(p)
        try:
            collect()
            row("S3", False, "a header naming no scan directories ⇒ floor did NOT fire")
        except Floor:
            row("S3", True, "a header naming no scan directories ⇒ floor fires")
    finally:
        globals()["read"] = real_read

    # S4 — THE HEADER ORACLES, BOTH DIRECTIONS. The generator writes the fact count into the
    # map; if this probe parses a different set the comparison below is meaningless, so the
    # disagreement must abort rather than resolve in the probe's favour.
    try:
        hdr = map_header("# M\n\n> **7** facts · x\n> front-matter in: `docs/knowledge`\n")
        row("S4", hdr == (7, ["docs/knowledge"]),
            "the two header oracles are READ from the map, never typed here")
    except Floor:
        row("S4", False, "the header oracles did not parse")
    try:
        map_header("# M\n\n> no counts here\n")
        row("S4b", False, "a header with no declared count ⇒ floor did NOT fire")
    except Floor:
        row("S4b", True, "a header with no declared count ⇒ floor fires")

    # S5 — AND THE COUNT OACLE IS LIVE RATHER THAN INERT: sweep the declared count away from
    # the truth and `collect()` must refuse. A floor that only fires when the map is absent
    # would never catch the case it exists for — a probe silently scanning the wrong set.
    real_hdr = map_header
    try:
        globals()["map_header"] = lambda t: (999999, real_hdr(t)[1])
        try:
            collect()
            row("S5", False, "a fact count disagreeing with the header ⇒ floor did NOT fire")
        except Floor:
            row("S5", True, "a fact count disagreeing with the header ⇒ floor fires")
    finally:
        globals()["map_header"] = real_hdr

    # S6/S7 — THE RESIDUE AND TOKENIZER ROWS RETIRED WITH THEIR LEGS. They held the `none`
    # corpus at 100 %, the corpus NESTING floor, and the `_`-at-a-token's-edge rule that had
    # manufactured 134 phantom survivors. Every one was a statement about the catalog's
    # text, and the catalog is gone — so they are removed rather than left to pass over an
    # empty input, which is the vacuous green this file refuses everywhere else. Their last
    # readings are in the module docstring and in decision `0078`.

    # S8 — THE ROUTE LEG IS NOT A CONSTANT. The two filename conventions are live in this
    # repository at once (`docs/knowledge/<id>.md` and `docs/decisions/NNNN-<id>.md`), so a
    # leg reporting either total alone would be reporting a constant.
    if live:
        t = live["route"]
        row("S8", t["id_is_basename"] > 0 and t["id_is_basename_suffix"] > 0,
            "both live filename conventions are counted, and separately")
        row("S8b", t["id_is_basename"] + t["id_is_basename_suffix"]
            + t["id_resolves_to_no_filename"] == t["facts"],
            "and the three route buckets partition the fact set exactly")
    else:
        row("S8", False, "no live measurement for the route leg")
        row("S8b", False, "no live measurement for the route partition")

    # S9 — THE RESOLUTION RULE IS TOTAL *AND* INJECTIVE on the live tree. This is the
    # property `-2.5c1` rules on: a stored table gives uniqueness for free, so a rule that
    # replaces one has to be checked for it or the removal swaps a checked fact for an
    # unchecked convention.
    if live:
        t = live["route"]
        row("S9", t["rule_exact"] + t["rule_suffix"] == t["facts"]
            and not t["rule_resolves_none"] and not t["rule_ambiguous"]
            and not t["rule_wrong_file"],
            "every id resolves to EXACTLY ONE file and it is the fact's own")
    else:
        row("S9", False, "no live measurement for the resolution rule")

    # S9b — PRECEDENCE IS LOAD-BEARING, held on CONSTRUCTED input rather than on the live
    # tree. The live naive-glob figure is REPORTED and deliberately not asserted: it is a
    # statement about a defect (two cards whose ids nest), and a row asserting a defect
    # expires the day the defect is repaired — the `-2.26` class this tree has now hit five
    # times. What cannot expire is the mechanism, so that is what is pinned here.
    cand = ["docs/knowledge/mux-if-emit.md",
            "docs/knowledge/case-mux-if-emit.md",
            "docs/knowledge/casez-mux-if-emit.md"]
    flat = [p for p in cand if os.path.basename(p) == "mux-if-emit.md"
            or os.path.basename(p).endswith("-mux-if-emit.md")]
    row("S9b", len(flat) == 3 and resolve("mux-if-emit", cand) == ("exact", cand[:1]),
        "the precedence-free glob is AMBIGUOUS where exact-first resolves uniquely")

    # S9c — AND THE EXACT BRANCH IS NOT MERELY PREFERRED, IT IS EXCLUSIVE: with no exact
    # file the suffix branch is consulted and reports every match, so an ambiguity there is
    # visible rather than silently resolved by ordering.
    row("S9c", resolve("emit", ["docs/knowledge/a-emit.md", "docs/knowledge/b-emit.md"])
        == ("suffix", ["docs/knowledge/a-emit.md", "docs/knowledge/b-emit.md"]),
        "a suffix-branch ambiguity is REPORTED, never resolved by ordering")
    row("S9d", resolve("nowhere", ["docs/knowledge/other.md"]) == ("suffix", []),
        "an id matching nothing resolves to nothing, not to a nearest neighbour")

    # S9e — THE CANDIDATE UNIVERSE FLOOR. The rule resolves into a directory, so an empty
    # candidate list would make every verdict above vacuous rather than clean.
    try:
        route({"facts": {}, "scan_dirs": ["no/such/dir"]})
        row("S9e", False, "an empty candidate universe ⇒ floor did NOT fire")
    except Floor:
        row("S9e", True, "an empty candidate universe ⇒ floor fires")

    # F1 — AN EMPTY FACT SET IS A BROKEN EXTRACTOR, NOT A CLEAN CATALOG.
    real_parse = parse_front_matter
    try:
        globals()["parse_front_matter"] = lambda t: ({}, [])
        try:
            collect()
            row("F1", False, "a fact set of zero ⇒ floor did NOT fire")
        except Floor:
            row("F1", True, "a fact set of zero ⇒ floor fires")
    finally:
        globals()["parse_front_matter"] = real_parse

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<5} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"km-catalog-duplication --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()
    try:
        res = measure()
    except Floor as exc:
        print(f"km-catalog-duplication: FLOOR: {exc}", file=sys.stderr)
        return 2
    if args.json:
        res = {k: v for k, v in res.items()}
        print(json.dumps(res, indent=2, sort_keys=True, default=sorted))
    else:
        report(res)
    return 0


if __name__ == "__main__":
    sys.exit(main())
