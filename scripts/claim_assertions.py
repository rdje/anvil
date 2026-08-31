#!/usr/bin/env python3
"""THE CAPTURED CLAIMS, AS EXECUTABLE ASSERTIONS — the adjudicator is a process.

`CLAIM-SHAPE-SHADOW-RUN.2a`, on an owner directive of `2026-08-31`.

WHY THIS EXISTS, AND IT DISSOLVES A CAVEAT RATHER THAN WORKING AROUND ONE. `.2` recorded its
re-audit under a caveat: the author wrote both the claims and the detector, so scoring one
against the other is not independent. The owner refused the frame. Each claim was made
independently, with no internal trigger; the assertion derived from it runs long afterwards;
the order of execution can be decoupled from the order of authoring; and it can run in a
different process. **Independence is ENGINEERED, not social.** This repository already says
so — `DOCTRINE_ENFORCEMENT.md` §6.1: *a box is EARNED, not ticked; the oracle re-run is the
proof*, and §3's oracle archetype is strongest precisely because *a fabricated claim does not
reproduce*. What is new is applying the tree's own thesis to the tree: **a claim which can be
an assertion should never be a sentence** — so convert them, and adjudication stops being a
judgement and becomes an exit code.

FOUR PROPERTIES, EACH DOING A DIFFERENT JOB.

  RE-DERIVED, NEVER RECALLED   every body measures from the repository at run time. An
                               assertion whose expected value was typed out of the claim it
                               checks is the self-tick this tree exists to eliminate, so the
                               EXPECTED side is computed and the CLAIM side is the literal
                               under test — never the reverse.
  A DIFFERENT PROCESS          the bodies shell out to `git`, to the pinned checks, and to
                               the census. Nothing carries in-memory state from the session
                               that wrote the claims.
  SEEDED ORDER, NOT WALL-CLOCK the execution order is shuffled from `--seed`, which is
                               RECORDED with the result. A wall-clock shuffle would make the
                               run unreproducible and break `README.md`'s third principle;
                               a seeded one is reproducible AND decoupled from authoring.
  THE ORDER-INDEPENDENCE FLOOR the seeding buys this for free: `--order-independence` runs
                               the set under two seeds and requires IDENTICAL verdicts. A
                               difference is hidden coupling between assertions — a fault in
                               this harness, never a finding about a claim.

THREE OUTCOMES PER ASSERTION, NEVER TWO. `HOLDS`, `FAILS`, and `NO-RUN` — the last for an
assertion whose evidence could not be obtained (a revision gone, a tool absent). A `NO-RUN`
that read as either verdict would be `0047`'s exit-9 class in a third instrument, and the
summary keeps it in its own column.

AND A NON-CONVERTIBLE BUCKET, REPORTED AND NEVER FORCED. `.2` measured **2 of 19** captured
claims as not truth-apt — one design premise (*"not derivable from source text at all"*) and
one normative thesis (*"a claim which can be an assertion should never be a sentence"*).
Forcing an assertion onto either would manufacture a verdict, which is `0118`'s refusal to
force a warning into five categories, one class over.

NOT A GATE. The exit code is harness health: `0` reported, `2` a floor. Whether a FAILING
assertion should block a commit is `.3`/`.4`'s ruling.
"""

from __future__ import annotations

import argparse
import json
import os
import random
import re
import subprocess
import sys
from typing import Callable, NamedTuple

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

HOLDS, FAILS, NORUN, GONE = "HOLDS", "FAILS", "NO-RUN", "WITHDRAWN"

# THE CHALLENGER MUST FIRST PROVE IT IS CHALLENGING THE PUBLISHED CLAIM.
# Every assertion carries a NEEDLE — a verbatim substring of the sentence as it was
# published — and the child confirms that needle is still at its site before it evaluates
# anything. Without this the assertion carries an UNVERIFIED COPY of the claim, typed by the
# same session that wrote it, and a copy can be quietly reworded into something easier to
# satisfy. That is the shadow `0033` classifies, arriving inside the instrument built to
# eliminate self-ticking.
#
# It also buys a fourth outcome that the owner's question actually needs. *Do your claims
# still hold?* has three answers, not two: it holds, it fails, or **it is no longer being
# made**. A claim corrected out of a live surface is WITHDRAWN, and scoring it as either a
# pass or a failure would misreport the repository.


class Floor(Exception):
    """The harness cannot be trusted, so no verdict below means anything (exit 2)."""


def sh(*args: str, check: bool = True) -> str:
    p = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
    if check and p.returncode != 0:
        raise RuntimeError(f"{' '.join(args[:3])}… exited {p.returncode}")
    return p.stdout


def blob(rev: str, path: str) -> str:
    return sh("git", "show", f"{rev}:{path}")


def census_at(rev: str, *extra: str) -> dict:
    """Run the census in a worktree at `rev` — a different process, at a fixed basis."""
    import tempfile
    wt = tempfile.mkdtemp(prefix="ca-", dir=os.path.join(ROOT, ".cache", "scratch"))
    try:
        subprocess.run(["git", "worktree", "add", "-q", "--detach", wt, rev],
                       cwd=ROOT, capture_output=True, text=True, check=True)
        p = subprocess.run(["python3", "scripts/claim_shape_census.py", "--json", *extra],
                           cwd=wt, capture_output=True, text=True)
        if p.returncode != 0:
            raise RuntimeError(f"census at {rev} exited {p.returncode}")
        return json.loads(p.stdout)
    finally:
        subprocess.run(["git", "worktree", "remove", "--force", wt],
                       cwd=ROOT, capture_output=True, text=True)


# --------------------------------------------------------------------------- the assertions
#
# Each entry: (id, the claim AS PUBLISHED, where, body). The body returns
# (verdict, measured) and RE-DERIVES the measured side; the literal in the claim
# is what is under test.

def _a01():
    n = len(re.findall(r'^  "[A-Z][A-Z0-9-]+\|', blob("cafc711", "scripts/check_doctrines.sh"),
                       re.M))
    return (HOLDS if n == 13 else FAILS), f"{n} doctrines registered at cafc711"


def _a03():
    c = census_at("2b14f74", "--referent-scope", "sentence")
    return (HOLDS if c["fires"] == 1715 else FAILS), f"sentence-scope fires = {c['fires']}"


def _a06():
    c = census_at("2b14f74")
    return (HOLDS if c["fires"] == 6014 else FAILS), f"block-scope fires = {c['fires']}"


def _a07():
    a = blob("cafc711", "src/gen/cone/terminals.rs")
    b = blob("cafc711", "src/gen/cone/terminals.rs")
    return (HOLDS if a == b else FAILS), f"two reads {'identical' if a == b else 'DIFFER'}"


def _a12():
    """`exactly one` of the verdict carriers was a head, at the pre-repair hook."""
    hook = blob("64ec2c9~1", "scripts/hooks/block_status_destroying_pipe.sh")
    pat = re.search(r"^VERIFY_HEAD='(.*)'$", hook, re.M)
    if not pat:
        return NORUN, "no VERIFY_HEAD in the pre-repair hook"
    carriers = [p for p in sh("git", "ls-files", "scripts/*.sh").splitlines()
                if re.search(r"(printf|echo).*[a-z_]+: EXIT", open(os.path.join(ROOT, p)).read())]
    heads = [c for c in carriers
             if subprocess.run(["grep", "-Eq", pat.group(1)], input=f"{c} | tail -1",
                               text=True).returncode == 0]
    return (HOLDS if len(heads) == 1 else FAILS), f"{len(heads)} head(s) of {len(carriers)} carriers"


def _a13():
    """The brief is cleared only after a commit that landed."""
    src = open(os.path.join(ROOT, "scripts/commit_slice.sh")).read()
    lines = src.split("\n")
    guard = next((i for i, l in enumerate(lines) if re.match(r'\s*if \[ "\$\{status\}" -ne 0 \]', l)), None)
    clear = next((i for i, l in enumerate(lines) if l.startswith(': > "${brief}"')), None)
    ok = guard is not None and clear is not None and guard < clear
    return (HOLDS if ok else FAILS), f"failure guard at {guard}, clear at {clear}"


def _a14():
    """A pipeline reports the LAST stage's status, so a failing left side reads as 0."""
    rc = subprocess.run(["bash", "-c", "false | tail -1 >/dev/null"]).returncode
    return (HOLDS if rc == 0 else FAILS), f"`false | tail -1` -> {rc}"


def _a16():
    """`so the next carrier cannot land unguarded` — something must RE-RUN the probe."""
    watchers = [f for f in ("scripts/check_doctrines.sh", ".githooks/pre-commit",
                            ".github/workflows/ci.yml")
                if "probe_block_status_destroying_pipe" in open(os.path.join(ROOT, f)).read()]
    watchers += [f for f in sh("git", "ls-files", "scripts/check_*.sh").splitlines()
                 if "probe_block_status_destroying_pipe" in open(os.path.join(ROOT, f)).read()]
    return (HOLDS if watchers else FAILS), f"{len(watchers)} gated surface(s) re-run the probe"


def _a18():
    """`a family cannot fall out of date` — every verdict carrier must be a head."""
    hook = open(os.path.join(ROOT, "scripts/hooks/block_status_destroying_pipe.sh")).read()
    pat = re.search(r"^VERIFY_HEAD='(.*)'$", hook, re.M)
    if not pat:
        return NORUN, "no VERIFY_HEAD in the live hook"
    # a carrier that obeys the convention but matches neither family nor the list
    probe = "scripts/verdict_reader.sh"
    hit = subprocess.run(["grep", "-Eq", pat.group(1)], input=f"{probe} | tail -1",
                         text=True).returncode == 0
    return (HOLDS if hit else FAILS), f"a conventional carrier outside both families is {'a head' if hit else 'NOT a head'}"


def _a08():
    """The range's floor is the CONJUNCTION: either corpus alone may be zero."""
    p = subprocess.run(["python3", "scripts/claim_shape_census.py", "--range", "a54e01c",
                        "--json"], cwd=ROOT, capture_output=True, text=True)
    if p.returncode != 0:
        return FAILS, f"a docs-only range exited {p.returncode} (expected 0)"
    d = json.loads(p.stdout)
    ok = d["scanned"]["doc"]["lines"] == 0 and d["scanned"]["prose"]["files"] > 0
    return (HOLDS if ok else FAILS), (f"docs-only range: doc lines "
                                      f"{d['scanned']['doc']['lines']}, prose files "
                                      f"{d['scanned']['prose']['files']}")


# ------------------------------------------------------- the seven answers `.2b1` added
#
# `.2b1` closed the SELECTION gap: the challenger below enumerates the fired population
# itself, and every fire it enumerates must carry an answer. Seven identities had none, so
# six became assertions and one became a recorded refusal. FOUR OF THE SIX RE-DERIVE A
# CLAIM ANOTHER ASSERTION ALSO COVERS, and that is a property rather than duplication:
# `DOCTRINE_ENFORCEMENT.md` §9's cheap test for any predicate over prose is *find a claim
# published twice and check both copies get the same verdict* — the test `0075` failed.
# Here the copies are executed, not read, so the agreement is measured.


def _a04():
    """`intern_gate` has FOUR foreign-id return paths — an id it did not create in this call."""
    src = open(os.path.join(ROOT, "src/ir/intern.rs"), encoding="utf-8").read()
    i = src.index("    pub fn intern_gate(")
    body = src[i:src.index("\n    }\n", i)]
    sites = re.findall(r"\breturn \(([A-Za-z_][A-Za-z0-9_]*)\s*,", body) \
        + re.findall(r"\n        \(([A-Za-z_][A-Za-z0-9_]*), (?:true|false)\)\s*$", body)
    if not sites:
        return NORUN, "no return site found in intern_gate — the extractor is wrong"
    # `node_id` is the id this call just pushed; anything else is an id from elsewhere.
    foreign = [s for s in sites if s != "node_id"]
    return (HOLDS if len(foreign) == 4 else FAILS), \
        f"{len(foreign)} foreign-id return path(s) of {len(sites)} site(s): {', '.join(foreign)}"


def _a10():
    """The range's floor IS the conjunction: BOTH corpora empty floors, one alone does not."""
    empty = subprocess.run(["python3", "scripts/claim_shape_census.py", "--range", "HEAD..HEAD"],
                           cwd=ROOT, capture_output=True, text=True)
    docs_only = subprocess.run(["python3", "scripts/claim_shape_census.py", "--range", "a54e01c",
                                "--json"], cwd=ROOT, capture_output=True, text=True)
    ok = empty.returncode == 2 and docs_only.returncode == 0
    return (HOLDS if ok else FAILS), (f"both-corpora-empty range -> exit {empty.returncode} "
                                      f"(want 2); docs-only range -> exit {docs_only.returncode} "
                                      "(want 0)")


def _a15():
    """`exactly ONE (ram_guard.sh) was a head` — the claim NAMES the one, so check the name."""
    hook = blob("64ec2c9~1", "scripts/hooks/block_status_destroying_pipe.sh")
    pat = re.search(r"^VERIFY_HEAD='(.*)'$", hook, re.M)
    if not pat:
        return NORUN, "no VERIFY_HEAD in the pre-repair hook"
    carriers = [p for p in sh("git", "ls-files", "scripts/*.sh").splitlines()
                if re.search(r"(printf|echo).*[a-z_]+: EXIT",
                             open(os.path.join(ROOT, p)).read())]
    heads = [c for c in carriers
             if subprocess.run(["grep", "-Eq", pat.group(1)], input=f"{c} | tail -1",
                               text=True).returncode == 0]
    return (HOLDS if heads == ["scripts/ram_guard.sh"] else FAILS), \
        f"head(s) of {len(carriers)} carriers: {heads or 'none'}"


def _a17():
    """The probe asserts `commit_slice.sh` as a MUST-ALLOW row, AND the fault is impossible."""
    probe = open(os.path.join(ROOT, "scripts/hooks/probe_block_status_destroying_pipe.sh"),
                 encoding="utf-8").read()
    allowed = bool(re.search(r"^probe allow .*commit_slice\.sh", probe, re.M))
    guarded, why = _a13()
    return (HOLDS if allowed and guarded == HOLDS else FAILS), \
        f"MUST-ALLOW row {'present' if allowed else 'ABSENT'}; {why}"


def _a19():
    """`so the next one cannot land unguarded` — the SAME derivation as C16, deliberately.

    Two published copies of one claim, executed independently in separate processes. A
    disagreement here would be a defect in this harness; agreement is the `§9` test.
    """
    return _a16()


def _a20():
    """`structurally impossible through it` — the SAME derivation as C13, deliberately."""
    return _a13()


# EVERY ASSERTION DECLARES ITS BASIS, and that is the second half of the owner's directive:
# not merely a different process, but no shared context THAT COULD SKEW THE OUTCOME. A body
# reading the LIVE tree is skewed by whatever the session has changed since the claim was
# made, so the basis is part of the assertion rather than an accident of when it runs —
# `CLAIM_VERIFICATION.md` §4's *command @ basis*, applied to the assertion instead of the
# sentence. A pinned revision cannot move; `HEAD` is admissible ONLY where the claim asserts
# an ONGOING property, and then the reason is written here where a reader sees it.
#
# NAMED FIELDS, NOT POSITIONS, AND THAT IS A REPAIR RATHER THAN A STYLE CHOICE. `.2a`
# records the defect: a pass that inserted the needle ahead of the body left the reader
# still indexing the body at 4, and EVERY child died — caught only by the no-pid floor,
# without which it would have printed a clean sweep. `.2b1` adds a sixth field, which is
# the same pass again; a NamedTuple makes the class unrepresentable instead of surviving it
# twice.
#
# `site` IS THE IDENTITY KEY AND IT IS STORED ONCE. `path:line#ordinal` at the round's own
# immutable revision, the ordinal separating fires that share a line — `docs/tasks/…:113`
# carries two, both marked `impossible`, so neither path+line nor the marker can tell them
# apart. Storing path, line and ordinal as separate fields beside a printable site would be
# the same fact twice (`0033`).


class Assertion(NamedTuple):
    id: str
    claim: str                    # the claim AS PUBLISHED
    site: str                     # `path:line#ordinal` — the identity key
    basis: str
    needle: str                   # a verbatim substring of the published sentence
    body: Callable[[], tuple]


class Refusal(NamedTuple):
    """An answer that is NOT an assertion, and is still an answer. Silence is not."""
    id: str
    claim: str
    site: str
    why: str


ASSERTIONS = [
    Assertion("C01", "…under thirteen green doctrines", "TOOLBOX.md:649#0",
              "cafc711 — the claim is about the state when the defect landed",
              "under thirteen green doctrines", _a01),
    Assertion("C03", "`--referent-scope sentence` gives **1,715**",
              "docs/tasks/CLAIM-SHAPE-SHADOW-RUN.md:206#0",
              "2b14f74 — the commit that published the figure",
              "the single-word-type-name widening", _a03),
    Assertion("C04", "from three of `intern_gate`'s **four** foreign-id return paths",
              "docs/toolbox/claim-shape-census.md:8#0",
              "HEAD — a live catalogue record about the PRESENT (`0039` §(a)), so a fifth "
              "path must make it fail",
              "three of `intern_gate`'s **four** foreign-id return paths", _a04),
    Assertion("C06", "**6,014 fires** against `sentence`'s 1,715",
              "docs/toolbox/claim-shape-census.md:37#0",
              "2b14f74 — the commit that published the figure",
              "6,014 fires against `sentence`'s 1,715", _a06),
    Assertion("C07", "a historical blob cannot move", "docs/toolbox/claim-shape-census.md:43#0",
              "cafc711 — the pinned blob the claim is about",
              "a historical blob cannot move", _a07),
    Assertion("C08", "the range gets the floor that IS impossible for it — both corpora empty",
              "docs/tasks/CLAIM-SHAPE-SHADOW-RUN.md:113#0",
              "HEAD — the claim describes the instrument as it now behaves",
              "the floor that IS impossible for it", _a08),
    Assertion("C10", "The range now carries the floor that **is** impossible for it — **both** "
              "corpora empty", "docs/tasks/CLAIM-SHAPE-SHADOW-RUN.md:214#0",
              "HEAD — an ONGOING property of the instrument's two scan modes",
              "The range now carries the floor that **is** impossible for it", _a10),
    Assertion("C12", "exactly one was a head", "DEVELOPMENT_NOTES.md:27008#0",
              "64ec2c9~1 — the pre-repair hook the claim is about",
              "exactly one was a head", _a12),
    Assertion("C13", "the message-destruction fault is structurally impossible through that "
              "script", "DEVELOPMENT_NOTES.md:27028#0",
              "HEAD — an ONGOING guarantee; if the script changes, the claim must fail",
              "structurally impossible through that script", _a13),
    Assertion("C14", "reports **tail's** status (always `0`)", "TOOLBOX.md:79#0",
              "none — a property of POSIX pipelines, not of this repository",
              "reports **tail's** status (always `0`)", _a14),
    Assertion("C15", "exactly ONE (ram_guard.sh) was a head",
              "docs/tasks/UNGATED-PRACTICE-AUDIT.md:459#0",
              "64ec2c9~1 — the pre-repair hook, and the claim NAMES the head",
              "exactly ONE (ram_guard.sh) was a head", _a15),
    Assertion("C16", "so the next carrier cannot land unguarded",
              "docs/tasks/UNGATED-PRACTICE-AUDIT.md:459#1",
              "HEAD — an ONGOING guarantee about what re-runs the probe",
              "next carrier cannot land unguarded", _a16),
    Assertion("C17", "the probe already asserts it as a MUST-ALLOW row … structurally "
              "impossible through it", "docs/tasks/UNGATED-PRACTICE-AUDIT.md:460#0",
              "HEAD — an ONGOING guarantee about the probe and the script",
              "the probe already asserts it as a MUST-ALLOW row", _a17),
    Assertion("C18", "a family cannot fall out of date the way `.4`'s member list did",
              "docs/tasks/UNGATED-PRACTICE-AUDIT.md:460#1",
              "HEAD — an ONGOING guarantee about the head set",
              "a family cannot fall out of date", _a18),
    Assertion("C19", "every carrier must be a head or a named exemption, floored, so the next "
              "one cannot land unguarded", "docs/tasks/UNGATED-PRACTICE-AUDIT.md:470#0",
              "HEAD — the same ONGOING guarantee C16 asserts, executed separately",
              "every carrier must be a head or a named exemption, floored", _a19),
    Assertion("C20", "the message-destruction fault is structurally impossible through it",
              "docs/toolbox/hooks-block-status-destroying-pipe.md:24#0",
              "HEAD — the same ONGOING guarantee C13 asserts, executed separately",
              "`commit_slice.sh` is exempt outright", _a20),
]

# REPORTED, NEVER FORCED (`.2`'s measurement, `0118`'s precedent) — AND STILL AN ANSWER.
# `.2b1`'s parity treats a recorded refusal as an answer and an empty cell as a breach, so
# this list is not a footnote: it is where a claim goes when no re-derivation settles it.
NON_CONVERTIBLE = [
    Refusal("C02", "`behavioural` is not derivable from source text **at all**",
            "TOOLBOX.md:649#1",
            "a design premise — no re-derivation settles it, and 'at all' exceeds what was "
            "measured"),
    Refusal("C05", "a claim which can be an assertion should never be a sentence",
            "docs/toolbox/claim-shape-census.md:13#0",
            "normative — the tree's own thesis, not a claim about the program"),
    Refusal("C09", "a floor is a claim about which zeros are impossible, and that set is a "
            "property of the SCAN, not of the instrument",
            "docs/tasks/CLAIM-SHAPE-SHADOW-RUN.md:113#1",
            "a definition plus a normative consequence (*needs* its floors partitioned) — "
            "the CONCRETE instance it generalizes is what C08 and C10 assert; the "
            "generalization itself has no re-derivation"),
]


# --------------------------------------------------------------------------- the challenger
#
# `CLAIM-SHAPE-SHADOW-RUN.2b1`. THE CHALLENGER ENUMERATES THE POPULATION ITSELF, and that is
# the whole of what `.2b`'s correction asked for. The owner is *"an independent process that
# has no idea of your internals"*, and what made their questions work is not insight: a
# CONTENT-FREE trigger, arriving AFTER the claim, forces the claiming party to look. Three
# properties and no intelligence:
#
#   AFTER THE FACT       it runs over landed, immutable revisions, so nothing about it can be
#                        anticipated while the claims are being written.
#   CONTENT-FREE         it asks only whether a fire is ANSWERED. It never reads what a claim
#                        says — the join is over identity keys, and the one place a sentence
#                        is touched is an equality test between two copies of the same fire.
#   ENUMERATES ITSELF    the population comes from `claim_shape_census.py --range` re-run per
#                        round, never from a list inside this file. A challenger examining
#                        only what its author nominated cannot catch what the author did not
#                        nominate, and `.2b` measured that gap at 7 of 20 unanswered.
#
# PARITY IS ASSERTED IN BOTH DIRECTIONS, which is the shape `ENUMERATION-PARITY` already
# holds for declared enumerations: an enumerated fire with no answer is a breach, and an
# answer naming an identity the population does not contain is a breach too — a registry
# that has drifted off the population is not parity either.
#
# WHAT IT IS NOT. It does not run the assertions and does not care whether they HOLD; a
# FAILS is an answer. `--challenge` asks *is every fired claim answered*; the default run
# asks *do the answered ones hold*. Keeping them apart is what stops a failing claim from
# reading as an unanswered one.

# THE ROUNDS ARE THE TRIGGER'S SCOPE, NOT THE AUTHOR'S SELECTION, and the distinction is the
# leaf's. A round is one owner-triggered re-audit of a session's published findings (`.1`);
# its revision is a fact about when the trigger arrived. WHICH CLAIMS that revision published
# is what the author must not get to choose, and that is derived below.
ROUNDS = [("R1", "2b14f74"), ("R2", "736bc04"), ("R3", "64ec2c9")]


def parse_site(site: str) -> tuple[str, int, int]:
    """`path:line#ordinal` -> `(path, line, ordinal)`. The identity key, stored once."""
    head, _, ordinal = site.rpartition("#")
    path, _, line = head.rpartition(":")
    return path, int(line), int(ordinal)


def enumerate_population(rounds=ROUNDS) -> list[dict]:
    """Every `(round, claim)` pair the census reports over `rounds` — the producer's output.

    The ORDINAL separates fires sharing one line: `docs/tasks/…:113` carries two, both
    marked `impossible`, so neither `path:line` nor the marker distinguishes them. It is
    assigned in the census's own emission order, which is deterministic and taken at an
    immutable revision, so the key is stable.
    """
    pairs: list[dict] = []
    for name, rev in rounds:
        p = subprocess.run(["python3", "scripts/claim_shape_census.py", "--range", rev,
                            "--json"], cwd=ROOT, capture_output=True, text=True)
        if p.returncode != 0:
            raise Floor(f"the census could not enumerate round {name} ({rev}): exit "
                        f"{p.returncode} — {p.stderr.strip().splitlines()[-1:] or ['']}")
        seen: dict[tuple[str, int], int] = {}
        for r in json.loads(p.stdout)["rows"]:
            k = (r["path"], r["line"])
            ordinal = seen.get(k, 0)
            seen[k] = ordinal + 1
            pairs.append({"round": name, "rev": rev, "path": r["path"], "line": r["line"],
                          "ordinal": ordinal, "verdict": r["verdict"],
                          "site": f'{r["path"]}:{r["line"]}#{ordinal}',
                          "sentence": r["sentence"]})
    return pairs


def challenge(pairs: list[dict], answers: list[tuple[str, str, str]]) -> dict:
    """Join the enumerated population against the answers. Content-free: keys only.

    `answers` is `(id, site, kind)`. Returns the report; raises `Floor` when the challenge
    could not be made at all, which must never read as either verdict.
    """
    if not pairs:
        raise Floor("the enumerated population is EMPTY — a challenger that enumerated "
                    "nothing reads exactly like a repository with no unanswered claims")
    per_round: dict[str, int] = {}
    for p in pairs:
        per_round[p["round"]] = per_round.get(p["round"], 0) + 1
    empty_rounds = [r for r, n in per_round.items() if not n]
    if empty_rounds:
        raise Floor(f"round(s) {empty_rounds} contributed ZERO fires — a round that "
                    "published nothing scores nothing, and must not silently shrink the "
                    "denominator")

    # THE IDENTITY, AND THE 20-PAIRS-19-DISTINCT ARITHMETIC FALLS OUT OF IT. `.1b2` found
    # that by hand while re-formatting the ledger, which is a number nothing re-derives.
    identity: dict[str, list[dict]] = {}
    for p in pairs:
        identity.setdefault(p["site"], []).append(p)
    for site, members in identity.items():
        texts = {m["sentence"] for m in members}
        if len(texts) > 1:
            raise Floor(f"identity `{site}` carries {len(texts)} DIFFERENT sentences across "
                        "rounds — the key is not an identity, so every count below is wrong")

    seen_ids, seen_sites = set(), {}
    for aid, site, _kind in answers:
        if aid in seen_ids:
            raise Floor(f"answer id `{aid}` is registered twice")
        if site in seen_sites:
            raise Floor(f"identity `{site}` is answered twice — by `{seen_sites[site]}` and "
                        f"`{aid}`; two answers to one claim is not parity")
        seen_ids.add(aid)
        seen_sites[site] = aid

    unanswered = sorted(s for s in identity if s not in seen_sites)
    orphaned = sorted((aid, s) for aid, s, _k in answers if s not in identity)
    return {
        "rounds": sorted(per_round.items()),
        "pairs": len(pairs),
        "distinct": len(identity),
        "repeated": sorted(s for s, m in identity.items() if len(m) > 1),
        "answers": len(answers),
        "asserted": sum(1 for _a, _s, k in answers if k == "assert"),
        "refused": sum(1 for _a, _s, k in answers if k == "refuse"),
        "unanswered": unanswered,
        "orphaned": orphaned,
    }


def registered_answers() -> list[tuple[str, str, str]]:
    return ([(a.id, a.site, "assert") for a in ASSERTIONS]
            + [(r.id, r.site, "refuse") for r in NON_CONVERTIBLE])


def report_challenge(rep: dict, as_json: bool) -> int:
    if as_json:
        json.dump(rep, sys.stdout, indent=2, sort_keys=True)
        print()
        return 1 if (rep["unanswered"] or rep["orphaned"]) else 0
    rounds = " · ".join(f"{r} {n}" for r, n in rep["rounds"])
    print("claim challenge — the population is ENUMERATED, not accepted:\n"
          f"  {rounds}  ⇒  {rep['pairs']} (round, claim) pair(s), "
          f"{rep['distinct']} distinct claim identity(ies)")
    if rep["repeated"]:
        print(f"  {len(rep['repeated'])} identity(ies) published in more than one round: "
              f"{', '.join(rep['repeated'])}")
    print(f"  answered: {rep['answers']}  ({rep['asserted']} assertion(s), "
          f"{rep['refused']} recorded refusal(s))\n")
    if rep["unanswered"]:
        print(f"claim-challenge: REFUSED: {len(rep['unanswered'])} enumerated claim(s) carry "
              "NO answer — neither an assertion nor a recorded refusal. Silence is not an "
              "answer:", file=sys.stderr)
        for s in rep["unanswered"]:
            print(f"  UNANSWERED  {s}", file=sys.stderr)
    if rep["orphaned"]:
        print(f"claim-challenge: REFUSED: {len(rep['orphaned'])} answer(s) name an identity "
              "the enumerated population does not contain — the registry has drifted off the "
              "population:", file=sys.stderr)
        for aid, s in rep["orphaned"]:
            print(f"  ORPHANED    {aid}  {s}", file=sys.stderr)
    if rep["unanswered"] or rep["orphaned"]:
        return 1
    print(f"claim-challenge: ok: every one of the {rep['distinct']} enumerated claim(s) "
          "carries an answer, and every answer names an enumerated claim.\n")
    # GAP (c), REPORTED WITH ITS SIZE AND COVERED BY NOTHING HERE. `.2b`'s acceptance forbids
    # claiming coverage of it by any assertion mechanism, so the number is stated and left.
    print(f"THE CLASS WITH NO TRUTH VALUE: {rep['refused']} of {rep['distinct']} enumerated "
          "claim(s) are answered by a recorded REFUSAL rather than an assertion — a design\n"
          "premise, a normative thesis, a definition with a normative consequence. No "
          "re-derivation settles one, and nothing in this file covers them.\n"
          "The wider class is larger and is not measured here: of the five owner "
          "interventions `.2b` classified, FOUR refuted an explanation, caught a behaviour,\n"
          "caught a communication failure, or caught an error in design reasoning — none of "
          "which any assertion can decide. That residue is prose in the record, which is\n"
          "what the owner was producing all along.")
    return 0


# ---------------------------------------------------------------- one assertion, one process
#
# THE CHILD MODE, AND IT IS WHAT MAKES THE INDEPENDENCE STRUCTURAL RATHER THAN ARGUED.
# `--run-one <ID>` executes exactly ONE assertion in a FRESH interpreter and reports its
# verdict as an EXIT CODE — `0` holds, `1` fails, `9` could not run (`0047`'s code for *the
# experiment did not run*). The parent spawns it and parses nothing but that code and one
# line of stdout.
#
# The first version of this harness ran all ten bodies as functions inside ONE process, and
# the owner refused it: independence is reached when the claim and its derived assertion run
# from different, unrelated processes that share NO CONTEXT. A shared interpreter shares
# globals, imported modules, cwd and every side effect an earlier body left behind — so
# `--order-independence` could only catch coupling that happened to be OBSERVABLE, where a
# fresh process makes it unrepresentable. The child inherits its argv and nothing else from
# the run that wrote the claim.

VERDICT_EXIT = {HOLDS: 0, FAILS: 1, GONE: 3, NORUN: 9}
EXIT_VERDICT = {v: k for k, v in VERDICT_EXIT.items()}


def run_one(cid: str) -> int:
    """Child mode: one assertion, fresh interpreter, verdict as the exit code."""
    entry = next((e for e in ASSERTIONS if e.id == cid), None)
    if entry is None:
        print(json.dumps({"id": cid, "verdict": NORUN, "measured": "no such assertion",
                          "pid": os.getpid(), "basis": "-"}))
        return VERDICT_EXIT[NORUN]
    needle = entry.needle
    path = parse_site(entry.site)[0]
    try:
        present = needle in open(os.path.join(ROOT, path), encoding="utf-8").read()
    except OSError as exc:
        present = False
        needle = f"<{exc}>"
    if not present:
        print(json.dumps({"id": cid, "verdict": GONE, "pid": os.getpid(),
                          "basis": entry.basis,
                          "measured": f"the claim is no longer at {path} — corrected or "
                                      "removed, so it is not a standing claim"}))
        return VERDICT_EXIT[GONE]
    try:
        verdict, measured = entry.body()
    except Exception as exc:                          # noqa: BLE001 — a NO-RUN, not a verdict
        verdict, measured = NORUN, f"{type(exc).__name__}: {exc}"
    # JSON, NOT A DELIMITED LINE, and that is a repair rather than a preference: the first
    # form was `id|verdict|measured|pid`, and C14's measured text is "`false | tail -1` -> 0",
    # which contains the delimiter. The parent's field-count check then turned a HOLDS into a
    # NO-RUN. A separator that can appear in its own payload is not a separator.
    print(json.dumps({"id": cid, "verdict": verdict, "measured": measured,
                      "pid": os.getpid(), "basis": entry.basis}))
    return VERDICT_EXIT[verdict]


def run(seed: int) -> list[dict]:
    """Parent: shuffle by seed, then SPAWN each assertion as its own process."""
    order = list(ASSERTIONS)
    random.Random(seed).shuffle(order)
    out = []
    for entry in order:
        cid = entry.id
        p = subprocess.run([sys.executable, os.path.abspath(__file__), "--run-one", cid],
                           cwd=ROOT, capture_output=True, text=True)
        line = (p.stdout.strip().splitlines() or [""])[-1]
        try:
            rec = json.loads(line)
            assert rec["id"] == cid
            verdict, measured, pid = rec["verdict"], rec["measured"], str(rec["pid"])
        except Exception:                             # noqa: BLE001
            verdict, measured, pid = (NORUN,
                                      f"child produced no verdict record: {p.stderr.strip()[:120]}",
                                      "-")
        # THE EXIT CODE IS THE VERDICT, and the line is only its explanation. A child whose
        # printed verdict and exit code disagree is a broken child, never a finding.
        if pid != "-" and EXIT_VERDICT.get(p.returncode) != verdict:
            verdict = NORUN
            measured = (f"child exit {p.returncode} contradicts its printed verdict — "
                        "broken child, not a claim verdict")
        out.append({"id": cid, "claim": entry.claim, "site": entry.site, "basis": entry.basis,
                    "verdict": verdict, "measured": measured, "pid": pid})
    return out


def _fake(round_name: str, path: str, line: int, ordinal: int, sentence: str) -> dict:
    return {"round": round_name, "rev": "0" * 7, "path": path, "line": line,
            "ordinal": ordinal, "verdict": "behavioural",
            "site": f"{path}:{line}#{ordinal}", "sentence": sentence}


def self_test() -> int:
    """The negative control for `--challenge`: can it FIRE, and does it stay SILENT?

    The half that matters more is the second. A challenger that refused on the repository's
    own answered population would be a nuisance nobody runs, and the parity it asserts would
    never be read — so `S0` establishes silence BEFORE any row mutates anything
    (`TOOLBOX.md` §7's saturated-instrument trap).

    Every row discriminates the EXIT CODE, because `2` (*the challenge could not be made*)
    must never read as a breach and a breach must never read as a floor.
    """
    rows, failed = [], 0

    def row(rid: str, ok: bool, desc: str) -> None:
        nonlocal failed
        rows.append((rid, ok, desc))
        if not ok:
            failed += 1

    def verdict(pairs, answers) -> tuple[int, dict | None]:
        """`(exit-code, report)` — 0 parity, 1 refused, 2 floor."""
        try:
            rep = challenge(pairs, answers)
        except Floor:
            return 2, None
        return (1 if (rep["unanswered"] or rep["orphaned"]) else 0), rep

    live = enumerate_population()
    answers = registered_answers()

    code, rep = verdict(live, answers)
    row("S0", code == 0, f"the live population is fully answered BEFORE any mutation "
        f"(exit {code}, want 0) — without this no row below discriminates anything")
    if code != 0:
        for rid, ok, desc in rows:
            print(f"  {'PASS' if ok else 'FAIL'}  {rid}  {desc}")
        print("claim-assertions: FLOOR: the unmutated tree is already refusing, so the "
              "control cannot discriminate", file=sys.stderr)
        return 2

    row("S1", rep["pairs"] > rep["distinct"],
        f"the identity join DERIVES the pair/claim arithmetic: {rep['pairs']} pair(s) over "
        f"{rep['distinct']} distinct claim(s), {len(rep['repeated'])} republished")

    dropped = answers[0]
    code, r2 = verdict(live, answers[1:])
    row("S2", code == 1 and r2 and r2["unanswered"] == [dropped[1]],
        f"REMOVING one answer refuses, and names exactly that identity (exit {code}, want 1)")

    code, r3 = verdict(live, answers + [("CXX", "no/such/file.md:1#0", "assert")])
    row("S3", code == 1 and r3 and r3["orphaned"] == [("CXX", "no/such/file.md:1#0")],
        f"an answer OUTSIDE the population refuses as orphaned (exit {code}, want 1) — "
        "parity is asserted in both directions")

    code, r4 = verdict(live, [])
    row("S4", code == 1 and r4 and len(r4["unanswered"]) == rep["distinct"],
        f"an EMPTY answer set refuses on every claim and is not a floor (exit {code}, want 1)")

    code, _ = verdict([], answers)
    row("S5", code == 2, f"an EMPTY population is a FLOOR, never a clean sweep "
        f"(exit {code}, want 2)")

    one = [_fake("R1", "a.md", 1, 0, "s")]
    code, _ = verdict(one, [("A", "a.md:1#0", "assert"), ("B", "a.md:1#0", "refuse")])
    row("S6", code == 2, f"TWO answers to one claim is a floor, not parity (exit {code}, want 2)")

    code, _ = verdict(one, [("A", "a.md:1#0", "assert"), ("A", "b.md:2#0", "refuse")])
    row("S7", code == 2, f"a duplicate answer id is a floor (exit {code}, want 2)")

    collide = [_fake("R1", "a.md", 1, 0, "one sentence"),
               _fake("R2", "a.md", 1, 0, "a DIFFERENT sentence")]
    code, _ = verdict(collide, [("A", "a.md:1#0", "assert")])
    row("S8", code == 2, f"one identity carrying two different sentences is a floor — the "
        f"key would not be an identity (exit {code}, want 2)")

    rep_pop = [_fake("R1", "a.md", 1, 0, "same"), _fake("R2", "a.md", 1, 0, "same"),
               _fake("R2", "b.md", 9, 0, "other")]
    code, r9 = verdict(rep_pop, [("A", "a.md:1#0", "assert"), ("B", "b.md:9#0", "refuse")])
    row("S9", code == 0 and r9["pairs"] == 3 and r9["distinct"] == 2
        and r9["repeated"] == ["a.md:1#0"],
        f"ONE answer covers a claim republished in two rounds: 3 pair(s), 2 distinct, "
        f"1 republished (exit {code}, want 0)")

    row("S10", parse_site("docs/tasks/X-Y.md:1234#7") == ("docs/tasks/X-Y.md", 1234, 7),
        "the identity key round-trips through `parse_site` at a multi-digit line and ordinal")

    # THE ANSWER SET MUST BE EXECUTABLE, not merely present: a registry of assertions whose
    # bodies are not callable would pass every parity row above and score nothing.
    row("S11", all(callable(a.body) for a in ASSERTIONS) and bool(ASSERTIONS),
        f"all {len(ASSERTIONS)} assertion bodies are callable")
    row("S12", all(parse_site(a.site) for a in ASSERTIONS)
        and all(parse_site(r.site) for r in NON_CONVERTIBLE),
        f"all {len(answers)} answers carry a parseable identity key")

    for rid, ok, desc in rows:
        print(f"  {'PASS' if ok else 'FAIL'}  {rid}  {desc}")
    print(f"\n{len(rows) - failed}/{len(rows)} row(s) passed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--seed", type=int, default=20260831,
                    help="seeds the EXECUTION ORDER; recorded with the result so the run "
                         "reproduces (a wall-clock shuffle would not)")
    ap.add_argument("--order-independence", action="store_true",
                    help="run under two seeds and require identical verdicts")
    ap.add_argument("--run-one", metavar="ID",
                    help="CHILD MODE: run exactly this assertion in this process and report "
                         "the verdict as the exit code (0 holds / 1 fails / 9 could not run)")
    ap.add_argument("--challenge", action="store_true",
                    help="ENUMERATE the fired population from the census over every declared "
                         "round and refuse any claim that carries no answer (0 parity / "
                         "1 refused / 2 the challenge could not be made)")
    ap.add_argument("--self-test", action="store_true",
                    help="the negative control for --challenge: can it fire, and does it "
                         "stay silent on the repository's own answered population")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()

    if args.run_one:
        return run_one(args.run_one)

    if args.self_test:
        return self_test()

    if args.challenge:
        return report_challenge(challenge(enumerate_population(), registered_answers()),
                                args.json)

    if not ASSERTIONS:
        print("claim-assertions: FLOOR: no assertions registered", file=sys.stderr)
        return 2

    results = run(args.seed)

    # THE FLOOR THAT MAKES THE DESIGN OBSERVABLE RATHER THAN CLAIMED: every assertion must
    # report a DISTINCT pid. Two sharing one would mean they ran in one process, which is the
    # property the owner's directive is about — and a harness that silently regressed to
    # in-process calls would otherwise print exactly the same verdicts.
    pids = [r["pid"] for r in results if r["pid"] != "-"]
    if len(set(pids)) != len(pids):
        print(f"claim-assertions: FLOOR: {len(pids) - len(set(pids))} assertion(s) shared a "
              "process — the independence this harness exists for is not present, so no "
              "verdict above means what it says", file=sys.stderr)
        return 2
    if not pids:
        print("claim-assertions: FLOOR: no assertion reported a pid — every child failed to "
              "run, which reads exactly like a clean sweep", file=sys.stderr)
        return 2

    if args.order_independence:
        other = args.seed + 1
        second = {r["id"]: r["verdict"] for r in run(other)}
        first = {r["id"]: r["verdict"] for r in results}
        if first != second:
            diff = [k for k in first if first[k] != second[k]]
            print(f"claim-assertions: FLOOR: verdicts differ between seed {args.seed} and "
                  f"{other} on {diff} — the assertions are COUPLED, which is a fault in this "
                  "harness and not a finding about any claim", file=sys.stderr)
            return 2
        print(f"order-independence: identical verdicts under seeds {args.seed} and {other} "
              f"over {len(first)} assertion(s)")

    if args.json:
        json.dump({"seed": args.seed, "results": results,
                   "non_convertible": [r._asdict() for r in NON_CONVERTIBLE]},
                  sys.stdout, indent=2, sort_keys=True)
        print()
        return 0

    tally = {HOLDS: 0, FAILS: 0, GONE: 0, NORUN: 0}
    print(f"claim assertions — execution order seeded {args.seed}, decoupled from the order "
          f"the claims were written;\neach ran in its OWN process ({len(set(pids))} distinct "
          f"pids over {len(pids)} assertion(s)), sharing no context with the session that "
          "wrote them\n")
    for r in sorted(results, key=lambda r: r["id"]):
        tally[r["verdict"]] += 1
        print(f"  {r['verdict']:<7} {r['id']}  {r['site']}   [pid {r['pid']}]")
        print(f"          basis:    {r['basis']}")
        print(f"          claim:    \"{r['claim']}\"")
        print(f"          measured: {r['measured']}")
    print(f"\n{tally[HOLDS]} HOLDS · {tally[FAILS]} FAILS · {tally[GONE]} WITHDRAWN · "
          f"{tally[NORUN]} NO-RUN over {len(results)} convertible claim(s)")
    print(f"{len(NON_CONVERTIBLE)} claim(s) NOT CONVERTIBLE, reported and never forced:")
    for r in NON_CONVERTIBLE:
        print(f"  {r.id}  \"{r.claim}\"   [{r.site}]\n        {r.why}")
    print("\nNOT A GATE: the exit code is harness health. Whether a FAILS should block a "
          "commit is `.3`/`.4`'s ruling.")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Floor as exc:
        print(f"claim-assertions: FLOOR: {exc}", file=sys.stderr)
        sys.exit(2)
