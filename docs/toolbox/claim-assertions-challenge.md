# `scripts/claim_assertions.py --challenge`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this mode's one-line summary and its invocation. The default mode — the assertions
themselves — is [`claim-assertions.md`](claim-assertions.md).

## What it pinpoints

**a published claim that nobody answered, in a population the author did not get to
choose.** `CLAIM-SHAPE-SHADOW-RUN.2a` built a process-separated challenger and it covered
the **narrowest** of the owner's functions: the author chose which 10 of 19 captured claims
to convert and wrote each test, while the owner chose nothing and asked about everything at
once. *A challenger examining only what its author nominated cannot catch what the author
did not nominate* — measured at `.2b1` as **7 of 20** captured `(round, claim)` pairs
carrying neither an assertion nor a recorded refusal, in a registry that looked complete.

**THE TARGET IS THE TRIGGER AND THE OBLIGATION, NOT THE JUDGEMENT.** The owner stated their
own role — *"an independent process that has no idea of your internals … just to ask you
questions … once your claims or findings have been made"* — and what made those questions
work is not insight. A **content-free** trigger, arriving **after** the claim, forces the
claiming party to look; every re-derivation was the agent's. So this mode needs three
properties and no intelligence:

| Property | What it buys | How it is structural rather than argued |
| --- | --- | --- |
| **after the fact** | nothing can be anticipated while the claims are being written | the rounds are landed, immutable revisions |
| **content-free** | it cannot be satisfied by addressing what it points at | the join is over **identity keys**; no code path reads what a claim says |
| **enumerates itself** | the author's selection stops being the population | the fires come from `claim_shape_census.py --range`, re-run per round |

**PARITY IS ASSERTED IN BOTH DIRECTIONS**, the shape `ENUMERATION-PARITY` already holds for
declared enumerations. An enumerated fire with no answer is a breach — **silence stops being
an option**. An answer naming an identity the population does not contain is a breach too: a
registry that has drifted off the population is not parity either.

**AN ANSWER IS AN ASSERTION OR A RECORDED REFUSAL, AND AN EMPTY CELL IS NEITHER.** The
non-convertible bucket is not a footnote here — it is where a claim goes when no
re-derivation settles it, and it must carry its reason.

**THE IDENTITY KEY IS `path:line#ordinal`, STORED ONCE.** The ordinal separates fires that
share a line: `docs/tasks/CLAIM-SHAPE-SHADOW-RUN.md:113` carries two, **both** marked
`impossible`, so neither `path:line` nor the marker can tell them apart. Storing path, line
and ordinal as separate fields beside a printable site would be the same fact twice
([`0033`](../decisions/0033-shadow-enumeration-classification.md)).

**AND THE PAIR/CLAIM ARITHMETIC FALLS OUT OF THE JOIN INSTEAD OF BEING TYPED.** `.1b2` found
*20 `(round, claim)` pairs, 19 distinct sentences* **by hand** while re-formatting the
ledger — and that mattered, because it meant `.1`'s cumulative minimum of 20 was short by
one and a reader taking the round totals at face value would have scored a criterion that
had not been reached. A number found by hand once is a number nothing re-derives. This mode
prints both, derived, on every run.

## What it does NOT cover, with its size

**The class with no truth value is reported and covered by nothing.** `.2b`'s acceptance
forbids claiming coverage of it by any assertion mechanism, so the count is printed beside
the parity verdict and left as prose: measured `2026-08-31`, **3 of 19** enumerated claims
are answered by a recorded refusal — a design premise, a normative thesis, and a definition
carrying a normative consequence.

**The wider class is larger and is not measured here.** Of the five owner interventions
`.2b` classified, **four** refuted an *explanation*, caught a *behaviour*, caught a
*communication* failure, or caught an error in *design reasoning*. No assertion decides any
of them. That residue is prose in the record — which is what the owner was producing all
along, so the honest treatment is to ask anyway and write the answer down.

**Authorship coupling is untouched, and it is `.2b2`'s.** Process separation removes *state*
coupling; the body is still written by the party that wrote the claim.

## Floors

Three outcomes, never two — `0` parity, `1` refused, `2` **the challenge could not be
made** — because a floor that read as a breach, or a breach that read as a floor, would make
every verdict unreadable. An empty population, a round contributing zero fires, one identity
answered twice, a duplicate answer id, and one identity key carrying two **different**
sentences across rounds each abort at `2` by name.

## Its negative control

`--self-test`, **13 rows**, and the half that matters more is the silence: `S0` establishes
that the unmutated tree is fully answered *before* any row mutates anything, and refuses to
report the rest if it is not (`TOOLBOX.md` §7's saturated-instrument trap). Every row
discriminates the **exit code**. The firing rows remove an answer (`S2`, and it must name
*that* identity), add one outside the population (`S3`), and empty the answer set (`S4`,
which is a refusal on all 19 and **not** a floor). The floor rows are `S5`–`S8`.

## Output

the per-round fire counts, the pair and distinct-identity totals with the republished
identities named, the answer split (assertions against recorded refusals), then either the
parity line or every `UNANSWERED` / `ORPHANED` identity on stderr — followed by the
not-truth-apt residue with its size. **NOT a gate**: whether an unanswered claim should block
a commit is `.3`/`.4`'s ruling, and this mode's exit code is a fact about the registry.
