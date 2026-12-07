# Unfinished-record census

Run `python3 -B scripts/hanging_item_census.py` to see candidate counts for
each task part and numbered decision, with the largest counts first. The
census reads the committed revision selected by `--revision`, which defaults
to `HEAD`. Add `--json` for each candidate's source, line, text and references.
Run `--self-test` to check the constructed record and parser cases.

A candidate is a prose block that matches a stated marker such as “not done”
or “follow-up,” an entry under Open Questions, or an entry under Honest limits
in a numbered decision. Wrapped list text stays with its entry. Metadata,
fenced examples and standalone empty entries are excluded. The scan recognizes
canonical leaf IDs and backticked abbreviations within the same task part.

| Class | Meaning |
| --- | --- |
| `open-reference` | The block cites a recognized leaf with a nonterminal status. |
| `terminal-reference` | It cites a recognized leaf with a terminal status and cites no recognized nonterminal leaf. |
| `unresolved-reference` | It has a leaf-shaped reference that the selected revision cannot resolve to a leaf. |
| `no-reference` | It contains no recognized leaf reference syntax. |

The class describes the reference in the block. Check the surrounding record
and later evidence before deciding whether work remains. For the sample at
`57360955`, sort each of the three source groups by path and line. For each
group of `n` blocks, read zero-based indices `(2 * i + 1) * n // 16` for `i`
from `0` to `7`. Eight of the 24 selected blocks state a concrete future action
or unanswered question. This sample measures the text's specificity. Later
closure and unrecognized phrasing require separate review.
