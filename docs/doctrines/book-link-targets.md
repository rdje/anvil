# `BOOK-LINK-TARGETS`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is
`scripts/check_book_link_targets.sh`.

## What it proves

every markdown link target in `book/src` resolves to a real file **inside** `book/src` —
decision `0046` (`BOOK-LINK-INTEGRITY.3`). **mdBook rewrites every `.md` target to
`.html`**, so `[USER_GUIDE.md](../../USER_GUIDE.md#…)` renders as `../../USER_GUIDE.html`,
which does not exist: **alive on GitHub, dead in the rendered book** — the surface the owner
reviews — and **`mdbook build` exits `0` on it**. **The ESCAPE half is the load-bearing one,
and the obvious check misses it:** *"does the link target exist?"* **passes this very
defect**, because `../../USER_GUIDE.md` *does* exist; what is broken is a rendered target
that leaves the build dir. So the check tests **escape first, existence second**.
**Source-level, therefore portable:** it needs no `mdbook` — the tool ANVIL does not vendor,
whose absence would make a rendered-output check *skip on a fresh clone*, the exact failure
`USER-GUIDE-CLI-TABLE-SHADOW.3` rejected for `anvil --help`. **Count-floored with a DERIVED
floor, not a fitted one:** `SUMMARY.md` must link every chapter for mdBook to render it, so
the book structurally cannot hold fewer than *(chapters − 1)* links; the floor self-adjusts
as chapters are added and today's real count clears it ~8×. Neutering the extractor makes it
**fail on the floor** rather than pass vacuously. **The extractor is whole-file, not
line-wise, and that is measured rather than stylistic:** a markdown link's *text* may wrap
across a newline — **2** such links exist in this book — and the first draft, scanning line
by line, **silently skipped them**; a wrapped link that escaped would have sailed through.
Proven load-bearing by reverting the fix: line-wise **misses** a wrapped escape (exit 0)
where whole-file **catches** it. *(It took three attempts to run that control — the first
two mutations silently failed to apply and the check "passed", exactly the `.7` trap of a
control that never ran.)* **Fence-aware**, and proven so both ways: a dead link inside a ```
fence is an example and stays silent, and the same tree **fails** once the fence mask is
neutered. **Not scope-aware, deliberately** — link integrity is a property of the *tree*,
like `README-GROWTH`'s: a dead link can arrive by revert, by merge, or by a rename in a
commit that never touches the linking file. **Anchors are deliberately OUT of scope, stated
rather than implied** (§9): resolving a `#fragment` at source level means reimplementing
mdBook's heading slugifier, and a wrong slug model cries wolf — while the anchor class was
*measured* empty at `.1` (**0** dead of **71** authored / **1136** rendered,
negative-controlled). That is a claim about present risk, not permanent immunity. **A
doctrine rather than an assertion inside an existing one:** `TABLE-RENDER-FIDELITY` owns
table well-formedness, `ENUMERATION-PARITY` owns declared list pairs — its book pair holds
`SUMMARY.md` against the chapter files, i.e. which chapters are **linked**, never whether a
link **resolves** — and the rest own file size, staging, paths and citations. The subject is
unowned, so this is the first mechanism, not a second
