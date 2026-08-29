#!/usr/bin/env python3
"""Join every published claim about ANVIL's emit-projection chain against what
``src/gen/mod.rs`` actually executes — its ORDER (default) and its SIZE (``--counts``).

``STRUCTURED-EMISSION-EXPANSION-2.4``. The tenth structured surface made an
**ordering** claim false: ``src/config.rs`` documented ``casez_mux_if`` as *"the pass
runs last"* when it runs **ninth of ten** and ``nested_generate_loop`` runs after it.
The idiom is repo-wide, so the question is not *"is this one sentence wrong?"* but
*"which of them does the executed order contradict?"* — and that is a join, not a
reading.

WHY A PRODUCER RATHER THAN A GREP. ``STRUCTURED-EMISSION-EXPANSION-2.3`` closed a
neighbouring class with ``reverify_knob_presets.py --spread`` and its follow-up
``.3a`` found the correction that generalises: **that census was line-keyed, and four
of the class's source defects hid behind a single line break.** So this one flattens
every file — comment prefixes stripped, lines joined — before it matches anything, and
a claim split across a ``///`` boundary is one string here.

WHAT IT DERIVES, AND WHAT IT IS TOLD. Nothing about the chain is written down:

* the **pass chain** is the ordered sequence of ``crate::ir::<m>::annotate_<f>(`` calls
  in ``src/gen/mod.rs``, taken per lane (``generate_module`` / ``generate_design``) and
  asserted equal — a claim about "the order" is meaningless if the two lanes disagree;
* the **projection sub-chain** — the set the corpus calls *"the ten projections"* — is
  the chain restricted to passes guarded by a single ``self.cfg.<knob>`` that the
  **binary** reports as a structured-emission surface: the nine non-version-gated ones
  read from ``anvil --profile structured-emission-max --dump-config`` plus the
  version-gated member, whose name is read out of ``src/config.rs``'s own
  ``VERSION_GATED_EMIT_SURFACE`` definition rather than re-typed here;
* the **aliases** a sentence may use for a pass (``the cone pass``, ``the nested
  pass``, ``the tenth pass``) are generated from the derived chain, so a new surface
  gets its aliases for free.

The only literal in this file that names the subject is the idiom itself.

THE RULING THE PARTITION ENCODES, stated because it is a judgement and not a
measurement. ``last`` denotes a position in a total order; a reader cannot recover
*"last among the six passes I exclude"* from it, and a parenthetical reason
(``(after cone_function)``) explains **why** the pass sits where it does without
narrowing **what** ``last`` claims. So a site is ``CONTRADICTED`` when its subject is
not the last member of the scope its own sentence names — the projections when it says
*"of the ten"*, the whole chain otherwise. The repair is never to promote the sentence
to the absolute reading; it is to state the relative claim the sentence actually needs
(*"runs after X"*, *"excludes the marks of the passes that run before it"*), which is
the form ``book/src/knobs.md`` had already reached and ``src/`` had not.

Usage::

    python3 scripts/pass_order_census.py            # the full partition
    python3 scripts/pass_order_census.py --json
    python3 scripts/pass_order_census.py --check    # exit 1 on any CONTRADICTED site
    python3 scripts/pass_order_census.py --self-test

``--check`` is the watchable half of the class and is scoped to the layers whose
contract permits a repair: ``src/``, ``tests/``, ``book/src/`` and the live root
documents. ``docs/tasks/`` is layer-B history, ``DEVELOPMENT_NOTES.md`` is an
append-only ledger and ``docs/decisions/`` takes additive corrections only — a check
that demanded edits there would be demanding a doctrine violation.

Exit codes: ``0`` the run is healthy (``--check``: no contradicted site in a
repairable layer), ``1`` ``--check`` found one, ``2`` the instrument could not run
(a floor tripped, the chain could not be derived, the binary would not answer).
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

GEN = "src/gen/mod.rs"
CONFIG = "src/config.rs"

# The one thing this file matches for. Everything else about the subject is derived.
IDIOM = re.compile(r"\bruns?\s+\*{0,2}last\*{0,2}", re.IGNORECASE)

ORDINAL_WORDS = [
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
]

NUMBER_WORDS = {w: i + 1 for i, w in enumerate(ORDINAL_WORDS)}
CARDINAL_WORDS = {
    "one": 1,
    "two": 2,
    "three": 3,
    "four": 4,
    "five": 5,
    "six": 6,
    "seven": 7,
    "eight": 8,
    "nine": 9,
    "ten": 10,
    "eleven": 11,
    "twelve": 12,
}

# A consequence clause that is true only of the chain's last member. These are what
# make a site absolute even when the word `last` is parenthesised away.
UNIVERSAL_CONSEQUENCE = [
    "every sibling",
    "all sibling",
    "all of them",
    "union of every",
    "every one of these sets",
    "so all sibling",
]

# Layers whose contract permits repairing a landed sentence in place.
REPAIRABLE_LAYERS = {"source", "book", "live"}

# Attribution sources a GATE may act on. An `item` / `call-site` / `file` subject is
# read off a declaration, a call, or a filename — a structure that cannot be misread.
# A `prose` subject is the nearest pass name in the sentence, which is a heuristic and
# is right often enough to drive a worklist but not often enough to fail a commit:
# `book/src/knobs.md`'s nested-generate entry names `generate_loop_emit_prob` inside
# the very clause whose subject is `nested_generate_loop`. The census REPORTS every
# class with the evidence token that produced it; `--check` judges only the
# structural ones, so its cry-wolf rate is a property of the tree and not of English.
STRUCTURAL_SOURCES = {"item", "call-site", "file", "prose-subject"}


def die(msg: str) -> "None":
    print(f"pass_order_census: {msg}", file=sys.stderr)
    raise SystemExit(2)


# --------------------------------------------------------------------------- #
# Leg 1 — the executed pass chain, derived from src/gen/mod.rs
# --------------------------------------------------------------------------- #


@dataclass
class Pass:
    module: str
    func: str
    guards: list[str]
    lane: str
    line: int


CALL_RE = re.compile(r"crate::ir::(\w+)::(annotate_\w+)\s*\(")
GUARD_RE = re.compile(r"^\s*if\s+self\.cfg\.")
CFG_FIELD_RE = re.compile(r"self\.cfg\.(\w+)")
FN_RE = re.compile(r"^    (?:pub )?fn (\w+)")


def derive_chain(gen_src: str) -> dict[str, list[Pass]]:
    """The ordered annotate-pass sequence of each generator lane.

    A pass is attributed to the lane whose ``fn`` header most recently precedes it,
    and to the nearest preceding ``if self.cfg.…`` guard. Both are properties of the
    file, so a reordering of the real chain moves this list with it.
    """
    lines = gen_src.splitlines()
    lanes: dict[str, list[Pass]] = {}
    current_fn = "<file>"
    last_guard: list[str] = []
    for idx, line in enumerate(lines, start=1):
        m = FN_RE.match(line)
        if m:
            current_fn = m.group(1)
        if GUARD_RE.match(line):
            last_guard = CFG_FIELD_RE.findall(line)
        call = CALL_RE.search(line)
        if call:
            lanes.setdefault(current_fn, []).append(
                Pass(
                    module=call.group(1),
                    func=call.group(2),
                    guards=list(last_guard),
                    lane=current_fn,
                    line=idx,
                )
            )
    return lanes


def emit_surface_knobs() -> list[str]:
    """The structured-emission knob names, taken from the binary and from the one
    definition that names the version-gated member.

    The nine non-version-gated surfaces are whatever ``structured-emission-max``
    resolves to — the preset whose membership ``src/config.rs``'s
    ``structured_emission_max_preset_covers_every_non_version_gated_surface`` holds
    equal to ``non_version_gated_emit_surfaces()``. The tenth is named by
    ``VERSION_GATED_EMIT_SURFACE``, read from its definition rather than re-typed:
    a copy here would be the fourth hand-written list of a set
    ``STRUCTURED-EMISSION-EXPANSION-2.3`` reduced to one derivation.
    """
    try:
        proc = subprocess.run(
            [
                "cargo",
                "run",
                "--quiet",
                "--",
                "--seed",
                "1",
                "--profile",
                "structured-emission-max",
                "--dump-config",
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=900,
        )
    except (OSError, subprocess.SubprocessError) as exc:  # pragma: no cover
        die(f"could not run the binary to derive the emit-surface set: {exc}")
    if proc.returncode != 0:
        die(
            "`--profile structured-emission-max --dump-config` exited "
            f"{proc.returncode}; the emit-surface set cannot be derived\n"
            f"{proc.stderr.strip()[:800]}"
        )
    try:
        cfg = json.loads(proc.stdout)
    except json.JSONDecodeError as exc:
        die(f"--dump-config did not emit JSON: {exc}")
    live = sorted(
        k for k, v in cfg.items() if k.endswith("_emit_prob") and isinstance(v, (int, float)) and v > 0.0
    )
    config_src = (ROOT / CONFIG).read_text(encoding="utf-8")
    m = re.search(
        r'pub const VERSION_GATED_EMIT_SURFACE: &str = "([^"]+)";', config_src
    )
    if not m:
        die(
            f"VERSION_GATED_EMIT_SURFACE is not defined in {CONFIG} — it was renamed "
            "or removed, and this census would silently drop the version-gated "
            "surface from the projection chain"
        )
    version_gated = m.group(1)
    if version_gated in live:
        die(
            f"{version_gated} is documented as version-gated but the "
            "structured-emission-max preset raises it; the two authorities disagree"
        )
    if not live:
        die("the preset raised no emit surface at all — the derivation is empty")
    return sorted(live + [version_gated])


@dataclass
class Chain:
    passes: list[Pass]
    projections: list[Pass]
    knobs: list[str]
    lane_only: dict[str, list[str]] = field(default_factory=dict)

    @property
    def names(self) -> list[str]:
        return [p.module for p in self.passes]

    @property
    def projection_names(self) -> list[str]:
        return [p.module for p in self.projections]

    @property
    def last_pass(self) -> str:
        return self.passes[-1].module

    @property
    def last_projection(self) -> str:
        return self.projections[-1].module


def build_chain(knobs: list[str] | None = None, gen_src: str | None = None) -> Chain:
    src = gen_src if gen_src is not None else (ROOT / GEN).read_text(encoding="utf-8")
    lanes = derive_chain(src)
    lane_names = {k: [p.module for p in v] for k, v in lanes.items() if v}
    if len(lane_names) < 2:
        die(
            f"{GEN} yielded {len(lane_names)} annotate-pass lane(s); the chain cannot "
            "be cross-checked against itself"
        )
    # The lanes are not identical and are not meant to be — `generate_design` runs
    # design-only passes (`param`) the single-module lane has no subject for. What
    # must hold, and what a claim about "the order" rests on, is that every pass BOTH
    # lanes run appears in the SAME relative order in both; otherwise "the pass runs
    # after X" is a different fact per lane and no join is possible.
    shared = set.intersection(*(set(v) for v in lane_names.values()))
    restricted = {k: [n for n in v if n in shared] for k, v in lane_names.items()}
    if len({tuple(v) for v in restricted.values()}) != 1:
        detail = "\n".join(f"  {k}: {' -> '.join(v)}" for k, v in restricted.items())
        die(
            "the generator lanes do not run their shared annotate passes in the same "
            f"order, so no single 'the order' exists to join claims against:\n{detail}"
        )
    lane_only = {
        k: [n for n in v if n not in shared] for k, v in lane_names.items() if set(v) - shared
    }
    canonical = next(iter(restricted.values()))
    by_name = {p.module: p for v in lanes.values() for p in v}
    ordered = [by_name[n] for n in canonical]
    knob_set = set(knobs if knobs is not None else emit_surface_knobs())
    projections = [
        p for p in ordered if len(p.guards) == 1 and p.guards[0] in knob_set
    ]
    missing = knob_set - {p.guards[0] for p in projections}
    if missing:
        die(
            f"{sorted(missing)} are structured-emission knobs with no single-guard "
            f"annotate pass in {GEN}; the projection chain is incomplete"
        )
    if len(projections) < 2:
        die("fewer than two projection passes derived — the chain floor is tripped")
    return Chain(
        passes=ordered,
        projections=projections,
        knobs=sorted(knob_set),
        lane_only=lane_only,
    )


# --------------------------------------------------------------------------- #
# Leg 2 — the corpus, flattened so a line break cannot hide a claim
# --------------------------------------------------------------------------- #

PREFIX_RE = re.compile(r"^\s*(?://[/!]?|#|\*|-\s|\|)?\s*")


def flatten(text: str) -> tuple[str, list[int]]:
    """Return the file as one line-break-free string, plus a per-character line map.

    ``STRUCTURED-EMISSION-EXPANSION-2.3a``: a line-keyed census cannot see a claim
    whose subject ends one line and whose predicate begins the next, and four of that
    class's defects were exactly that shape. Comment prefixes are stripped so
    ``/// runs`` + ``/// **last**`` reads as one phrase.
    """
    flat_parts: list[str] = []
    line_of: list[int] = []
    for lineno, line in enumerate(text.splitlines(), start=1):
        body = PREFIX_RE.sub("", line)
        if flat_parts:
            flat_parts.append(" ")
            line_of.append(lineno)
        flat_parts.append(body)
        line_of.extend([lineno] * len(body))
    return "".join(flat_parts), line_of


def layer_of(path: str) -> str:
    if path.startswith(("src/", "tests/", "examples/", "build.rs")):
        return "source"
    # `scripts/` is TOOLING, not a live document, and getting this wrong is not
    # cosmetic: without it this file lands in `live` and the census gates its own
    # regex literals and comments — a check that can fail a commit on the text it
    # was written to read. Reported like any other layer, never gated.
    if path.startswith(("scripts/", "knowledge-map/", ".githooks/")):
        return "tooling"
    # A derived index is repaired by editing its SOURCE and regenerating, never in
    # place — an edit here is overwritten by the next `gen_*` run and the gate that
    # holds it at parity would fail in the meantime.
    if path.startswith(
        ("KNOWLEDGE_MAP", "DEVELOPMENT_NOTES_INDEX", "docs/TASK_TREE_INDEX")
    ):
        return "generated"
    if path.startswith("book/"):
        return "book"
    if path.startswith("docs/tasks/"):
        return "history"
    if path == "DEVELOPMENT_NOTES.md" or path.startswith("DEVELOPMENT_NOTES_INDEX"):
        return "ledger"
    if path.startswith(("docs/decisions/", "docs/knowledge/", "docs/evidence/")):
        return "record"
    if path.startswith("docs/"):
        return "docs"
    return "live"


def tracked_files() -> list[str]:
    proc = subprocess.run(
        ["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=False
    )
    if proc.returncode != 0:
        die("git ls-files failed; the corpus cannot be enumerated")
    keep = (".rs", ".md", ".py", ".sh", ".json", ".yml", ".toml")
    return [f for f in proc.stdout.splitlines() if f.endswith(keep)]


# --------------------------------------------------------------------------- #
# Leg 3 — attribute each site to a pass, and classify what it claims
# --------------------------------------------------------------------------- #


def aliases_for(chain: Chain) -> list[tuple[str, str]]:
    """(alias, pass-module) pairs, generated from the derived chain.

    Longest first, so ``case_mux_if`` never loses to ``case``. A first-token alias
    (``the cone pass``) is only accepted next to the word ``pass``; the caller
    enforces that, because ``generate`` and ``function`` are ordinary words.
    """
    pairs: list[tuple[str, str]] = []
    for i, p in enumerate(chain.passes):
        forms = {p.module, p.module.removesuffix("_emit"), p.func}
        for g in p.guards:
            forms.add(g)
            forms.add(g.removesuffix("_prob"))
        forms.add(p.module.removesuffix("_emit").replace("_", "-"))
        forms.add(p.module.split("_")[0])
        for f in forms:
            if f:
                pairs.append((f, p.module))
    for i, p in enumerate(chain.projections):
        if i < len(ORDINAL_WORDS):
            pairs.append((ORDINAL_WORDS[i], p.module))
    seen: set[tuple[str, str]] = set()
    out = []
    for a, m in sorted(pairs, key=lambda t: -len(t[0])):
        if (a, m) not in seen:
            seen.add((a, m))
            out.append((a, m))
    return out


# How far back a sentence may name its own subject. Sized from the corpus: a doc
# comment routinely opens with "Populated by the post-construction
# `crate::ir::mux_if_emit` pass …" and reaches the idiom several clauses later.
ATTRIBUTION_WINDOW = 600

ANAPHOR = re.compile(
    r"\b(?:this|that|the)\s+(?:pass|one)(?:\s+(?:now|also|then|still|already))?\s*$",
    re.IGNORECASE,
)

SENTENCE_END = re.compile(r"(?<=[.;])\s")


def sentence_around(flat: str, start: int, end: int) -> tuple[int, int]:
    left = 0
    for m in SENTENCE_END.finditer(flat, 0, start):
        left = m.end()
    right = len(flat)
    m = SENTENCE_END.search(flat, end)
    if m:
        right = m.start() + 1
    return left, right


@dataclass
class Site:
    path: str
    line: int
    layer: str
    text: str
    subject: str | None
    subject_evidence: str
    subject_source: str  # item | call-site | file | prose | none
    scope: str  # "projections" | "chain"
    claimed_count: int | None
    reading: str  # ABSOLUTE | ABSOLUTE-BY-CONSEQUENCE | RELATIVE | BARE
    verdict: str  # OK | CONTRADICTED | UNATTRIBUTED
    why: str


def classify(chain: Chain, alias_pairs: list[tuple[str, str]], path: str, text: str) -> list[Site]:
    flat, line_of = flatten(text)
    layer = layer_of(path)
    file_default, default_ev = file_subject(chain, path)
    sites: list[Site] = []
    for m in IDIOM.finditer(flat):
        s, e = sentence_around(flat, m.start(), m.end())
        sentence = flat[s:e].strip()
        low = sentence.lower()
        before = flat[s : m.start()].lower()

        # ---- scope: does the sentence name the set it claims to be last of? ----
        scope = "chain"
        claimed: int | None = None
        after = flat[m.end() : min(len(flat), m.end() + 90)].lower()
        cm = re.search(r"^\s*(?:\*\*)?\s*of\s+(?:the\s+)?(\w+)", after)
        if cm:
            word = cm.group(1)
            if word in CARDINAL_WORDS:
                claimed = CARDINAL_WORDS[word]
                scope = "projections"
            elif word.isdigit():
                claimed = int(word)
                scope = "projections"
            elif word == "all":
                scope = "chain"

        # ---- subject ----
        #
        # The NEAREST naming wins, not the longest alias: a sentence that says
        # "the two `generate` surfaces … this pass runs last" must attribute to
        # whatever it named last, and a long alias further up the paragraph must
        # not outrank a short one beside the idiom. Ties go to the longer alias.
        # The window reaches THROUGH the idiom, because the idiom's own verb is
        # what makes a bare pass name a subject: "nested runs last" names its
        # subject only if `runs` is inside the window.
        window = flat[max(0, m.start() - ATTRIBUTION_WINDOW) : m.end()]
        best: tuple[int, int, str, str] | None = None
        for alias, mod in alias_pairs:
            if alias in NUMBER_WORDS:
                # "the tenth pass" names a subject; a loose "second" is just English.
                pat = re.compile(rf"\b{re.escape(alias)}\s+(?:pass|projection|surface)\b")
            elif "_" not in alias and "-" not in alias:
                pat = re.compile(rf"\b{re.escape(alias)}\s+(?:pass\b|runs?\b)")
            else:
                pat = re.compile(rf"(?<![\w-]){re.escape(alias)}(?![\w-])")
            for h in pat.finditer(window):
                key = (h.end(), len(alias), mod, h.group(0))
                if best is None or key[:2] > best[:2]:
                    best = key
        # SUBJECT POSITION BEATS THE FILE; AN INCIDENTAL MENTION DOES NOT.
        # A declaration outranks a name mentioned *somewhere* in its own doc
        # comment, but not a name standing in the sentence's subject slot: a
        # comment in `mux_if_emit.rs` that says "the nested_generate_loop pass
        # runs last" is about `nested_generate_loop`, and attributing it to the
        # file would report a true sentence as a defect. Adjacency is the test —
        # nothing between the name and the idiom but an optional "pass".
        # (Found by `control_pass_order_claims.sh` rows C1/C2, which could not
        # be written at all until this rule existed.)
        adjacent = False
        if best is not None:
            gap = window[best[0] : len(window) - (m.end() - m.start())]
            adjacent = re.fullmatch(r"\s*(?:pass|projection|surface)?\s*", gap) is not None

        # `this pass` / `that one` is ANAPHORIC — its referent is the entry being
        # documented, not the nearest pass name in the clause. Trusting a nearby name
        # there is what turns the tenth surface's own (correct) sentences into false
        # positives, because the name beside them is always the sibling it excludes.
        # Structural attribution still applies; prose does not.
        if ANAPHOR.search(before):
            best = None
        # A declaration outranks a name MENTIONED in its own doc comment: every
        # `(after `mux_if`)` in this corpus names the PREDECESSOR, and reading it as
        # the subject inverts the very fact being checked.
        if best is not None and adjacent:
            subject, evidence, source = best[2], best[3], "prose-subject"
        elif file_default is not None:
            subject, evidence, source = file_default, default_ev, "file"
        elif best is not None:
            subject, evidence, source = best[2], best[3], "prose"
        else:
            subject, evidence, source = None, "", "none"

        # ---- implicit scope: the family the subject belongs to ----
        #
        # An unqualified `runs last` in this corpus is always a sentence about the
        # emit-projection chain's mutual exclusion, so the set it claims to end is
        # the PROJECTIONS when the subject is one of them. `case_qualifier` is the
        # counter-case the corpus names explicitly — *"Not a tenth projection: a
        # qualifier decorates the statement the emitter writes anyway"* — and its
        # sentences claim last-ness of the whole chain, which is true.
        if scope == "chain" and subject in chain.projection_names:
            scope = "projections"

        # ---- reading ----
        if claimed is not None:
            reading = "ABSOLUTE"
        elif any(u in low for u in UNIVERSAL_CONSEQUENCE):
            reading = "ABSOLUTE-BY-CONSEQUENCE"
        elif re.search(r"after\s+[`\w]", low[low.find("last") :][:80]):
            reading = "RELATIVE"
        else:
            reading = "BARE"

        # ---- verdict ----
        if subject is None:
            verdict, why = "UNATTRIBUTED", "no pass name in the sentence and no file default"
        else:
            verdict, why = verdict_for(chain, subject, scope, claimed)

        sites.append(
            Site(
                path=path,
                line=line_of[m.start()] if m.start() < len(line_of) else 0,
                layer=layer,
                text=sentence[:300],
                subject=subject,
                subject_evidence=evidence,
                subject_source=source,
                scope=scope,
                claimed_count=claimed,
                reading=reading,
                verdict=verdict,
                why=why,
            )
        )
    return sites


def position(names: list[str], name: str) -> str:
    try:
        i = names.index(name)
    except ValueError:
        return "outside the chain"
    return ORDINAL_WORDS[i] if i < len(ORDINAL_WORDS) else f"#{i + 1}"


def file_subject(chain: Chain, path: str) -> tuple[str | None, str]:
    """The pass a file is *about*, when its sentences say only ``this pass``."""
    stem = Path(path).stem
    for p in chain.passes:
        if stem == p.module:
            return p.module, f"file {path}"
    return None, ""


ITEM_RE = re.compile(
    r"^(?:pub(?:\([^)]*\))?\s+)?(?:const |static |fn |struct |enum |)?(\w+)\s*[:(<]"
)


def item_subjects(chain: Chain, text: str) -> dict[int, str]:
    """Doc-comment line → the pass the documented ITEM is about.

    A ``///`` block is attached to the declaration below it, so
    ``pub casez_mux_if_gates: …`` settles what *"the pass"* means in its own doc
    comment without the sentence having to name it. The mapping is by longest
    alias PREFIX of the item name (``mux_if_gates`` → ``mux_if_emit``), and the
    aliases come from the derived chain, so a new pass is covered on arrival.
    """
    prefixes = sorted(
        {(a, m) for a, m in aliases_for(chain) if "_" in a or a in {"tail"}},
        key=lambda t: -len(t[0]),
    )
    out: dict[int, str] = {}
    pending: list[int] = []
    for lineno, line in enumerate(text.splitlines(), start=1):
        stripped = line.strip()
        if stripped.startswith("///"):
            pending.append(lineno)
            continue
        if stripped.startswith("#[") or not stripped:
            continue
        m = ITEM_RE.match(stripped.removeprefix("pub ").strip()) or ITEM_RE.match(stripped)
        if m and pending:
            name = m.group(1)
            for alias, mod in prefixes:
                if re.search(rf"(?:^|_){re.escape(alias)}s?(?:_|$)", name):
                    for ln in pending:
                        out[ln] = mod
                    break
        pending = []
    return out


# --------------------------------------------------------------------------- #
# Report
# --------------------------------------------------------------------------- #


def run_census(chain: Chain, files: list[str]) -> list[Site]:
    alias_pairs = aliases_for(chain)
    sites: list[Site] = []
    for path in files:
        p = ROOT / path
        try:
            text = p.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError):
            continue
        # NO RAW PRE-FILTER. `if IDIOM.search(text): ...` looks like a free
        # optimisation and is the instrument's own blindness reintroduced: a
        # claim whose verb ends one comment line and whose `**last**` begins the
        # next has no raw match, so the file would be SKIPPED ENTIRELY — the
        # exact `-2.3a` defect this census was written to avoid, one layer up
        # from where it was fixed. Found by `control_pass_order_claims.sh` row
        # B3, which could not make the check fire on a mutation that had landed.
        found = classify(chain, alias_pairs, path, text)
        if path.endswith(".rs") and path != GEN:
            field_map = item_subjects(chain, text)
            for site in found:
                if site.line in field_map:
                    changed = site.subject != field_map[site.line]
                    site.subject = field_map[site.line]
                    site.subject_evidence = f"doc comment on a {field_map[site.line]} item"
                    site.subject_source = "item"
                    if changed:
                        rescope(chain, site)
        if path == GEN:
            call_map = call_site_subjects(text)
            for site in found:
                target = next(
                    (m for ln, m in call_map if ln >= site.line), None
                )
                if target and site.subject != target:
                    site.subject = target
                    site.subject_evidence = f"call site at {GEN}"
                    site.subject_source = "call-site"
                    rescope(chain, site)
        sites.extend(found)
    return sites


def rescope(chain: Chain, site: Site) -> None:
    """Re-run the scope inference and the verdict after a subject correction."""
    if site.claimed_count is None:
        site.scope = "projections" if site.subject in chain.projection_names else "chain"
    site.verdict, site.why = verdict_for(
        chain, site.subject, site.scope, site.claimed_count
    )


def call_site_subjects(text: str) -> list[tuple[int, str]]:
    """``(line, pass)`` for every annotate call in ``src/gen/mod.rs``.

    A ``// Runs LAST …`` comment there names no pass because the call two lines
    below it does. Attributing to the NEXT call is the file's own convention: each
    guarded block is preceded by the comment that documents it.
    """
    out: list[tuple[int, str]] = []
    for lineno, line in enumerate(text.splitlines(), start=1):
        m = CALL_RE.search(line)
        if m:
            out.append((lineno, m.group(1)))
    return out


def verdict_for(
    chain: Chain, subject: str, scope: str, claimed: int | None
) -> tuple[str, str]:
    """Is the subject the last member of the scope its own sentence names?"""
    if scope == "projections":
        expected, names, size = (
            chain.last_projection,
            chain.projection_names,
            len(chain.projections),
        )
        what = f"the {size} projections"
    else:
        expected, names, size = chain.last_pass, chain.names, len(chain.passes)
        what = f"the {size}-pass chain"
    if subject != expected:
        return (
            "CONTRADICTED",
            f"claims last of {what}; {subject} runs {position(names, subject)} "
            f"and {expected} runs after it",
        )
    if claimed is not None and claimed != size:
        return (
            "CONTRADICTED",
            f"names {claimed} projections where the chain derives {size}",
        )
    return "OK", f"{subject} is last of {what}"


def report(chain: Chain, sites: list[Site]) -> None:
    print("PASS CHAIN, derived from src/gen/mod.rs (shared passes, both lanes agree)")
    for i, p in enumerate(chain.passes, start=1):
        tag = "projection" if p in chain.projections else "not a projection"
        print(f"  {i:2}. {p.module:26} {'/'.join(p.guards) or '-':34} {tag}")
    print(
        f"\n  {len(chain.projections)} projections; last projection = "
        f"{chain.last_projection}; last pass overall = {chain.last_pass}"
    )
    print(f"  emit-surface knobs, derived: {len(chain.knobs)}")
    for lane, only in sorted(chain.lane_only.items()):
        print(f"  lane-only in {lane}: {', '.join(only)} (outside the shared order)")

    layers = sorted({s.layer for s in sites})
    print(f"\nSITES: {len(sites)} across {len({s.path for s in sites})} files")
    print(f"{'layer':10} {'total':>6} {'OK':>4} {'CONTRADICTED':>13} {'UNATTRIBUTED':>13}  repairable")
    for layer in layers:
        ls = [s for s in sites if s.layer == layer]
        print(
            f"{layer:10} {len(ls):6} {sum(s.verdict == 'OK' for s in ls):4} "
            f"{sum(s.verdict == 'CONTRADICTED' for s in ls):13} "
            f"{sum(s.verdict == 'UNATTRIBUTED' for s in ls):13}  "
            f"{'yes' if layer in REPAIRABLE_LAYERS else 'no (layer contract)'}"
        )

    for verdict in ("CONTRADICTED", "UNATTRIBUTED"):
        rows = [s for s in sites if s.verdict == verdict]
        if not rows:
            continue
        print(f"\n{verdict} ({len(rows)})")
        for s in sorted(rows, key=lambda s: (s.layer, s.path, s.line)):
            mark = "*" if s.layer in REPAIRABLE_LAYERS else " "
            print(f" {mark} {s.path}:{s.line}  [{s.layer}/{s.reading}]")
            gated = "gated" if s.subject_source in STRUCTURAL_SOURCES else "report-only"
            print(f"     subject: {s.subject or '?'}  (via {s.subject_source}: {s.subject_evidence or 'nothing'}, {gated})")
            print(f"     {s.why}")
            print(f"     > {s.text[:220]}")


# --------------------------------------------------------------------------- #
# --counts — the CARDINALITY sibling of the ordering class
# --------------------------------------------------------------------------- #
#
# `STRUCTURED-EMISSION-EXPANSION-2.4b`. The same append that falsifies a
# POSITIONAL claim falsifies a CARDINAL one: "the four emit-projections are
# mutually exclusive on a gate" was true at four surfaces and there are now ten.
# `-2.3` closed this class for sentences carrying the phrase `non-version-gated`;
# this mode is the same question asked of the phrasings that key did not reach.
#
# IT SHARES THE FLATTENER DELIBERATELY. `-2.3a` measured that a line-keyed census
# misses claims split across a comment break, and this class does it too:
# `src/config.rs`'s "the five / other per-gate projections" is invisible to
# `git grep` and was found only because this mode reads the flattened file.
#
# TWO DENOMINATORS, BOTH DERIVED, AND THEY ARE NOT THE SAME SET even though they
# are currently the same NUMBER — which is exactly why they are computed rather
# than assumed. `emit-projections` / `emit-surfaces` means all of them (the
# `structured_emission` group, 10). `per-gate projections` excludes the
# per-SLICE one, `soft_union` (9). A sentence saying "the N OTHER per-gate
# projections" subtracts its own subject (8).

COUNT_NOUN = (
    r"(?:emit[-\s]projections?|emit[-\s]surfaces?"
    r"|per-gate\s+projections?|per-cone\s+projections?|emit-projection\s+surfaces?)"
)
# "a gate is projected by at most ONE emit-surface" is a quantifier, not a census
# of the set — and "the TWO emit-projections are mutually exclusive" is a pairwise
# statement about a named pair, true forever. Both would otherwise be reported as
# claiming the set has one or two members. This is `-2.3`'s discriminator made
# mechanical: a site is stale when its number is false under EVERY reading, and
# left when it is true under the reading its own sentence names.
QUANTIFIER_LEAD = re.compile(
    r"(?:at\s+(?:most|least)|exactly|only|by\s+one|either)\s+$", re.IGNORECASE
)

COUNT_CLAIM = re.compile(
    rf"\b(?:the\s+)?(?P<num>{'|'.join(CARDINAL_WORDS)}|\d+)\s+"
    rf"(?P<qual>(?:other\s+|non-version-gated\s+|remaining\s+)*)"
    rf"(?P<noun>{COUNT_NOUN})",
    re.IGNORECASE,
)

# A sentence that lists the surfaces it counts is a different repair from one
# that only names a number: the list is stale too, so correcting the numeral
# alone leaves the sentence wrong. Three or more backticked knob/pass names in
# the same sentence is the signal.
ENUMERATES_MIN = 3


@dataclass
class CountSite:
    path: str
    line: int
    layer: str
    text: str
    claimed: int
    noun: str
    qualifier: str
    denominator: str
    expected: int
    enumerates: int
    verdict: str  # AGREES | STALE | STALE-AND-ENUMERATES


def count_sites(chain: Chain, path: str, text: str) -> list[CountSite]:
    flat, line_of = flatten(text)
    layer = layer_of(path)
    per_gate = [p for p in chain.projections if p.guards[0].endswith("_emit_prob")]
    # Every pass name, not only the projections: a sentence that lists
    # `case_qualifier` beside the surfaces is still enumerating the set.
    knob_names = (
        {g for p in chain.passes for g in p.guards}
        | {p.module for p in chain.passes}
        | {p.module.removesuffix("_emit") for p in chain.passes}
    )
    out: list[CountSite] = []
    for m in COUNT_CLAIM.finditer(flat):
        num = m.group("num").lower()
        claimed = CARDINAL_WORDS.get(num, None)
        if claimed is None:
            claimed = int(num) if num.isdigit() else None
        if claimed is None:
            continue
        qual = " ".join(m.group("qual").lower().split())
        noun = m.group("noun").lower()

        if QUANTIFIER_LEAD.search(flat[max(0, m.start() - 24) : m.start()]):
            continue
        if claimed <= 2:
            # A pairwise "the two emit-projections are mutually exclusive" names
            # the pair it is about; it never claimed to be the whole set.
            continue

        if "per-gate" in noun or "per-cone" in noun or "non-version-gated" in qual:
            denominator, expected = "per-gate projections", len(per_gate)
        else:
            denominator, expected = "structured-emission surfaces", len(chain.projections)
        if "other" in qual or "remaining" in qual:
            expected -= 1
            denominator += " minus the subject"

        s, e = sentence_around(flat, m.start(), m.end())
        sentence = flat[s:e].strip()
        listed = sum(1 for n in knob_names if f"`{n}`" in sentence)

        if claimed == expected:
            verdict = "AGREES"
        elif listed >= ENUMERATES_MIN:
            verdict = "STALE-AND-ENUMERATES"
        else:
            verdict = "STALE"

        out.append(
            CountSite(
                path=path,
                line=line_of[m.start()] if m.start() < len(line_of) else 0,
                layer=layer,
                text=sentence[:260],
                claimed=claimed,
                noun=noun,
                qualifier=qual,
                denominator=denominator,
                expected=expected,
                enumerates=listed,
                verdict=verdict,
            )
        )
    return out


def run_count_census(chain: Chain, files: list[str]) -> list[CountSite]:
    out: list[CountSite] = []
    for path in files:
        try:
            text = (ROOT / path).read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError):
            continue
        out.extend(count_sites(chain, path, text))
    return out


def report_counts(chain: Chain, sites: list[CountSite]) -> None:
    per_gate = [p for p in chain.projections if p.guards[0].endswith("_emit_prob")]
    print("DERIVED DENOMINATORS, from src/gen/mod.rs joined with the binary's knob set")
    print(f"  structured-emission surfaces : {len(chain.projections)}")
    print(f"  per-gate projections         : {len(per_gate)}  (all but {chain.projections[0].guards[0]})")
    print(f"\nCOUNT CLAIMS: {len(sites)} across {len({s.path for s in sites})} files")
    print(f"{'layer':10} {'total':>6} {'AGREES':>7} {'STALE':>6} {'+ENUM':>6}  repairable")
    for layer in sorted({s.layer for s in sites}):
        ls = [s for s in sites if s.layer == layer]
        print(
            f"{layer:10} {len(ls):6} {sum(s.verdict == 'AGREES' for s in ls):7} "
            f"{sum(s.verdict == 'STALE' for s in ls):6} "
            f"{sum(s.verdict == 'STALE-AND-ENUMERATES' for s in ls):6}  "
            f"{'yes' if layer in REPAIRABLE_LAYERS else 'no (layer contract)'}"
        )
    stale = [s for s in sites if s.verdict != "AGREES"]
    if stale:
        print(f"\nSTALE ({len(stale)})")
        for s in sorted(stale, key=lambda s: (s.layer, s.path, s.line)):
            mark = "*" if s.layer in REPAIRABLE_LAYERS else " "
            print(f" {mark} {s.path}:{s.line}  [{s.layer}/{s.verdict}]")
            print(
                f"     says {s.claimed}, derives {s.expected} ({s.denominator});"
                f" lists {s.enumerates} name(s)"
            )
            print(f"     > {s.text[:200]}")


# --------------------------------------------------------------------------- #
# Self-test — the floors, on constructed fixtures (0047 rung R1)
# --------------------------------------------------------------------------- #

FIXTURE_GEN = """
impl X {
    fn generate_module(&mut self) {
        if self.cfg.alpha_emit_prob > 0.0 {
            crate::ir::alpha_emit::annotate_alpha_gates(&mut m);
        }
        if self.cfg.beta_emit_prob > 0.0 {
            crate::ir::beta_emit::annotate_beta_gates(&mut m);
        }
        if self.cfg.q_a > 0.0 || self.cfg.q_b > 0.0 {
            crate::ir::tail::annotate_tail(&mut m);
        }
    }
    fn generate_design(&mut self) {
        if self.cfg.alpha_emit_prob > 0.0 {
            crate::ir::alpha_emit::annotate_alpha_gates(module);
        }
        if self.cfg.beta_emit_prob > 0.0 {
            crate::ir::beta_emit::annotate_beta_gates(module);
        }
        if self.cfg.q_a > 0.0 || self.cfg.q_b > 0.0 {
            crate::ir::tail::annotate_tail(module);
        }
    }
}
"""

FIXTURE_KNOBS = ["alpha_emit_prob", "beta_emit_prob"]


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(name: str, ok: bool, detail: str = "") -> None:
        rows.append((name, ok, detail))

    chain = build_chain(knobs=FIXTURE_KNOBS, gen_src=FIXTURE_GEN)
    aliases = aliases_for(chain)

    row(
        "S1 chain derived in call order",
        chain.names == ["alpha_emit", "beta_emit", "tail"],
        str(chain.names),
    )
    row(
        "S2 the multi-guard pass is not a projection",
        chain.projection_names == ["alpha_emit", "beta_emit"],
        str(chain.projection_names),
    )
    row(
        "S3 last projection and last pass are different facts",
        chain.last_projection == "beta_emit" and chain.last_pass == "tail",
        f"{chain.last_projection}/{chain.last_pass}",
    )

    def one(text: str, path: str = "src/ir/alpha_emit.rs"):
        got = classify(chain, aliases, path, text)
        return got[0] if got else None

    s = one("/// the alpha pass runs last and excludes their marks.")
    row("S4 a non-last pass claiming bare last-ness is CONTRADICTED",
        s is not None and s.verdict == "CONTRADICTED" and s.subject == "alpha_emit",
        f"{s.verdict}/{s.subject}" if s else "no site")

    s = one("/// the tail pass runs last, after everything.", "src/ir/tail.rs")
    row("S5 the real last pass is SILENT",
        s is not None and s.verdict == "OK" and s.subject == "tail",
        f"{s.verdict}/{s.subject}" if s else "no site")

    s = one("/// this pass runs **last** of the two projections.", "src/ir/beta_emit.rs")
    row("S6 the last PROJECTION is silent under an 'of the N' scope",
        s is not None and s.verdict == "OK" and s.scope == "projections",
        f"{s.verdict}/{s.scope}" if s else "no site")

    s = one("/// this pass runs **last** of the nine projections.", "src/ir/beta_emit.rs")
    row("S7 a wrong projection COUNT fires even on the right subject",
        s is not None and s.verdict == "CONTRADICTED" and s.claimed_count == 9,
        f"{s.verdict}/{s.claimed_count}" if s else "no site")

    s = one("/// this pass\n/// runs\n/// **last** and excludes their marks.")
    row("S8 a claim split across THREE comment lines is still one site",
        s is not None and s.verdict == "CONTRADICTED",
        f"{s.verdict}" if s else "no site (line-keyed regression)")

    s = one("/// This pass runs last (after `beta_emit`).", "src/ir/alpha_emit.rs")
    row("S9 the file's own pass beats a PREDECESSOR named in the sentence",
        s is not None and s.subject == "alpha_emit" and s.subject_source == "file",
        f"{s.subject} via {s.subject_source}" if s else "no site")

    s = one("// the beta pass runs last here.", "src/emit/sv.rs")
    row("S9a prose still attributes where no declaration does",
        s is not None and s.subject == "beta_emit"
        and s.subject_source.startswith("prose"),
        f"{s.subject} via {s.subject_source}" if s else "no site")

    s = one("/// The beta pass runs last.", "src/ir/alpha_emit.rs")
    row("S9e a name in SUBJECT POSITION beats the file it sits in",
        s is not None and s.subject == "beta_emit"
        and s.subject_source == "prose-subject",
        f"{s.subject} via {s.subject_source}" if s else "no site")

    s = one("/// Mirrors beta_emit. Runs last.", "src/ir/alpha_emit.rs")
    row("S9f an INCIDENTAL mention does not — the file still wins",
        s is not None and s.subject == "alpha_emit" and s.subject_source == "file",
        f"{s.subject} via {s.subject_source}" if s else "no site")

    s = one("- `beta_emit` claimed it already, so this pass runs last.", "docs/x.md")
    row("S9c an ANAPHORIC subject refuses prose attribution rather than guessing",
        s is not None and s.subject_source == "none",
        f"{s.subject}/{s.subject_source}" if s else "no site")

    s = one("/// `beta_emit` claimed it already, so this pass runs last.", "src/ir/alpha_emit.rs")
    row("S9d an anaphor still takes the STRUCTURAL subject",
        s is not None and s.subject == "alpha_emit" and s.subject_source == "file",
        f"{s.subject}/{s.subject_source}" if s else "no site")

    s = one("// the second time we looked, the pass runs last.", "src/emit/sv.rs")
    row("S9b a bare ordinal WORD is not a subject (only `<ordinal> pass` is)",
        s is not None and s.subject_source == "none" and s.verdict == "UNATTRIBUTED",
        f"{s.subject}/{s.subject_source}" if s else "no site")

    got = classify(chain, aliases, "docs/x.md", "the pass runs last here.")
    row("S10 an un-attributable site is reported, never silently dropped",
        len(got) == 1 and got[0].verdict == "UNATTRIBUTED",
        got[0].verdict if got else "no site")

    got = classify(chain, aliases, "src/ir/alpha_emit.rs", "/// alpha is fine.")
    row("S11 a file with no idiom yields no site (no phantom denominator)",
        got == [], str(len(got)))

    split = "/// The chain is fixed; this pass runs\n/// **last** and excludes their marks."
    row("S8a a file whose ONLY claim spans a comment break is not skipped",
        len(classify(chain, aliases, "src/ir/alpha_emit.rs", split)) == 1
        and IDIOM.search(split) is None,
        f"sites={len(classify(chain, aliases, 'src/ir/alpha_emit.rs', split))} "
        f"raw-match={IDIOM.search(split) is not None}")

    row("S11a scripts/ is TOOLING, so the census cannot gate its own source",
        layer_of("scripts/pass_order_census.py") == "tooling"
        and "tooling" not in REPAIRABLE_LAYERS,
        layer_of("scripts/pass_order_census.py"))

    row("S11b the layers a repair may touch are exactly source/book/live",
        REPAIRABLE_LAYERS == {"source", "book", "live"}
        and {layer_of("src/x.rs"), layer_of("book/src/x.md"), layer_of("USER_GUIDE.md")}
        == REPAIRABLE_LAYERS,
        str(sorted(REPAIRABLE_LAYERS)))

    swapped = FIXTURE_GEN.replace(
        """        if self.cfg.alpha_emit_prob > 0.0 {
            crate::ir::alpha_emit::annotate_alpha_gates(module);
        }
        if self.cfg.beta_emit_prob > 0.0 {
            crate::ir::beta_emit::annotate_beta_gates(module);
        }""",
        """        if self.cfg.beta_emit_prob > 0.0 {
            crate::ir::beta_emit::annotate_beta_gates(module);
        }
        if self.cfg.alpha_emit_prob > 0.0 {
            crate::ir::alpha_emit::annotate_alpha_gates(module);
        }""",
    )
    row("S12 the fixture's lane swap actually landed (the mutation is not a no-op)",
        swapped != FIXTURE_GEN)
    try:
        build_chain(knobs=FIXTURE_KNOBS, gen_src=swapped)
        row("S13 lanes that disagree on a SHARED pass REFUSE (exit 2)", False, "no refusal")
    except SystemExit as exc:
        row("S13 lanes that disagree on a SHARED pass REFUSE (exit 2)",
            exc.code == 2, f"exit {exc.code}")

    s = one("/// this pass runs **last** and excludes their marks.", "src/ir/beta_emit.rs")
    row("S16 a BARE claim by the last PROJECTION is silent (implicit scope)",
        s is not None and s.verdict == "OK" and s.scope == "projections",
        f"{s.verdict}/{s.scope}" if s else "no site")

    s = one("/// the alpha pass runs last of the two projections.")
    row("S17 the implicit scope does not forgive an EXPLICIT wrong subject",
        s is not None and s.verdict == "CONTRADICTED" and s.subject == "alpha_emit",
        f"{s.verdict}/{s.subject}" if s else "no site")

    lane_only_src = FIXTURE_GEN.replace(
        "    fn generate_design(&mut self) {",
        "    fn generate_design(&mut self) {\n"
        "        if self.cfg.width_parameterization_prob > 0.0 {\n"
        "            crate::ir::param::annotate_parameterized(module);\n"
        "        }",
    )
    row("S14 the lane-only insertion actually landed", lane_only_src != FIXTURE_GEN)
    lo = build_chain(knobs=FIXTURE_KNOBS, gen_src=lane_only_src)
    row("S15 a pass only ONE lane runs is reported, not a refusal",
        lo.names == ["alpha_emit", "beta_emit", "tail"]
        and lo.lane_only.get("generate_design") == ["param"],
        f"{lo.names} lane_only={lo.lane_only}")

    # ---- --counts floors, on the same constructed chain ----
    def cnt(text: str, path: str = "src/ir/alpha_emit.rs"):
        return count_sites(chain, path, text)

    got = cnt("/// The two emit-projections are mutually exclusive on a gate.")
    row("S20 a PAIRWISE 'the two …' is not a census of the set",
        got == [], f"sites={len(got)}")

    got = cnt("/// A gate is projected by at most one emit-surface.")
    row("S21 a QUANTIFIER ('at most one') is not a count",
        got == [], f"sites={len(got)}")

    got = cnt("/// The four emit-projections are mutually exclusive.")
    row("S22 a stale set count fires, against the DERIVED denominator",
        len(got) == 1 and got[0].verdict == "STALE" and got[0].expected == 2,
        f"{got[0].verdict}/{got[0].expected}" if got else "no site")

    got = cnt("/// The two emit-surfaces are mutually exclusive; there are two.")
    row("S23 ... and a CORRECT count is silent",
        len(got) == 0 or all(g.verdict == "AGREES" for g in got),
        str([g.verdict for g in got]))

    got = cnt("/// Exclusive with the four other per-gate projections.")
    row("S24 'N OTHER per-gate' subtracts the subject from the per-gate set",
        len(got) == 1 and got[0].expected == 1
        and got[0].denominator.endswith("minus the subject"),
        f"{got[0].expected}/{got[0].denominator}" if got else "no site")

    got = cnt("/// The four emit-projections (`alpha_emit` / `beta_emit` / `tail`) are exclusive.")
    row("S25 a stale count that also LISTS is a different repair",
        len(got) == 1 and got[0].verdict == "STALE-AND-ENUMERATES",
        got[0].verdict if got else "no site")

    row("S26 a generated projection is repaired at its SOURCE, not in place",
        layer_of("KNOWLEDGE_MAP-shards/x.md") == "generated"
        and "generated" not in REPAIRABLE_LAYERS,
        layer_of("KNOWLEDGE_MAP-shards/x.md"))

    ok = True
    for name, passed, detail in rows:
        print(f"  {'PASS' if passed else 'FAIL'}  {name}" + (f"   [{detail}]" if detail else ""))
        ok = ok and passed
    print(f"\nself-test: {sum(p for _, p, _ in rows)}/{len(rows)} rows PASS")
    return 0 if ok else 2


# --------------------------------------------------------------------------- #


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--json", action="store_true", help="machine-readable partition")
    ap.add_argument(
        "--check",
        action="store_true",
        help="exit 1 on a CONTRADICTED site in a repairable layer",
    )
    ap.add_argument(
        "--counts",
        action="store_true",
        help="the CARDINALITY sibling: every published count of the emit-surface set",
    )
    ap.add_argument("--self-test", action="store_true", help="run the instrument floors")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    chain = build_chain()

    if args.counts:
        csites = run_count_census(chain, tracked_files())
        if args.json:
            print(json.dumps({"denominators": {
                "surfaces": len(chain.projections),
                "per_gate": len([p for p in chain.projections
                                 if p.guards[0].endswith("_emit_prob")]),
            }, "sites": [vars(s) for s in csites]}, indent=2))
        else:
            report_counts(chain, csites)
        return 0

    sites = run_census(chain, tracked_files())

    if args.json:
        print(
            json.dumps(
                {
                    "chain": [
                        {"module": p.module, "guards": p.guards, "line": p.line}
                        for p in chain.passes
                    ],
                    "projections": chain.projection_names,
                    "last_pass": chain.last_pass,
                    "last_projection": chain.last_projection,
                    "knobs": chain.knobs,
                    "sites": [vars(s) for s in sites],
                },
                indent=2,
            )
        )
    elif not args.check:
        report(chain, sites)

    bad = [
        s
        for s in sites
        if s.verdict == "CONTRADICTED"
        and s.layer in REPAIRABLE_LAYERS
        and s.subject_source in STRUCTURAL_SOURCES
    ]
    if args.check:
        if bad:
            print(
                f"pass_order_census: {len(bad)} site(s) claim last-ness for a pass "
                f"that is not last in the order src/gen/mod.rs runs:",
                file=sys.stderr,
            )
            for s in bad:
                print(f"  {s.path}:{s.line} — {s.why}", file=sys.stderr)
            print(
                "\nRepair by stating the relative claim the sentence needs "
                "(\"runs after X\"), never by promoting it to the absolute reading.",
                file=sys.stderr,
            )
            return 1
        print(
            f"pass_order_census: OK — {len(sites)} `runs last` site(s); every "
            f"repairable one agrees with the derived order "
            f"(last projection {chain.last_projection}, last pass {chain.last_pass})"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
