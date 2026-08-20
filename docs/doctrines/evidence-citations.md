# `EVIDENCE-CITATIONS`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is
`scripts/check_evidence_citations.sh`.

## What it proves

every cited evidence bank is either **digest-backed** (a schema-valid
`docs/evidence/<bank>.md`) or explicitly classified in `docs/evidence/INVENTORY.md` —
decision `0030` + its `2026-07-30` amendment. Three buckets, **fail-closed**: an
unclassified `anvil-<name>` token is a breach. **§1 (grandfathered) is pinned by entry count
and membership SHA-256** because it is a historical fact — the banks that existed before
`0030` — so it cannot grow; unpinned it would be the escape hatch that makes the doctrine
decorative. §2 (not-evidence: binaries, directories, prose) is unpinned because ANVIL's
vocabulary legitimately grows. The check **classifies rather than pattern-matches**: after
`VOLUME-DATA-LOCALITY.5` removed the `/tmp/` prefix, no lexical rule separates a bank name
from a binary name, and a guessing gate can only fail by ignoring a real bank or crying wolf
on prose
