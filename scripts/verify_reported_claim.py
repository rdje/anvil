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

def tree_text(root: str) -> tuple[str, int]:
    files = subprocess.run(["git", "-C", root, "ls-files"],
                           capture_output=True, text=True, check=True).stdout.split()
    blobs = []
    for f in files:
        p = os.path.join(root, f)
        try:
            with open(p, encoding="utf-8") as fh:
                blobs.append(norm(fh.read()))
        except (UnicodeDecodeError, OSError):
            continue                      # a binary or unreadable file carries no prose
    if not blobs:
        sys.exit("verify-claim: FLOOR: the tracked text corpus is empty — "
                 "the extractor is broken, not the repository")
    return "\n".join(blobs), len(blobs)

def check(claims: list[str], root: str) -> int:
    corpus, n = tree_text(root)
    print(f"verify-claim: corpus {n} readable tracked file(s) at "
          f"{subprocess.run(['git','-C',root,'rev-parse','--short','HEAD'],capture_output=True,text=True).stdout.strip()}")
    missing = 0
    for c in claims:
        nc = norm(c)
        if len(nc.split()) < 4:
            print(f"  SKIP     (under 4 words, not a claim): {c[:70]}")
            continue
        if nc in corpus:
            print(f"  IN TREE  {c[:100]}")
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

def self_test(root: str) -> int:
    """Rung R1: constructed strings only, so there is no mutation to mis-apply."""
    corpus, n = tree_text(root)
    rows, failed = [], 0
    # S0: the live corpus clears its own floor before any row is read (TOOLBOX section 7).
    rows.append(("S0 live corpus non-empty", n > 0, True))
    # S1/S2: a string that IS in the tree, and one that cannot be.
    rows.append(("S1 present string found", norm("Sealed units are immutable") in corpus, True))
    rows.append(("S2 absent string not found", norm("zqx not a real repository sentence qzx") in corpus, False))
    # S3/S4: the normalizer is load-bearing in BOTH directions -- markdown emphasis and
    # a curly apostrophe must fold, and a genuinely different sentence must still miss.
    rows.append(("S3 markdown emphasis folds", norm("**Sealed units** are _immutable_") in corpus, True))
    rows.append(("S4 real difference survives folding",
                 norm("Sealed units are mutable") in corpus, False))
    # S5: a proved-absent claim from this very session (the falsified causal claim).
    rows.append(("S5 falsified claim absent",
                 norm("it gains one answer key per owner directive") in corpus, False))
    for name, got, want in rows:
        ok = (got == want)
        failed += (not ok)
        print(f"  {'PASS' if ok else 'FAIL'}  {name}  (got {got}, want {want})")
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
