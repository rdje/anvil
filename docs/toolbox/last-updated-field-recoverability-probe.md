# `scripts/last_updated_field_recoverability_probe.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**whether a one-value metadata field is holding anything the repository could not get
elsewhere** — the rule-5 duplicate proof for `docs/tasks/`'s `- Last updated:` field, whose
contract asks for a *date* and which carries a completion journal. Five widening corpora,
ordered by **where the contract says the content belongs** rather than by convenience:
`none` (the rung-R1 endpoint, floored — it must cover nothing), the file's own `##
Verification Log` + `## Commit Log`, the rest of the same file, commit bodies matching the
tree id, then every tracked file with **the subject excised from each member**, since a
surface that covers itself makes the residue 0 by construction. Reports an **anatomy**
(identifier / numeric / prose), because a percentage answers *how much* and only the anatomy
answers *what would be lost* — `.8a` read 37.1 % and concluded *seal*, `.8a2` bucketed the
same residue and reversed it. **Its residue is an UPPER BOUND and the reason is worth
knowing before you read one:** `words()` matches `[a-z0-9_]+`, so an identifier like
`pinned_magnitudes` tokenizes **whole** and a bare plural inside it never matches — which is
exactly how `.16b3b`'s single surviving word turned out to be a tokenization artifact rather
than a fact ([`0063`](../decisions/0063-a-one-value-field-is-not-a-completion-journal.md))

## Output

the five-layer residue table, the anatomy of what survives, and the least-recoverable fields
with their byte and chain-link counts. **Candidates, not a verdict** — exit `2` means a
floor tripped and the numbers mean nothing
