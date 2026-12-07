#!/usr/bin/env python3
"""The shared primitive the three `reverify:` instruments were each getting wrong separately.

WHY THIS FILE EXISTS. `scripts/reverify_expectation_census.py` and
`scripts/reverify_paste_fidelity_census.py` both had to answer *"where does this field's
trailing comment begin?"*, and both answered it with `split("#", 1)` — the first `#`
anywhere in the line. **That is not the shell's rule**, and the difference is not
academic: a `#` inside `sed 's/x/#/'`, inside a quoted regex, or inside a `$'...'`
literal is **not** a comment, while a `\\#` is not one either.

Measured on the live corpus at `REVERIFY-EXECUTABILITY.7`: the naive split disagrees with
the shell on **8 of 158** fields — 4 where it invents a comment region that does not
exist, and 4 where it puts the boundary in the wrong place. Both instruments published
numbers computed through it.

THE RULE, as `bash` actually applies it: `#` begins a comment only when it is **unquoted,
unescaped, and at the start of a word** — that is, at the start of the line or preceded by
whitespace or one of `; | & (`. Everything else is a literal `#`.

`--self-test` validates the model **against `bash` itself** rather than against its author:
each row is a constructed line with a sentinel appended, and the model's verdict must match
whether `bash` actually executes the sentinel. A model checked only against the intuition
that produced it is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies.

Exit status is INSTRUMENT health: `0` it ran, `2` a row failed.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SCAN_DIRS = ["docs/knowledge", "docs/decisions"]

FRONT_MATTER_RE = re.compile(r"\A---\r?\n(.*?)\r?\n---\r?\n", re.S)
WORD_START = " \t\n;|&("


def field(front_matter: str, key: str) -> str:
    m = re.search(rf"^{key}:\s*(.*?)(?=^\S|\Z)", front_matter, re.S | re.M)
    return m.group(1).strip() if m else ""


def cards() -> list[tuple[str, str]]:
    """Every fact card: a `.md` under the scan dirs with a non-empty `answers:`."""
    out = []
    for d in SCAN_DIRS:
        full = os.path.join(ROOT, d)
        if not os.path.isdir(full):
            continue
        for name in sorted(os.listdir(full)):
            if not name.endswith(".md"):
                continue
            rel = f"{d}/{name}"
            with open(os.path.join(ROOT, rel), encoding="utf-8") as fh:
                m = FRONT_MATTER_RE.match(fh.read())
            if m and field(m.group(1), "answers"):
                out.append((rel, m.group(1)))
    return out


def strip_outer_quotes(value: str) -> str:
    """The ONE transformation every consumer in this repository performs — no more.

    IT USED TO MODEL ONE QUOTING STYLE AND SILENTLY MIS-READ THE OTHER, and that is not a
    decision this repository ever made — it is an asymmetry `REVERIFY-EXECUTABILITY.3a`
    found by EXECUTING the corpus. A YAML **single-quoted** scalar kept its quotes, `bash`
    then removed them as ordinary quoting, and the whole multi-word command collapsed into
    **one word**: **20 of 160** fields, **all 20 exiting 127**, and **all 20 passing
    `bash -n`** — which is why no cheap predicate here could ever see them. Every census in
    this repository reads this function, so this function's model of the world *was* their
    blind spot.

    WHY THE READER MODEL ALREADY REQUIRED THIS. The double-quote strip exists because a
    human reading `reverify: "cmd"` pastes `cmd`, not `"cmd"`. The same human reading
    `reverify: 'cmd'` pastes `cmd`. `REVERIFY-EXECUTABILITY.1`'s separate ruling — that a
    `\\"` reaches `bash` literally, because nothing here applies YAML *unescaping* — is
    about **escapes inside** a scalar and is untouched: the double-quoted branch below still
    does no escape processing at all.

    AND THE SINGLE-QUOTED BRANCH IS COMPLETE RATHER THAN PARTIAL, which is why it can be
    written without reopening that ruling. YAML's single-quoted style has exactly one
    escape, `''` for a literal `'`, so *strip the pair and collapse the doubles* is the
    whole rule — measured as load-bearing on **2** of the 20 (`0010`, `0024`), whose
    commands read `printf ''module …''` and mean `printf 'module …'`.

    The pair must MATCH. An unbalanced leading quote is a malformed scalar, not a quoted
    one, and stripping it would invent a command nobody wrote.
    """
    s = value
    if s.startswith("'") and s.rstrip().endswith("'") and len(s.strip()) >= 2:
        s = s.strip()[1:-1].replace("''", "'")
        return s
    if len(s) >= 2 and s.startswith('"') and s.endswith('"'):
        return s[1:-1]
    return s


def scan(line: str):
    """The ONE tokenizer, yielding `(index, char, state, escaped)` for every character.

    `state` is the shell quoting context the character sits in — `"bare"`, `"single"`,
    `"double"`, or `"quote"` for a quote character that opens or closes a region.
    `escaped` is True for the character a backslash escaped.

    `comment_start` and the doubled-backslash census both need to know *what quoting
    region an index is in*, and that is one question. A second scanner answering it would
    be the shadow `0033` classifies, so both read this one — the `--self-test` rows below
    still validate the resulting boundary against `bash` itself.
    """
    i, n = 0, len(line)
    single = double = False
    while i < n:
        c = line[i]
        if c == "\\" and not single:
            state = "double" if double else "bare"
            yield i, c, state, False
            if i + 1 < n:
                yield i + 1, line[i + 1], state, True
            i += 2
            continue
        if c == "'" and not double:
            yield i, c, "quote", False
            single = not single
            i += 1
            continue
        if c == '"' and not single:
            yield i, c, "quote", False
            double = not double
            i += 1
            continue
        yield i, c, "single" if single else ("double" if double else "bare"), False
        i += 1


def comment_start(line: str) -> int | None:
    """Index of the `#` that begins the shell comment, or None — the shell's rule, not a
    substring search."""
    prev = ""
    for i, c, state, escaped in scan(line):
        if state == "quote":
            prev = c
            continue
        if escaped:
            prev = "x"
            continue
        if c == "\\":
            continue
        if c == "#" and state == "bare" and (prev == "" or prev in WORD_START):
            return i
        prev = c
    return None


def annotation(reverify: str) -> str | None:
    """The trailing comment region of a `reverify:` field, or None if it has none."""
    k = comment_start(strip_outer_quotes(reverify))
    return None if k is None else strip_outer_quotes(reverify)[k:]


def command_region(reverify: str) -> str:
    """The part the shell actually executes."""
    s = strip_outer_quotes(reverify)
    k = comment_start(s)
    return s if k is None else s[:k]


# ---------------------------------------------------------------------------
# The TREE-RESOLVED referent — added at `REVERIFY-EXECUTABILITY.6a`.
#
# WHY IT IS NOT A LIST OF COMMAND NAMES. `reverify_inert_leg_census.py` decided
# *"is there a command in this comment?"* with a hand-written alternation
# (`bash|python3|git|cargo|mdbook|for|env|./scripts/|[A-Z_]{4,}=`). That alternation is a
# PIN, and it went stale exactly the way `0114`'s amendment `.5c` says a pinned value does:
# it has no `grep`, no `perl`, no `sed`, no `rustup`, no bare `scripts/…` and no
# `./target/…`, so it silently missed real legs — measured, **4** of them — while firing on
# the ENGLISH words `for` and `git`.
#
# A referent the repository can RESOLVE is not a vocabulary. `src/config.rs` is a command's
# subject because `git ls-files` says the file is there, not because someone remembered to
# add a word. The set moves with the tree, so it cannot go stale in place.
# ---------------------------------------------------------------------------

_TRACKED: set[str] | None = None
SUBJECT_TOKEN = re.compile(r"[A-Za-z0-9_./~^-]+(?::[A-Za-z0-9_./-]+)?")


def tracked_paths() -> set[str]:
    """Every path `git ls-files` reports, memoised. Deterministic for a given tree."""
    global _TRACKED
    if _TRACKED is None:
        out = subprocess.run(["git", "-C", ROOT, "ls-files"], capture_output=True, text=True)
        _TRACKED = set(out.stdout.split())
    return _TRACKED


def invocation_subjects(text: str) -> list[str]:
    """Tokens in `text` that name something a command could be run ON.

    Two admissible shapes, and both are facts about the tree rather than about wording:
      * a token containing `/` that `git ls-files` resolves — including the `<rev>:<path>`
        half of a `git show HEAD~3:scripts/foo.sh`;
      * a token starting `./`, which is an explicit invocation whether or not the target is
        tracked (`./target/release/anvil` is built, not committed).

    THE `/` IS LOAD-BEARING AND IS NOT TIDINESS. Dropping it admits every root-level tracked
    filename — `MEMORY.md`, `COMMIT.md` — which decision prose mentions constantly, and the
    predicate goes straight back to reading vocabulary. Measured: it is what separates
    *"Then: git grep … -- CODEBASE_ANALYSIS.md"* (a leg) from *"Then read
    LIVE_DOCUMENT_SIZE_CONTAINMENT.md lines 204-213"* (an instruction to read a file). The
    first is recovered by the adjacency predicate that keeps its own alternation; the second
    must stay out.
    """
    found = []
    for token in SUBJECT_TOKEN.findall(text):
        token = token.rstrip(".,;:)'\"")
        if token.startswith("./"):
            found.append(token)
            continue
        candidate = token.split(":", 1)[1] if ":" in token else token
        if "/" in candidate and candidate in tracked_paths():
            found.append(candidate)
    return found


# (line-without-sentinel, expected comment index or None, what the row is for)
#
# THE DECLARED INDICES ARE NOT THE AUTHORITY AND MUST NOT BE READ AS ONE. Two of them were
# HAND-COUNTED WRONG on the first run of this file (off by one, in the column), and the rows
# went red while `bash` and the model agreed with each other — which is exactly the outcome
# that makes the bash leg load-bearing. The index is a readability aid; the sentinel is the
# experiment.
_ROWS = [
    ("echo A", None, "no hash at all"),
    ("echo A   # note", 9, "an ordinary trailing comment"),
    ("echo '#not a comment'", None, "a hash inside SINGLE quotes"),
    ('echo "#not a comment"', None, "a hash inside DOUBLE quotes"),
    ("echo \\#literal", None, "a BACKSLASH-escaped hash"),
    ("echo a#b", None, "a hash mid-word is not a comment"),
    ("sed -n 's/x/#/p' /dev/null   # real", 29, "a hash in a quoted sed script, then a real one"),
    ("echo A;# note", 7, "a hash right after a semicolon IS a word start"),
    ("echo '#' \"#\"   # real", 15, "quoted hashes first, then the real comment"),
    ("echo A | grep -c . # note", 19, "after a pipe stage"),
]


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:62s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    # Every row is checked TWICE: the model's index against the declared one, and the
    # model's VERDICT against what bash actually does with a sentinel appended.
    for line, want, why in _ROWS:
        got = comment_start(line)
        probe = line + "; echo SENTINEL"
        out = subprocess.run(["bash", "-c", probe], capture_output=True, text=True)
        bash_ran_tail = "SENTINEL" in out.stdout
        model_ran_tail = got is None          # a comment would swallow the sentinel
        row(f"{why}", got == want and bash_ran_tail == model_ran_tail,
            f"model={got} declared={want} bash-ran-tail={bash_ran_tail}")

    live = cards()
    row("the live corpus parses and is not empty", len(live) >= 100, f"{len(live)} cards")

    # The disagreement this module exists for must be non-zero on the live corpus, or the
    # module is solving a problem that is not there and the claim at .7 is wrong.
    naive_ne = 0
    for _, fm in live:
        rv = field(fm, "reverify")
        if not rv:
            continue
        s = strip_outer_quotes(rv)
        if comment_start(s) != (s.find("#") if "#" in s else None):
            naive_ne += 1
    row("the naive first-# split really does disagree on the live corpus", naive_ne > 0,
        f"{naive_ne} field(s)")

    # --- the tree-resolved referent (REVERIFY-EXECUTABILITY.6a) -------------------------
    # Each row asserts the predicate is reading the TREE, not a word list.
    row("R1 a tracked path with a slash IS a subject",
        invocation_subjects("then: bash scripts/hygiene.sh") == ["scripts/hygiene.sh"],
        f"{invocation_subjects('then: bash scripts/hygiene.sh')}")
    row("R2 a `<rev>:<path>` reference resolves through the colon",
        invocation_subjects("git show HEAD~3:scripts/hygiene.sh") == ["scripts/hygiene.sh"])
    row("R3 a `./` invocation is a subject even when NOT tracked",
        invocation_subjects("./target/release/anvil --help") == ["./target/release/anvil"],
        "target/ is built, not committed")
    row("R4 a path-shaped token that does NOT resolve is not a subject",
        invocation_subjects("bash scripts/no_such_script_here.sh") == [])
    row("R5 a ROOT-LEVEL tracked filename is not a subject (the vocabulary trap)",
        invocation_subjects("Then read LIVE_DOCUMENT_SIZE_CONTAINMENT.md lines 204-213") == [],
        "no slash ⇒ prose mentions of MEMORY.md/COMMIT.md cannot fire it")
    row("R6 ordinary English names no subject",
        invocation_subjects("written unconditionally for every non-projected CaseMux") == [],
        "the words `for` and `git` are what the pinned alternation fired on")
    row("R7 the tracked set is the real one and is not empty",
        len(tracked_paths()) > 100 and "scripts/reverify_field.py" in tracked_paths(),
        f"{len(tracked_paths())} tracked path(s)")

    # Q1–Q4 — THE QUOTING BRANCH `REVERIFY-EXECUTABILITY.15` ADDED. Each row holds one half
    # of a property whose OTHER half is a way to break the corpus, so none of them can pass
    # for a function that simply strips more.
    row("Q1 a matched single-quoted scalar loses its quotes",
        strip_outer_quotes("'cargo run -- --seed 1'") == "cargo run -- --seed 1")

    # Q2 — the YAML escape for a literal quote. Measured load-bearing on 2 of the 20:
    # `printf ''module …''` MEANS `printf 'module …'`, and without the collapse the command
    # changes meaning rather than merely looking odd.
    row("Q2 the YAML `''` escape collapses to one quote",
        strip_outer_quotes("'printf ''module m;'' > f'") == "printf 'module m;' > f")

    # Q3 — THE ROW THAT KEEPS `.1`'s RULING INTACT. A double-quoted scalar must still lose
    # only its quotes and keep every escape verbatim; if this branch started unescaping, the
    # finding `.1` published would be silently reversed.
    row("Q3 a double-quoted scalar is unchanged, escapes and all",
        strip_outer_quotes('"grep -c \\"x\\" f"') == 'grep -c \\"x\\" f')

    # Q4 — an UNBALANCED leading quote is a malformed scalar, not a quoted one. Stripping it
    # would invent a command nobody wrote, so the pair must match.
    row("Q4 an unbalanced single quote is left alone",
        strip_outer_quotes("'echo unterminated") == "'echo unterminated"
        and strip_outer_quotes("echo x'") == "echo x'")

    row("Q5 a final shell argument keeps its quotes in a plain field",
        strip_outer_quotes('printf "%s\\n" "two words"') == 'printf "%s\\n" "two words"')
    row("Q6 a double quote without a matching outer quote is left alone",
        strip_outer_quotes('"echo unterminated') == '"echo unterminated'
        and strip_outer_quotes('"') == '"')

    print(f"reverify_field --self-test: {passed} passed, {failed} failed")
    return 0 if failed == 0 else 2


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else
             (print(__doc__) or 0))
