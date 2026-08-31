# `scripts/gen_dev_notes_index.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**the ledger's front door, which did not exist and could not have been a list.**
`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` requires a `rolling_ledger` to carry a *bounded index*,
and `DEVELOPMENT_NOTES.md` had **none** of the doctrine's three completeness forms — its
only declared reader route was `SESSION_BOOTSTRAP.md`'s Tier-3 *grep by topic*, a route and
not a contract. This generates `DEVELOPMENT_NOTES_INDEX.md` plus a trie of bounded shards:
one `- Section: ` row per top-level heading and **nothing else** — no summary, no body, no
date re-statement. **A flat list was never available:** the barest rendering of the 300
headings is **35,378 B** against a **32,768 B** one-call bound, so this surface is sharded
from its first commit. The key is `0090`'s ruled boundary — the heading's own ISO date, read
at **either edge** of the heading, then `undated` for the sections carrying no date at all —
so the levels read **chronologically** for every dated section, in whichever of the ledger's
two written conventions it was recorded. **It read only the LEADING edge until
`DEV-NOTES-INDEX-DATE-SEAM.2`**, and this sentence said `undated` held *the pre-convention
sections*: measured at that tree's `.0`, **78 of that bucket's 89 members carried a date**,
**68** of them from `2026-08` alone. A heading that looks dated at an edge the key cannot
read is now a **hard floor** here rather than a silent arrival in `undated`; requiring a date
at all was **refused** — `COMMIT.md` step 4 mandates none, and minting that rule is the
owner's call. Member
set is the registry's own part selector executed by `live_doc_inventory._parts`, which is
what makes `0091`'s ruled re-depth a regeneration. `--check` is the whole-file freshness
predicate; the gate is `ENUMERATION-PARITY` pair 10

## Output

the written path with its section count, or a named drift in three directions — missing,
stale, differing
