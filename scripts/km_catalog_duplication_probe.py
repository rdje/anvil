#!/usr/bin/env python3
"""IS THE `Facts (by id)` CATALOG A *PROVED* DUPLICATE OF THE CARDS, AND WHAT WOULD REPLACE IT?

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5c`, whose acceptance requires the duplicate
proved **before a byte moves** (`.8a`, `.10a`, and the containment doctrine's rule 5:
*"content already present in a richer canonical source is proved duplicate, then removed
**with a link** rather than copied into another store"*).

THREE LEGS, MEASURED AT DIFFERENT STRENGTHS AND NEVER SUMMED. They answer three different
questions and the last one is the one a reproduction proof is silent about.

  REPRODUCTION  — STRUCTURAL, and the strongest leg. Every catalog entry is re-derived from
                  its own card's front matter by an INDEPENDENT re-implementation of the
                  parse, then compared byte for byte. This is deliberately not an import of
                  `gen_knowledge_map.sh`: a projection compared against the code that
                  produced it establishes only that the code is deterministic. Two parses
                  agreeing on 168 entries establishes that the catalog carries no field the
                  card does not.

  RESIDUE       — LEXICAL, and therefore an UPPER BOUND. Catalog words absent from a
                  widening corpus, scored over four layers ordered by *where the contract
                  says the content belongs* rather than by convenience, with an ANATOMY
                  (identifier / numeric / prose) beside the percentage. `.8a` concluded
                  *seal* from a percentage and `.8a2` reversed it from the buckets, so the
                  anatomy is printed and the percentage is not a verdict. `words()` matches
                  whole tokens, so a name occurring only inside a LONGER name reports as
                  existing nowhere — see [[an-exact-token-residue-cannot-see-its-own-prefix]].

  ROUTE         — THE LEG RULE 5 ACTUALLY TURNS ON, and neither of the others can see it.
                  A proved duplicate is removed *with a link*, so the question is what an
                  **id-keyed** lookup costs once the only id-keyed surface is gone. The
                  question shards are keyed by QUESTION; the catalog is the one place a
                  fact id resolves to a path. This leg measures whether the filename
                  convention is total, whether the RULE that replaces the table is
                  **injective**, and how many `[[id]]` cross-links depend on it.

                  TOTALITY IS NOT SUFFICIENCY, and reporting only the first cost this leg
                  its own finding (`-2.5c1`). *"Every id matches some filename"* is what
                  `id_is_basename` + `id_is_basename_suffix` answer, and a lookup that
                  returns THREE files satisfies it while resolving nothing: `mux-if-emit`
                  is a hyphen-suffix of `case-mux-if-emit` and of `casez-mux-if-emit`, all
                  three live cards. So the rule that replaces a stored table is
                  **exact-match-first**, and the leg asserts what a table gives for free —
                  that each id resolves to EXACTLY ONE file and that file is the fact's
                  own. The naive, precedence-free glob is measured beside it, because the
                  gap between the two IS the reason precedence is part of the rule.

FLOORS, because an extractor that matches nothing reads exactly like a repository whose
catalog is already pure duplicate (`TOOLBOX.md` §7). Two are ORACLES THIS PROBE DID NOT
BUILD, both written by the generator into the map's own header: the declared fact count and
the declared scan directories. A probe that parsed a different set from the one the map was
generated over would otherwise report a comfortable zero. Every floor aborts at **exit 2**,
distinct from any verdict.

NOT A GATE. The exit code is instrument health; a catalog that is 98.7 % of its file prints
at exit 0, because the disposition is `-2.5c1`'s.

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

CATALOG_HEADING = "\n## Facts (by id)\n"
# The generator writes both of these into the map header. They are the two oracles below.
HEADER_FACTS_RE = re.compile(r"\*\*(\d+)\*\* facts")
HEADER_DIRS_RE = re.compile(r"front-matter in: `([^`]+)`")

WORD_RE = re.compile(r"[a-z0-9_]+")
NUMERIC_RE = re.compile(r"^[0-9][0-9_]*$")
IDENTIFIER_RE = re.compile(r"^(?:[a-z0-9]+_[a-z0-9_]*|[a-z]+[0-9]+[a-z0-9_]*)$")

# `_` IS A WORD CHARACTER INSIDE A TOKEN AND MARKUP AT ITS EDGE, and conflating the two
# manufactured a residue out of nothing. `_` must stay internal — splitting `km_output` into
# two words is the under-count [[an-exact-token-residue-cannot-see-its-own-prefix]] warns
# about — but the catalog renders a title as markdown emphasis (`_A title_`) where the card
# carries the bare scalar (`title: A title`), so the FIRST cut glued the marker onto the word
# and reported `_an`, `_anvil`, `8x_` as content existing nowhere. Measured: 134 survivors
# against every tracked file, the great majority of them that artifact. Trimming the edges
# keeps both properties, and rows `S7b`/`S7c` hold it live in both directions.

CORPORA = ("none", "own_card", "all_cards", "tracked")


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def read(path: str) -> str:
    with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as fh:
        return fh.read()


def words(text: str) -> set[str]:
    return {t for t in (m.strip("_") for m in WORD_RE.findall(text.lower())) if t}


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

    AN INDEPENDENT RE-IMPLEMENTATION, ON PURPOSE. Importing the generator's awk would make
    the REPRODUCTION leg compare a value with itself; the whole strength of that leg is that
    two parses written from the same *specification* agree on every entry.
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


def render_entry(fid: str, vals: dict[str, str], answers: list[str], rel: str) -> str:
    """One catalog entry as the generator renders it (`gen_knowledge_map.sh` §catalog)."""
    out = [f"### {fid}"]
    if vals.get("title"):
        out += [f"_{vals['title']}_", ""]
    out.append("- **answers:** " + " | ".join(answers))
    out.append(f"- **date:** {vals.get('date') or '—'} · "
               f"**status:** {vals.get('status') or 'current'}")
    if vals.get("evidence"):
        out.append(f"- **evidence:** `{vals['evidence']}`")
    if vals.get("reverify"):
        out.append(f"- **reverify:** `{vals['reverify']}`")
    out.append(f"- **source:** [`{rel}`]({rel})")
    return "\n".join(out)


# --------------------------------------------------------------------------- collection
def map_header(text: str) -> tuple[int, list[str]]:
    """The two oracles the GENERATOR wrote into the map — never re-typed here."""
    head = text.split(CATALOG_HEADING, 1)[0]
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
    if CATALOG_HEADING not in text:
        raise Floor(f"{map_path} carries no `## Facts (by id)` section — the subject of "
                    "this probe is absent, so a clean result would mean nothing")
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
                    "the catalog was generated over, so no comparison below is meaningful")

    catalog = text.split(CATALOG_HEADING, 1)[1]
    entries: dict[str, str] = {}
    for block in catalog.split("\n### ")[1:]:
        whole = "### " + block.rstrip("\n")
        entries[whole.split("\n", 1)[0][4:].strip()] = whole
    if not entries:
        raise Floor("the catalog section parsed to zero entries — the block splitter is "
                    "broken, and every leg below would report a vacuous zero")
    return {"map": map_path, "text": text, "catalog": catalog,
            "entries": entries, "facts": facts, "scan_dirs": scan_dirs}


# --------------------------------------------------------------------------- the legs
def reproduction(bundle: dict) -> dict:
    entries, facts = bundle["entries"], bundle["facts"]
    exact = differs = absent = 0
    failures: list[tuple[str, str]] = []
    for fid, (vals, answers, rel) in sorted(facts.items()):
        got = entries.get(fid)
        if got is None:
            absent += 1
            failures.append((fid, "no catalog entry"))
        elif got == render_entry(fid, vals, answers, rel):
            exact += 1
        else:
            differs += 1
            failures.append((fid, "entry differs from its card"))
    orphans = sorted(set(entries) - set(facts))
    return {"facts": len(facts), "entries": len(entries), "exact": exact,
            "differs": differs, "absent": absent, "orphans": orphans,
            "failures": failures[:20]}


def corpus_words(bundle: dict, layer: str, fid: str | None = None) -> set[str]:
    """The vocabulary of one widening corpus. `none` is the rung-R1 endpoint: it must cover
    nothing, so a probe whose subtraction has quietly stopped working fails its own floor."""
    if layer == "none":
        return set()
    facts = bundle["facts"]
    if layer == "own_card":
        assert fid is not None
        return words(read(facts[fid][2]))
    if layer == "all_cards":
        return words("\n".join(read(v[2]) for v in facts.values()))
    if layer == "tracked":
        # THE SURFACE IS EXCISED FROM ITS OWN CORPUS. A catalog that covers itself makes the
        # residue 0 by construction, which is the vacuous pass this leg exists to avoid; the
        # shard set goes with it, being the same generated artifact one level down.
        #
        # THE CORPUS IS THE TREE AS IT WILL BE COMMITTED — tracked files PLUS untracked ones
        # git does not ignore — and that is a correctness property rather than generosity.
        # `git ls-files` alone measures the tree as it was BEFORE the slice, so a card added
        # in this very commit reports its own vocabulary as content existing nowhere: caught
        # live, the single survivor being a word from the card being added. Ignored paths
        # (`.cache/scratch/`) stay out by `--exclude-standard`, so scratch cannot pad it.
        shards = (bundle["map"][:-3] if bundle["map"].endswith(".md") else bundle["map"]) + "-shards/"
        paths = sh("git", "ls-files").splitlines()
        paths += sh("git", "ls-files", "--others", "--exclude-standard").splitlines()
        acc: list[str] = []
        for p in sorted(set(paths)):
            if not p or p == bundle["map"] or p.startswith(shards):
                continue
            try:
                acc.append(read(p))
            except OSError:
                continue
        return words("\n".join(acc))
    raise Floor(f"unknown corpus layer {layer!r}")


def anatomy(tokens: set[str]) -> dict[str, int]:
    out = {"identifier": 0, "numeric": 0, "prose": 0}
    for t in tokens:
        if NUMERIC_RE.match(t):
            out["numeric"] += 1
        elif IDENTIFIER_RE.match(t):
            out["identifier"] += 1
        else:
            out["prose"] += 1
    return out


def residue(bundle: dict) -> dict:
    """Catalog words absent from each widening corpus, with the anatomy of the survivors."""
    facts = bundle["facts"]
    per_layer: dict[str, dict] = {}
    for layer in CORPORA:
        survivors: set[str] = set()
        total = 0
        if layer == "own_card":
            # scored PER ENTRY against its own card, then unioned — the strictest layer,
            # and the only one that can say a given entry carries something its card lacks
            for fid, (vals, answers, rel) in facts.items():
                ent = bundle["entries"].get(fid)
                if ent is None:
                    continue
                w = words(ent)
                total += len(w)
                survivors |= (w - corpus_words(bundle, "own_card", fid))
        else:
            w = words(bundle["catalog"])
            total = len(w)
            survivors = w - corpus_words(bundle, layer)
        per_layer[layer] = {
            "scored": total,
            "residue": len(survivors),
            "pct": (100.0 * len(survivors) / total) if total else 0.0,
            "anatomy": anatomy(survivors),
            "sample": sorted(survivors)[:25],
        }
    if per_layer["none"]["residue"] != per_layer["none"]["scored"]:
        raise Floor("the `none` corpus covered something — the subtraction is broken, and "
                    "every residue figure below is understated by an unknown amount")
    # MONOTONICITY: the corpora are NESTED by construction, so a wider one can only cover
    # more. A violation does not mean *more unique content was found* — it means the layers
    # are not comparable and no figure above may be read against another. It is assertable
    # only because `tracked` now includes uncommitted files; before that repair a card added
    # in the current slice broke it, which is how the defect was found.
    if per_layer["tracked"]["residue"] > per_layer["all_cards"]["residue"]:
        raise Floor(
            f"residue GREW as the corpus widened ({per_layer['all_cards']['residue']} over "
            f"the cards, {per_layer['tracked']['residue']} over the whole tree) — the two "
            "layers are not nested, so neither figure can be read against the other")
    return per_layer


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
    cat_bytes = len(bundle["catalog"].encode("utf-8"))
    file_bytes = len(bundle["text"].encode("utf-8"))
    return {"map": map_path,
            "file_bytes": file_bytes,
            "catalog_bytes": cat_bytes,
            "catalog_share": 100.0 * cat_bytes / file_bytes if file_bytes else 0.0,
            "scan_dirs": bundle["scan_dirs"],
            "reproduction": reproduction(bundle),
            "residue": residue(bundle),
            "route": route(bundle)}


# --------------------------------------------------------------------------- reporting
def report(res: dict) -> None:
    print(f"{res['map']}: {res['file_bytes']:,} B, of which the `Facts (by id)` catalog is "
          f"{res['catalog_bytes']:,} B ({res['catalog_share']:.1f} %)")
    print(f"  scan dirs (from the map's own header): {' '.join(res['scan_dirs'])}")

    r = res["reproduction"]
    print("\nLEG 1 — REPRODUCTION (structural; an INDEPENDENT second parse)")
    print(f"  catalog entries {r['entries']}   facts on disk {r['facts']}")
    print(f"  reproduced BYTE-FOR-BYTE from the card's own front matter : "
          f"{r['exact']} of {r['facts']}")
    print(f"  differs from its card                                     : {r['differs']}")
    print(f"  fact with no catalog entry                                : {r['absent']}")
    print(f"  catalog entry with no card (an orphan — a UNIQUE fact)    : {len(r['orphans'])}")
    for fid, why in r["failures"]:
        print(f"      {fid}  —  {why}")
    for o in r["orphans"][:10]:
        print(f"      orphan: {o}")

    print("\nLEG 2 — RESIDUE (lexical, an UPPER BOUND; read the ANATOMY, not the percentage)")
    print(f"  {'corpus':<12}{'scored':>8}{'residue':>9}{'pct':>8}   anatomy (ident/num/prose)")
    for layer in CORPORA:
        d = res["residue"][layer]
        a = d["anatomy"]
        print(f"  {layer:<12}{d['scored']:>8}{d['residue']:>9}{d['pct']:>7.1f}%   "
              f"{a['identifier']}/{a['numeric']}/{a['prose']}")
    for layer in ("own_card", "tracked"):
        s = res["residue"][layer]["sample"]
        if s:
            print(f"  survivors against {layer}: {', '.join(s)}")
    print("  READ THE SURVIVORS, NOT THE PERCENTAGE: against its own card an entry's only "
          "non-card\n  content is the `source:` POINTER — the label, the path components, "
          "and a decision\n  record's numeric prefix. That is the very thing rule 5 says a "
          "removal must PRESERVE.")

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
          "repository's\ncompliance. LEG 1 is the duplicate proof; LEG 3 is the question it "
          "cannot answer.")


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
        row("S0", live["reproduction"]["entries"] > 0,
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

    # S2 — THE RENDERER REPRODUCES THE GENERATOR'S OWN SHAPE, and its two defaults are held
    # separately: a card with no `status:` must render `current`, and no `date:` must render
    # the em-dash. Those are the only two places the catalog carries a value no card does.
    ent = render_entry("x-fact", vals, ans, "docs/knowledge/x-fact.md")
    row("S2", ent.startswith("### x-fact\n_A title_\n\n- **answers:** how do I x | why x"),
        "an entry renders id, title and the joined answers")
    bare = render_entry("z", {}, ["q"], "p.md")
    row("S2b", "- **date:** — · **status:** current" in bare,
        "and the two RENDER DEFAULTS are the catalog's only non-card content")

    # S3 — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9). With the catalog heading gone
    # the probe must refuse, not report a clean duplicate: an absent subject and a proved
    # one are the same number to a leg that does not floor.
    real_read = read
    try:
        globals()["read"] = lambda p: ("# Knowledge Map\n\n> **168** facts\n"
                                       "> front-matter in: `docs/knowledge`\n") \
            if p == "KNOWLEDGE_MAP.md" else real_read(p)
        try:
            collect()
            row("S3", False, "a map with no catalog section ⇒ floor did NOT fire")
        except Floor:
            row("S3", True, "a map with no catalog section ⇒ floor fires")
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

    # S6 — THE `none` CORPUS IS THE RUNG-R1 ENDPOINT: it must cover nothing, so a residue
    # subtraction that has quietly stopped working fails here instead of printing a 0.
    row("S6", corpus_words({"facts": {}, "map": "m.md"}, "none") == set(),
        "the `none` corpus covers nothing — the residue endpoint is live")
    if live:
        n = live["residue"]["none"]
        row("S6b", n["residue"] == n["scored"] and n["pct"] == 100.0,
            "and on the live tree it scores 100 % residue, as an endpoint must")
    else:
        row("S6b", False, "no live measurement to check the residue endpoint against")

    # S6c — THE NESTING FLOOR, on constructed layers rather than on the live tree, so it is
    # proved able to fire without waiting for the condition that first exposed it (a card
    # added in the current slice, invisible to `git ls-files`).
    try:
        residue({"facts": {}, "map": "m.md", "entries": {}, "catalog": ""})
        row("S6c", True, "an empty subject does not trip the nesting floor")
    except Floor:
        row("S6c", False, "the nesting floor fired on an empty subject")
    if live:
        r = live["residue"]
        row("S6d", r["tracked"]["residue"] <= r["all_cards"]["residue"] <= r["none"]["residue"],
            "and on the live tree the corpora are NESTED — residue only shrinks as they widen")
    else:
        row("S6d", False, "no live measurement to check corpus nesting against")

    # S7 — THE ANATOMY DISCRIMINATES, which is the whole reason a percentage is not the
    # verdict here (`.8a` concluded seal from one; `.8a2` reversed it from the buckets).
    a = anatomy({"scripts_foo", "2026", "because", "km_output", "42", "the"})
    row("S7", a == {"identifier": 2, "numeric": 2, "prose": 2},
        "identifier / numeric / prose are told apart")

    # S7b/S7c — THE TOKENIZER'S EDGE RULE, HELD IN BOTH DIRECTIONS, because getting it wrong
    # in either produces a confident number: keep the marker and a title's first word is a
    # phantom survivor (the first cut's 134); drop `_` entirely and `km_output` splits into
    # two words that the corpus then matches for the wrong reason.
    row("S7b", words("_A title_ km_output 8x_") == {"a", "title", "km_output", "8x"},
        "markdown emphasis is trimmed at a token's EDGE")
    row("S7c", "km_output" in words("km_output") and "km" not in words("km_output"),
        "and `_` stays a word character INSIDE a token — the identifier is not split")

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
