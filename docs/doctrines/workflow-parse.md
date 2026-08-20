# `WORKFLOW-PARSE`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is `scripts/check_workflow_parse.sh`.

## What it proves

every tracked `.github/workflows/*` and `action.yml` **parses**, and carries at least one
document whose root is a mapping — `CI-GATE-HEALTH.7`, gating the class `.2` repaired. **Why
it exists, measured rather than imagined:** a plain (unquoted) YAML scalar may not contain a
colon followed by a space, so an ordinary one-line `run: echo "… skipped clean: no
downstream tools"` aborts the **whole document**. It is idiomatic shell, correct English,
and visually unremarkable; only a parser sees it. That line landed `2026-06-21` and the
workflow **had never once parsed** when `CI-GATE-HEALTH.1` found it **seven weeks** later —
and GitHub's only tell is oblique: it lists an unreadable workflow under its **path**
instead of its `name:` key, which is the fallback for a file whose own name it cannot read.
**Nothing in this repository opened `.github/workflows/` with a parser**; the gate that
would have caught it is CI, and CI is the thing that could not start — §9's conceded limit,
live. **It mints no policy**, which is what makes it registrable without an owner directive:
it does not decide how work is done or what CI must cover, only that a file the enforcement
architecture DEPENDS ON can be read at all. The subject is **unowned** — none of the ten
doctrines above opens that directory — so this is the first mechanism, not a second. **The
parser choice is settled, not discovered:** python3 here has no pyyaml (measured), ruby
ships psych on macOS and `ubuntu-latest`, and `Psych.parse_stream` is used rather than a
load because it builds the node tree and constructs no objects — a pure syntax verdict that
cannot trip over a tag, an alias depth or a safe-load policy, and that reads every document
rather than the first. **A missing parser is a HARD FAILURE, never a skip**, the same choice
`verify_changes_archive.sh` makes when no digest tool is present; a check that degrades to
*"the file exists"* proves nothing, and degrades exactly on the fresh clone where a backstop
matters most. **The mapping assertion is anti-vacuity, not schema validation:** an EMPTY
file parses perfectly into zero documents, so *"did it parse?"* alone would pass a file
carrying no workflow at all. **Count-floored on a derived floor** — every file `git
ls-files` reports must return a verdict, and an empty list fails. **Not scope-aware,
deliberately**, like `README-GROWTH` and `BOOK-LINK-TARGETS`: an unparseable workflow can
arrive by revert or by merge, in a commit that never touches `.github/`.
**Negative-controlled on a constructed fixture** (`0047` rung R1) by
`scripts/control_workflow_parse.sh`, whose 13 rows replay the real `2026-06-21` line, assert
the near-misses silent (the block-scalar repair, a quoted value, a colon with no following
space, the `on:` key YAML 1.1 reads as boolean true, a multi-document file), and prove the
missing-parser path fails **loudly and by name**. **Honest limit, stated rather than
discovered later:** this proves the document is parseable — not that the job passes, that
the schema is valid, or that CI ran. It narrows the class of defects that can stop CI
**starting**, and says nothing about a gate that runs and whose verdict nobody reads, which
is `CI-GATE-HEALTH.8`'s subject
