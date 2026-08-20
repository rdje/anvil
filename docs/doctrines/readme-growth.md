# `README-GROWTH`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is `scripts/check_readme_growth.sh`.

## What it proves

`README.md` stays a **landing page**: within the reviewed line **and** byte caps, with the
project-owned `README_POLICY.md` present beside it. Owner directive `2026-07-30` (*"make
sure README.md doesn't grow, grow and grow"*), recorded in the project-owned
`README_POLICY.md` and designed at decision `0036`. Cited by owner+date, not by a harness
bootstrap file: this rule binds every author and is enforced at git level
(`README-POLICY-PROVENANCE.1`). **Why a cap and not a style rule:** the growth was
*structural* — the workflow asked every new knob for a README bullet, so the file reached
**1771 lines / 122,767 bytes**, 92 % of it a lossy copy of `docs/decisions/`, `book/src/`,
`USER_GUIDE.md` and `ROADMAP.md`. A review habit cannot hold that back; a number that fails
the commit can. **Why both caps:** they catch different bloat, measured at
`README-POLICY-ADOPTION.2` — the surviving landing page was 10,297 bytes across 141 lines,
so the projected file sat at 74 % of the *line* cap while already exceeding the *byte* cap;
prose density is the hidden variable (118 B/line for a numbered list vs 57 for a path list).
**The caps are derived, not chosen to fit** — decision `0036` §(c) took them from what
survived the audit and set them deliberately **below** `README_POLICY.md`'s illustrative
`300`/`16,384`, which against a 141-line survivor would leave 60 % room to regrow into. The
check is authoritative and the policy document **cites** it rather than restating the
numbers (decision `0033`: a number beside the thing that defines it is one more copy of it).
**Not scope-aware, deliberately:** landing-page size is a property of the tree, not of a
change, so a commit that does not touch `README.md` is still checked — otherwise an over-cap
README could arrive via a revert or a merge and never be re-examined. Fails with a **routing
hint** naming the canonical home per kind; raising a cap is not a fix and requires a new
decision record stating that the landing-page contract itself expanded
