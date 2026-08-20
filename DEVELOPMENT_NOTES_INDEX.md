# Development-notes section index

<!-- GENERATED FILE — DO NOT EDIT.
     Source:     DEVELOPMENT_NOTES.md (via `docs/live-doc-registry.json`'s part selector)
     Regenerate: python3 scripts/gen_dev_notes_index.py
     Verify:     python3 scripts/gen_dev_notes_index.py --check
     Gated by:   ENUMERATION-PARITY (scripts/check_enumeration_parity.sh) -->

**What completeness means here.** This file is the *complete* front door of
[`DEVELOPMENT_NOTES.md`](DEVELOPMENT_NOTES.md) — a **generated index naming its reproducible
source**, the second of the three proofs
[`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](LIVE_DOCUMENT_SIZE_CONTAINMENT.md) accepts. Every one
of the ledger's 312 sections is named here or in a shard below. The member set is the
registry's own part selector ([`docs/live-doc-registry.json`](docs/live-doc-registry.json))
re-run against the file, so this index cannot fall behind the ledger without failing a gate.

**What it is not.** Not a summary and not a second copy of any entry: one identity row per
section, holding the heading its author wrote and nothing else. Open the ledger for the
rationale — that is the only place it lives.

**How to reach one section.** The key is the heading's own ISO date — `YYYY`, then `MM`,
then `DD` — for the dated entries `COMMIT.md` step 4 mandates, and the single key `undated`
for the early-era topical sections that predate that convention. So the levels below read
chronologically, and `undated` is a closed, shrinking bucket. Descend by those tokens and
scan the shard you land on. **Do not bookmark a shard path:** the split is a pure
recomputation, so a path moves when a node divides.

## Sections (312)

One entry per top-level trie node. The section names themselves are in the shards, in the
same `- Section: ` syntax, and `ENUMERATION-PARITY` holds the union of every fenced set
against [`DEVELOPMENT_NOTES.md`](DEVELOPMENT_NOTES.md)'s own headings at exact parity in
both directions.

- **2026** → [2026](DEVELOPMENT_NOTES_INDEX-shards/2026.md) · 291 section(s)
- **undated** → [undated](DEVELOPMENT_NOTES_INDEX-shards/undated.md) · 21 section(s)
