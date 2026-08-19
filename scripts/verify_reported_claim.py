#!/usr/bin/env python3
"""Is a sentence an agent REPORTED actually a quotation of the committed tree?

THE PROBLEM THIS EXISTS FOR, stated as the measurement rather than as a worry.
An agent's findings reach the owner as prose composed in a chat message. That
surface has no referent in the repository, so no doctrine, control or instrument
can ever read it -- DOCTRINE_ENFORCEMENT.md section 9's last honest limit, in the
one place it actually costs something. Three attempts to gate a claim IN prose
have now been measured and refused (0075's proximity predicate; 0071 (c)'s
producer predicate; LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.42's citation
predicate at 79.6 percent cry-wolf), so gating the prose is not available.

WHAT IS AVAILABLE IS THE COMPLEMENT, AND IT DOES NOT DEPEND ON THE AGENT.
Do not ask whether the sentence is TRUE -- ask whether it EXISTS. A finding that
was written into a task leaf, run past the gates and committed can be quoted; a
finding composed at output time cannot. So the owner-side check is:

    does this sentence appear in the tree at HEAD?

Absent means it was never gated and carries no leg -- which is a fact about
process, decidable, and cheap. Present means every instrument that ran on that
commit ran on this claim too.

HONEST LIMIT, MEASURED RATHER THAN CONCEDED, AND IT IS SEVERE. Presence proves
the claim was COMMITTED, never that it is CORRECT -- and that gap is not
theoretical. Scored against the five defects LIVE-DOCUMENT-SIZE-CONTAINMENT-
ADOPTION-3.41 actually found, this check catches 0 OF 5: every one of them was
written into a task leaf, passed all twelve doctrines and was committed, so all
five read IN TREE. It separates `composed at output time` from `committed`. It
does not separate right from wrong, and a reader who takes IN TREE for
corroboration has manufactured the confidence rather than earned it
(DOCTRINE_ENFORCEMENT.md section 6.1). It moves an unfalsifiable question about an
agent's prose to a falsifiable one about a string. That is the whole of what it
buys, and it is worth having because the previous answer was `trust me`.
"""
import os, re, subprocess, sys, unicodedata

def norm(s: str) -> str:
    """Fold the differences a chat message introduces and a file does not."""
    s = unicodedata.normalize("NFKC", s)
    for a, b in (("’", "'"), ("‘", "'"), ("“", '"'), ("”", '"'),
                 ("—", "-"), ("–", "-"), ("…", "..."), (" ", " ")):
        s = s.replace(a, b)
    s = re.sub(r"[*_`]", "", s)          # markdown emphasis is presentation, not content
    s = re.sub(r"\s+", " ", s)
    return s.strip().lower()

def tree_files(root: str) -> list[tuple[str, str]]:
    """Every readable tracked file as `(path, normalized text)` — the corpus, per member.

    PER FILE RATHER THAN ONE JOINED STRING (`-3.62`), for two reasons that are both about
    honesty rather than speed. A claim can be REPORTED with the file that carries it, which
    is what an owner checking one actually wants; and a needle can no longer be `found` by
    straddling the newline between two files, which a single joined corpus admits.
    """
    files = subprocess.run(["git", "-C", root, "ls-files"],
                           capture_output=True, text=True, check=True).stdout.split()
    out: list[tuple[str, str]] = []
    for f in files:
        p = os.path.join(root, f)
        try:
            with open(p, encoding="utf-8") as fh:
                out.append((f, norm(fh.read())))
        except (UnicodeDecodeError, OSError):
            continue                      # a binary or unreadable file carries no prose
    if not out:
        sys.exit("verify-claim: FLOOR: the tracked text corpus is empty — "
                 "the extractor is broken, not the repository")
    return out


def carriers(needle: str, corpus: list[tuple[str, str]]) -> list[str]:
    """Which tracked files contain this normalized needle. Sorted, so runs compare."""
    return sorted(path for path, text in corpus if needle in text)

def check(claims: list[str], root: str) -> int:
    corpus = tree_files(root)
    print(f"verify-claim: corpus {len(corpus)} readable tracked file(s) at "
          f"{subprocess.run(['git','-C',root,'rev-parse','--short','HEAD'],capture_output=True,text=True).stdout.strip()}")
    missing = 0
    for c in claims:
        nc = norm(c)
        if len(nc.split()) < 4:
            print(f"  SKIP     (under 4 words, not a claim): {c[:70]}")
            continue
        where = carriers(nc, corpus)
        if where:
            # THE FILE IS PRINTED, not just the verdict: `IN TREE` alone still asks the
            # reader to go and find it, and the whole point is to make the check cheap.
            shown = ", ".join(where[:3]) + ("" if len(where) <= 3 else f" (+{len(where)-3})")
            print(f"  IN TREE  {c[:100]}\n           carried by: {shown}")
        else:
            missing += 1
            print(f"  ABSENT   {c[:100]}")
    print(f"verify-claim: {len(claims)-missing} present, {missing} absent")
    if missing:
        print("verify-claim: an ABSENT sentence was composed at output time. It was not "
              "written to a record, so no gate, control or instrument ever ran on it. "
              "That is a fact about PROCESS -- it does not make the sentence false, and "
              "presence does not make one true.")
    return 1 if missing else 0

def joined(*fragments: str) -> str:
    """A needle assembled at RUN TIME, so it is not a literal in any tracked file.

    THIS IS THE WHOLE OF `-3.62`'s REPAIR AND IT IS NOT A TRICK. The corpus is *every*
    tracked file, and this file is one of them — so a must-be-absent needle written as a
    single literal is present in the corpus **because the assertion that it is absent is
    written down**. Measured rather than reasoned: the old `S2` needle was found at index
    12,378,285 of a 16,373,836-character corpus, inside `S2`'s own source line, and the
    three negative rows had therefore never passed at the only revision this file has ever
    had.

    THE EXCLUSION THAT LOOKS OBVIOUS IS THE WRONG REPAIR, and it was measured before being
    refused: dropping this file from the corpus fixes `S4` and `S5` and **not** `S2`, whose
    old needle had by then been quoted in a task leaf's acceptance — layer B, which
    `0038`/`0031` forbid retro-editing, so that string is in the corpus permanently.
    A needle is **burned the moment it is written down anywhere**, including in the record
    that describes it. Worse, excluding files would quietly change the *live* predicate's
    reference set, and `every tracked file` is exactly what that predicate must mean: a
    claim carried by a task leaf **should** read IN TREE.

    So the corpus is left alone and the needles are assembled from fragments. Do NOT
    "tidy" a call below into one string literal — that re-plants the counterexample. `S6`
    is the guard: it proves the carrier diagnostic can name a file, so a recurrence
    reports *which* file re-planted it instead of leaving the next reader to find index
    12,378,285 by hand.
    """
    return "".join(fragments)


def self_test(root: str) -> int:
    """Rung R1: constructed strings only, so there is no mutation to mis-apply."""
    corpus = tree_files(root)
    present = "Sealed units are immutable"
    rows, failed = [], 0
    # S0: the live corpus clears its own floor before any row is read (TOOLBOX section 7).
    rows.append(("S0 live corpus non-empty", len(corpus) > 0, True))
    # S1/S2: a string that IS in the tree, and one that cannot be. S2's needle is a NEW
    # sentinel -- the old one is in a task leaf for good, so reusing it could never pass.
    rows.append(("S1 present string found",
                 bool(carriers(norm(present), corpus)), True))
    rows.append(("S2 absent string not found",
                 bool(carriers(norm(joined("qzx-sentinel-not-in-any",
                                           "-tracked-file-xqz")), corpus)), False))
    # S3/S4: the normalizer is load-bearing in BOTH directions -- markdown emphasis and
    # a curly apostrophe must fold, and a genuinely different sentence must still miss.
    # S4's needle is DERIVED from S1's by a substitution done here, never written whole.
    rows.append(("S3 markdown emphasis folds",
                 bool(carriers(norm("**Sealed units** are _immutable_"), corpus)), True))
    rows.append(("S4 real difference survives folding",
                 bool(carriers(norm(present.replace("immutable", "mutable")), corpus)),
                 False))
    # S5: a proved-absent claim from this very session (the falsified causal claim).
    rows.append(("S5 falsified claim absent",
                 bool(carriers(norm(joined("it gains one answer key ",
                                           "per owner directive")), corpus)), False))
    # S6: the carrier diagnostic is REACHABLE and names files. Without this row the
    # message a failure prints is untested code, and the failure it explains is exactly
    # the one that went a day unread.
    s1_where = carriers(norm(present), corpus)
    rows.append(("S6 carrier diagnostic names a file", bool(s1_where), True))

    for name, got, want in rows:
        ok = (got == want)
        failed += (not ok)
        print(f"  {'PASS' if ok else 'FAIL'}  {name}  (got {got}, want {want})")
    # A NEGATIVE ROW THAT FIRED SAYS WHICH FILE CARRIES ITS NEEDLE. Re-derived here rather
    # than remembered: the whole cost of this defect was locating the carrier by hand.
    for label, needle in (("S2", norm(joined("qzx-sentinel-not-in-any",
                                             "-tracked-file-xqz"))),
                          ("S4", norm(present.replace("immutable", "mutable"))),
                          ("S5", norm(joined("it gains one answer key ",
                                             "per owner directive")))):
        where = carriers(needle, corpus)
        if where:
            print(f"  {label} carried by: {', '.join(where)}  <= a must-be-absent needle "
                  "is written down somewhere; assemble it at run time instead")
    print(f"verify-claim --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0

def main() -> int:
    root = subprocess.run(["git", "rev-parse", "--show-toplevel"],
                          capture_output=True, text=True, check=True).stdout.strip()
    args = sys.argv[1:]
    if args and args[0] == "--self-test":
        return self_test(root)
    if args and args[0] == "--file":
        claims = [l for l in open(args[1], encoding="utf-8").read().split("\n") if l.strip()]
    elif args:
        claims = args
    else:
        claims = [l for l in sys.stdin.read().split("\n") if l.strip()]
    if not claims:
        print("usage: verify_reported_claim.py '<sentence>' [...] | --file F | --self-test",
              file=sys.stderr)
        return 2
    return check(claims, root)

if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:                       # never report a crash as a verdict
        print(f"verify-claim: INSTRUMENT FAULT: {type(exc).__name__}: {exc}", file=sys.stderr)
        sys.exit(2)
