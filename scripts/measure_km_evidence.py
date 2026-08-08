#!/usr/bin/env python3
"""measure_km_evidence.py — the census behind UNGATED-PRACTICE-AUDIT.5.

WHAT IT MEASURES. `KNOWLEDGE-MAP` requires every fact card to carry at least one
of `evidence:` or `reverify:`. It asserts those fields are PRESENT. It never
asserts that an `evidence:` path exists, that the file it names says anything
about the card, or that a `reverify:` command covers more than one of the card's
claims. `.4` found a card in the field whose `evidence:` named a task file
containing neither incident it was cited for. This script measures the CLASS.

THREE LEGS, and the third is the interesting one:

  1. RESOLUTION — do the paths cited in `evidence:` exist? Unresolved paths are
     CLASSIFIED, never merely counted, because most of them are unresolvable BY
     DESIGN and another doctrine already owns them:
       BANK       an `anvil-<name>/…` gate corpus. Bulk and untracked on
                  purpose; `EVIDENCE-CITATIONS` classifies these.
       ARCHIVED   the `former_path` of a `docs/archive/` descriptor — retired,
                  and re-proved retrievable every commit by `ARCHIVE-RETRIEVAL`.
       RETIRED    the citation itself names a git locator for that exact path,
                  AND the locator RESOLVES. Added at `UNGATED-PRACTICE-AUDIT.8`.
       UNEXPLAINED  everything else. This is the only class that is a defect.
     Reporting a raw unresolved count would say "22 cards are broken" when 21 of
     them are compliant — the cry-wolf failure `DOCTRINE_ENFORCEMENT.md` §9 and
     `0033` test (2) both disqualify.

     RETIRED IS EARNED BY AN ORACLE, NOT BY THE WORD "RETIRED". The class is
     granted only when `git cat-file -e <ref>:<path>` succeeds, so a citation
     that merely ASSERTS its target was retired stays UNEXPLAINED and a
     mistyped locator stays UNEXPLAINED. Without that the class would be
     self-authorizing — the author writing their own exemption, which is the
     `0047` candidate-C shape this repository refuses everywhere else. Proved
     both ways by `scripts/control_km_evidence.sh` rows F/G/H, and the G row
     (a real-shaped locator that does not resolve) is the load-bearing one.

     ARCHIVED carries a REPORTED sub-count rather than a second class: how many
     of those citations name the descriptor that retains them. A reader
     following an ARCHIVED citation that says nothing reaches a missing file and
     is told nothing, which is `.5`'s founding failure mode — but the CLASS is
     still correct by design, so the shortfall is reported, not reclassified.
     Keeping BANK/ARCHIVED/UNEXPLAINED exactly as `0055` defined them is
     deliberate: that record's numbers must still reproduce.

  2. REVERIFY COVERAGE — cards resting on `evidence:` with no `reverify:` at all.
     THE DENOMINATOR IS 133, NOT 80. `0054` §(e) reported "22 of 80"; the Knowledge
     Map scans `docs/knowledge` AND `docs/decisions` (KM_SCAN_DIRS), so the fact
     set is 80 + 53. Both numbers are printed, because the smaller one is quoted
     in a landed record and a reader must be able to see it reproduce AND see what
     it excluded.

  3. SILENCE — does a card's cited evidence say anything about the card? This leg
     exists to be REFUTED, and it refutes itself: see the vacuity proof below.

THE VACUITY PROOF IS PART OF THE OUTPUT, NOT A FOOTNOTE. Leg 3 runs the cheap
lexical predicate a competent author writes first — "does any cited file contain
a distinctive word from the card's id?" — and then runs that same predicate
against the pre-`.4` state of the card KNOWN to have been wrong. It PASSES the
known defect (`gated`/`workflow` appear in the wrongly-cited file; `truncate`,
`git_message_brief`, `emptied` do not appear at all). A predicate that passes the
one case it was built for is measuring nothing, and printing that beside its 0
flags is what stops the 0 from reading as health.

EVERY LEG IS COUNT-FLOORED: an extractor that silently matches nothing must fail
loudly rather than confirm the claim.

NOT A REGISTERED DOCTRINE, deliberately — an instrument in `TOOLBOX.md` Part 1's
class, like `reverify_0054.sh` and `measure_pointer_staleness.sh`. Legs 1 and 2
report numbers that are EXPECTED to move as the repository grows, and leg 3's
verdict is that its own subject cannot be gated at all.

CONTRACT: exit 0 unless a floor trips (the extractor is broken) — a defect in the
measured set is reported, not raised as an exit status, because this measures
rather than gates. Deterministic; reads the repository, mutates nothing.
"""
import glob
import os
import re
import subprocess
import sys

ROOT = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
os.chdir(ROOT)

FIELD = re.compile(r"^(?P<key>[A-Za-z_][A-Za-z0-9_]*):(?P<rest>.*)$")
EXTS = "rs|md|sh|py|toml|json|yml|yaml|lock|snap"
PATHY = re.compile(r"(?<![\w./-])((?:[\w.*-]+/)+[\w.*-]+\.(?:" + EXTS + r")|[A-Z][\w.-]*\.md)")
BANK = re.compile(r"^anvil-[\w.-]+/")
# A git locator, as it is actually written in a citation: `git show <ref>:<path>`
# or `git cat-file -e <ref>:<path>`. The ref must be ADJACENT to the path, so a
# hash mentioned elsewhere in the same field cannot launder an unrelated citation.
LOCATOR = r"(?<![\w])([0-9a-f]{7,40}):%s(?![\w./-])"
STOP = {"a", "an", "the", "is", "it", "its", "of", "in", "on", "to", "and", "or", "not",
        "by", "for", "with", "that", "this", "at", "as", "be", "can", "do", "does"}

# The card `.4` proved wrong, and the commit that repaired it. Reconstructing the
# pre-repair state from git is decision 0047 rung R1: a `git show` baseline has no
# `match` step, so it cannot silently no-op the way a substitution can.
VACUITY_CARD = "docs/knowledge/gated-workflow-shell-gotchas.md"
VACUITY_FIXED_AT = "a079309"
VACUITY_MISCITED = "docs/tasks/COVERAGE-STEERED-GENERATION.md"
VACUITY_REAL_TERMS = ["truncate", "git_message_brief", "emptied"]

# Scan dirs and floors are env-overridable so a CONSTRUCTED FIXTURE can exercise
# the classifier (decision 0047 rung R1 — a fixture built from nothing has no
# `match` step that can silently no-op). The default mirrors the Knowledge Map
# check's own KM_SCAN_DIRS rather than declaring a second opinion about what a
# fact card is (`feedback_full_factorization`).
#
# THIS SEAM DOES NOT BYPASS THE EXTRACTION UNDER TEST — see
# [[test-seam-bypassing-the-extraction-under-test]]. What is under test is the
# path extraction and the BANK/ARCHIVED/UNEXPLAINED classification, and a fixture
# runs both in full; only the corpus and the floor constants move. The floor is
# exercised separately by pointing at an EMPTY fixture, which must exit 1.
SCAN_DIRS = os.environ.get("KM_SCAN_DIRS", "docs/knowledge docs/decisions").split()
FLOOR_CARDS = int(os.environ.get("KM_FLOOR_CARDS", "100"))
FLOOR_PATHS = int(os.environ.get("KM_FLOOR_PATHS", "300"))
RUN_VACUITY = os.environ.get("KM_VACUITY", "1") != "0"

fail = 0


def note(msg):
    global fail
    print(f"km-evidence: {msg}", file=sys.stderr)
    fail = 1


def front_matter(path):
    try:
        lines = open(path, encoding="utf-8").read().splitlines()
    except OSError:
        return None
    if not lines or lines[0].strip() != "---":
        return None
    out, i = [], 1
    while i < len(lines) and lines[i].strip() != "---":
        out.append(lines[i])
        i += 1
    return out


def field(fm, key):
    val, capturing = [], False
    for line in fm:
        m = FIELD.match(line)
        if m:
            if m.group("key") == key:
                capturing = True
                val.append(m.group("rest"))
                continue
            if capturing:
                break
            continue
        if capturing:
            val.append(line)
    return "\n".join(val).strip() if val else None


def cited_paths(evidence):
    out = []
    for tok in dict.fromkeys(PATHY.findall(evidence)):
        tok = tok.rstrip(".,;)")
        if "*" not in tok:
            out.append(tok)
    return out


# ---------------------------------------------------------------- the fact set
cards = []
for d in SCAN_DIRS:
    for f in sorted(glob.glob(d + "/*.md")):
        fm = front_matter(f)
        if fm and field(fm, "answers") is not None:
            cards.append((f, fm))

if len(cards) < FLOOR_CARDS:
    note(f"FLOOR: only {len(cards)} fact cards found (< {FLOOR_CARDS}) — the extractor is "
         "broken, not the claim")
    print("measure_km_evidence: EXIT 1")
    sys.exit(1)

kn = sum(1 for f, _ in cards if f.startswith("docs/knowledge/"))
print(f"km-evidence: fact set = {len(cards)} cards ({kn} in docs/knowledge, "
      f"{len(cards) - kn} in docs/decisions)")

# --------------------------------------------------- archive descriptor former_paths
archived = {}
for f in sorted(glob.glob("docs/archive/*.md")):
    for line in open(f, encoding="utf-8"):
        m = re.match(r"^\s*-\s*`former_path`:\s*`([^`]+)`", line)
        if m:
            archived[m.group(1)] = f
print(f"km-evidence: archive descriptors declare {len(archived)} former_path(s): "
      f"{sorted(archived) or '(none)'}")


def locator_resolves(evidence, path):
    """True iff the citation pairs `path` with a git locator that RESOLVES.

    This is the oracle behind the RETIRED class. `git cat-file -e` reads the
    object database, so a locator the author invented, mistyped, or copied from
    the wrong file fails here and the citation stays UNEXPLAINED.
    """
    for ref in dict.fromkeys(re.findall(LOCATOR % re.escape(path), evidence)):
        if subprocess.call(["git", "cat-file", "-e", f"{ref}:{path}"],
                           stdout=subprocess.DEVNULL,
                           stderr=subprocess.DEVNULL) == 0:
            return True
    return False


# ------------------------------------------------------------------ leg 1: resolution
n_paths = 0
buckets = {"BANK": [], "ARCHIVED": [], "RETIRED": [], "UNEXPLAINED": []}
cards_hit = set()
archived_self_describing = 0
for f, fm in cards:
    ev = field(fm, "evidence")
    if not ev:
        continue
    for p in cited_paths(ev):
        n_paths += 1
        if os.path.exists(p):
            continue
        if BANK.match(p):
            kind = "BANK"
        elif p in archived:
            kind = "ARCHIVED"
            if archived[p] in ev:
                archived_self_describing += 1
        elif locator_resolves(ev, p):
            kind = "RETIRED"
        else:
            kind = "UNEXPLAINED"
        buckets[kind].append((f, p))
        cards_hit.add(f)

if n_paths < FLOOR_PATHS:
    note(f"FLOOR: only {n_paths} literal paths extracted (< {FLOOR_PATHS}) — the path "
         "regex matched almost nothing")

total_unres = sum(len(v) for v in buckets.values())
print()
print(f"km-evidence: LEG 1 — {n_paths} literal paths cited; {total_unres} unresolved "
      f"across {len(cards_hit)} cards")
for kind in ("BANK", "ARCHIVED", "RETIRED", "UNEXPLAINED"):
    print(f"km-evidence:   {kind:<12} {len(buckets[kind]):>3}")
print("km-evidence:   BANK and ARCHIVED are unresolvable BY DESIGN — owned by "
      "EVIDENCE-CITATIONS and ARCHIVE-RETRIEVAL respectively.")
print(f"km-evidence:   ARCHIVED self-describing (the citation names its descriptor): "
      f"{archived_self_describing} of {len(buckets['ARCHIVED'])} — reported, not "
      "reclassified; the class is correct either way, the READER is not:")
for f, p in buckets["ARCHIVED"]:
    print(f"km-evidence:       {f}  ->  {p}")
print("km-evidence:   RETIRED cites a git locator for that exact path and the locator "
      "RESOLVES (git cat-file -e) — the word alone earns nothing:")
for f, p in buckets["RETIRED"]:
    print(f"km-evidence:       {f}  ->  {p}")
print("km-evidence:   UNEXPLAINED is the only defect class:")
for f, p in buckets["UNEXPLAINED"]:
    print(f"km-evidence:       {f}  ->  {p}")

# ----------------------------------------------------------- leg 2: reverify coverage
ev_only = [f for f, fm in cards if field(fm, "evidence") and not field(fm, "reverify")]
ev_only_kn = [f for f in ev_only if f.startswith("docs/knowledge/")]
kn_with_ev = sum(1 for f, fm in cards
                 if f.startswith("docs/knowledge/") and field(fm, "evidence"))
print()
print(f"km-evidence: LEG 2 — cards with evidence: and NO reverify: "
      f"{len(ev_only)} of {len(cards)} ({100.0 * len(ev_only) / len(cards):.1f} %)")
print(f"km-evidence:   restricted to docs/knowledge (0054 §(e)'s universe): "
      f"{len(ev_only_kn)} of {kn}  [it reported 22 of 80]")
print("km-evidence:   0054 §(e) scanned docs/knowledge only; the Knowledge Map's own "
      "KM_SCAN_DIRS is 'docs/knowledge docs/decisions', so the fact set is larger than "
      "the number that record called 'the fact set'.")
# The floor guards the FIELD PARSER, so it must be a property of the parser and not
# of the default corpus. It read "0 docs/knowledge cards carry evidence:" until the
# control exercised a fixture that legitimately has none, and it cried wolf — the
# floor was asserting the shape of the real repository rather than that the parser
# works. Corrected to: some card in whatever was scanned carries evidence:.
cards_with_ev = sum(1 for _, fm in cards if field(fm, "evidence"))
if cards_with_ev == 0:
    note("FLOOR: 0 scanned cards carry evidence: — the field parser is broken")

# --------------------------------------------------------------- leg 3: silence + vacuity
flagged, scored = [], 0
for f, fm in cards:
    ev = field(fm, "evidence")
    cid = field(fm, "id") or os.path.basename(f)[:-3]
    if not ev:
        continue
    terms = [w for w in re.split(r"[^a-z0-9]+", cid.lower()) if len(w) > 3 and w not in STOP]
    paths = [p for p in cited_paths(ev) if os.path.isfile(p)]
    if not terms or not paths:
        continue
    scored += 1
    hit = False
    for p in paths:
        try:
            body = open(p, encoding="utf-8", errors="replace").read().lower()
        except OSError:
            continue
        if any(t in body for t in terms):
            hit = True
            break
    if not hit:
        flagged.append(f)

print()
print(f"km-evidence: LEG 3 — naive silence predicate: {len(flagged)} flagged of {scored} scored")
if scored == 0:
    note("FLOOR: leg 3 scored 0 cards — the predicate never ran")

# The vacuity probe: run the same predicate against the state that was KNOWN wrong.
pre = ""
if not RUN_VACUITY:
    print("km-evidence:   VACUITY PROBE skipped (KM_VACUITY=0 — fixture run; the probe is "
          "about THIS repository's history, not about a fixture)")
else:
    try:
        pre = subprocess.check_output(
            ["git", "show", f"{VACUITY_FIXED_AT}^:{VACUITY_CARD}"], text=True)
    except subprocess.CalledProcessError:
        note(f"FLOOR: cannot reconstruct {VACUITY_CARD} at {VACUITY_FIXED_AT}^ — the vacuity "
             "probe did not run, which is indistinguishable from it passing")

if pre:
    cid = ""
    for line in pre.splitlines():
        m = FIELD.match(line)
        if m and m.group("key") == "id":
            cid = m.group("rest").strip()
            break
    terms = [w for w in re.split(r"[^a-z0-9]+", cid.lower()) if len(w) > 3 and w not in STOP]
    body = open(VACUITY_MISCITED, encoding="utf-8", errors="replace").read().lower()
    id_hits = {t: body.count(t) for t in terms}
    real_hits = {t: body.count(t) for t in VACUITY_REAL_TERMS}
    would_pass = any(v > 0 for v in id_hits.values())
    print(f"km-evidence:   VACUITY PROBE on the known-wrong card ({cid} @ {VACUITY_FIXED_AT}^):")
    print(f"km-evidence:     id terms in the miscited file : {id_hits}")
    print(f"km-evidence:     what the card was ABOUT       : {real_hits}")
    if would_pass and not any(v > 0 for v in real_hits.values()):
        print("km-evidence:     VERDICT: the predicate PASSES the known defect. Leg 3's 0 "
              "flags measure nothing — a lexical predicate cannot tell a document's "
              "subject from a mention of its subject (0054 §(c)).")
    else:
        note("VACUITY PROBE did not reproduce: the known defect no longer has the shape "
             "this leg was calibrated against — re-derive before citing leg 3")

print()
if fail:
    print("measure_km_evidence: EXIT 1")
    sys.exit(1)
print("measure_km_evidence: EXIT 0")
