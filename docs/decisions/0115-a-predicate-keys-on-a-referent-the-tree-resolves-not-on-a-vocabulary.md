---
id: a-predicate-keys-on-a-referent-the-tree-resolves-not-on-a-vocabulary
title: A predicate over prose keys on a **referent the tree resolves**, never on a hand-written vocabulary of command names — a pinned alternation is `0114`'s *pin in disguise* one level up, at the **set**, and it fails the same way and just as silently
answers:
  - "how do i write a predicate over prose that does not go stale"
  - "why did my regex alternation of command names silently miss real hits"
  - "is a hand-written list of command names a pin"
  - "what is the difference between a vocabulary predicate and a referent predicate"
  - "how do i floor a predicate so its needle set cannot go stale"
  - "why does the inert-leg census resolve paths against git ls-files"
  - "my census fired on the english words for and git, what is the repair"
  - "how many reverify legs did the pinned CMD alternation miss"
date: 2026-08-28
status: accepted
tags: [knowledge-map, claim-verification, measurement, gate-quality, honest-limits, doctrine-enforcement, rejected-alternatives]
evidence: "docs/tasks/REVERIFY-EXECUTABILITY.md (`.6a`, this ruling and its measurement; `.5c`, which opened `.6` and published the figures this leaf corrected; `.7`, which corrected `.5c`'s and fixed the comment rule these predicates share); docs/decisions/0114-an-expectation-annotation-states-a-dated-observation-not-a-prediction.md (amendment `.5c`: a demonstration value chosen relative to a live quantity is a pin in disguise — this record is that corollary applied to a SET rather than a value); docs/knowledge/extractor-charset-narrower-than-source.md (the prior instance of the same class, on a character class rather than an alternation); docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md and docs/decisions/0111-a-derivation-states-the-formula-and-a-dated-instantiation.md (the two predicates over prose this repository has REFUSED to gate); scripts/reverify_field.py (`invocation_subjects`, the referent leg and its seven controls); scripts/reverify_inert_leg_census.py (the population producer, its 13-row self-test, and the `--overlap` join with `.4`)"
reverify: "python3 scripts/reverify_inert_leg_census.py; python3 scripts/reverify_inert_leg_census.py --overlap; python3 scripts/reverify_inert_leg_census.py --self-test; echo census-self-test-exit=$?; python3 scripts/reverify_field.py --self-test; echo field-self-test-exit=$?   # READ THE PARTITION LINE, which is what this record is about: it names how many fields the pinned CMD alternation reaches and how many it MISSED and the tree-resolved referent leg recovers. Both self-tests must print 0. EVERY LEG IS BEFORE THIS COMMENT, because a reverify: is ONE LINE and a shell comment runs to end of line — this record's own subject, applied to itself. THE STABLE CLAIMS, which are what an annotation is for (0114): the recovered count is NON-ZERO, floored inside collect() and again at row S9, so a repair that stops recovering anything fails loudly rather than reverting to a word list; row S10 starves the tracked set and requires the referent leg to go SILENT, which is what makes 'it reads the tree' an experiment rather than a description; row S7 carries the motivating defect on a CONSTRUCTED line, not on a live card it exonerates; and S11 proves the whole-command-inert case with bash rather than asserting it. DATED OBSERVATIONS, never expectations, AND WRITTEN AGAINST THE RESULTING TREE rather than the one this leaf started from: on 2026-08-28, with this record landed, the census reads STRICT 65 / LOOSE 77 of 159 fields with 94 comment regions, of which 73 are reachable by the alternation and 4 only by the referent leg, WHOLE_COMMAND_INERT 2, and --overlap reads BOTH 5 against 26 not-pasteable for a union of 86. THIS RECORD'S OWN OBSERVER EFFECT, STATED RATHER THAN LEFT TO FALSIFY IT ON THE FIRST RE-RUN (0114's precedent): it is itself a fact card with a reverify:, so it adds 1 to the denominator, 1 to the comment regions, 0 to STRICT — it carries no inert leg, every command sitting before this comment — and 1 to LOOSE, on the English word 'for' in 'what an annotation is for'. That last is not a defect and is the false-positive class this record documents, arriving on the record that documents it. Every figure above falls as REVERIFY-EXECUTABILITY.6b repairs the corpus, and falling is the intended direction."
---

# 0115 — `REVERIFY-EXECUTABILITY.6a`: the census was reading a word list while claiming to read the repository

## Context

`.5c` found the fifth severity in this tree: a `reverify:` is **one line**, a shell comment runs
to end of line, so every command written after the first `#` is **inert when the field is
pasted**. `.7` gave that class a tracked producer,
[`scripts/reverify_inert_leg_census.py`](../../scripts/reverify_inert_leg_census.py), and
published two predicates over the comment region:

- `STRICT` — a continuation word (*Then*, *Next*, *Finally*) **immediately** followed by a token
  from a hand-written alternation, `bash|python3|git|cargo|mdbook|for|env|./scripts/|[A-Z_]{4,}=`;
- `LOOSE` — any token from that same alternation, anywhere in the region.

The file said, in its own header, what the gap between them was for: *"`LOOSE` also catches a
command **named in prose**, which is not a defect. Report both. `REVERIFY-EXECUTABILITY.6`
classifies the difference."* So `.6a`'s first act was to read all of it — the discipline `.5a`
recorded after repairing against a list and accusing two already-compliant records.

**Reading the fires falsified the premise in both directions**, and neither number meant what
the header said.

## The measurement

`.6a` dumped every flagged field's command region and comment region and read them. Three
things were true that the two predicates cannot express:

**One — `STRICT` misses a continuation with prose in between.** The corpus does not write
*"Then: bash foo.sh"*; it writes *"Then prove it is the REAL gate and not a re-implementation of
it: `python3 scripts/control_task_collection_seal_probe.py`"*. The adjacency requirement drops
every one of these. **20** fields, each an unambiguous leg the author meant a reader to run.

**Two — `LOOSE` was not an upper bound, which is the finding that matters.** The alternation has
no `grep`, no `perl`, no `sed`, no `rustup`, no bare `scripts/…` and no `./target/…`. So **4**
fields carrying an explicit `then: <command>` were reached by *neither* predicate:
[`0047`](0047-negative-control-carrier-is-the-mutation.md) (`then: perl -pi -e …`),
[`0109`](0109-a-network-dependent-obligation-is-carried-by-an-instrument-at-a-named-step.md)
(`Then: scripts/pin_freshness.sh`),
[`knob-name-suffix-enrolls-a-preset`](../knowledge/knob-name-suffix-enrolls-a-preset.md)
(`then: grep -n … src/config.rs`), and
[`cli-flag-audit-must-be-command-scoped`](../knowledge/cli-flag-audit-must-be-command-scoped.md)
(`Then: ./target/release/anvil hunt --help`). A number published as *"any command token at all"*
was silently conditioned on someone having remembered the command's name.

**Three — it fires on English.** `for` and `git` are listed as commands, so *"written
unconditionally **for** every non-projected `CaseMux`"* and *"read from **git** (retired at
`0053`)"* both register as commands in a comment.

## Decision

**A predicate over prose keys on a referent the repository can RESOLVE, never on a vocabulary of
command names.**

`scripts/reverify_field.py`'s `invocation_subjects()` replaces the question *"is this word a
command?"* with *"does this token name something `git ls-files` resolves?"* — admitting a token
containing `/` that the tree resolves (including the `<rev>:<path>` half of a
`git show HEAD~3:scripts/foo.sh`), or a token starting `./`, which is an explicit invocation
whether or not its target is committed. Both predicates gain that leg; neither loses the
adjacency leg, which recovers `Then: git grep … -- CODEBASE_ANALYSIS.md`, whose subject is a
root-level file the referent leg deliberately will not read.

**This is [`0114`](0114-an-expectation-annotation-states-a-dated-observation-not-a-prediction.md)'s
`.5c` amendment one level up.** That amendment ruled that *a demonstration value chosen relative
to a live quantity is a pin in disguise, so the repair is to derive it at run time rather than to
write a fresher constant.* An alternation of command names is the same defect on a **set**: it
was chosen relative to the corpus of its day, the corpus moved past it, and it stopped catching
things **without ever failing**. Writing a longer alternation is the *fresher constant* — it
fails again on the same schedule. A set derived from the tree cannot.

The class is not new. [`extractor-charset-narrower-than-source`](../knowledge/extractor-charset-narrower-than-source.md)
recorded it on a *character class* — `([a-z]+)` walking identifiers that had grown underscores,
printing `ok` at all seven sites while silently skipping two. What is new here is the **repair
shape** and the **floor that holds it**, and the reason the class recurred is that the earlier
record's remedy was *"an extractor must account for every item it walks"* — a counting
discipline, which cannot help a predicate whose misses are invisible because they were never
walked.

## The floor, which is the part that is not advice

A rule that only says *prefer a referent* is `DOCTRINE_ENFORCEMENT.md` §11's first
anti-pattern — a doctrine with no check. Three assertions hold this one, and they are
instrument-health rows rather than a gate, because the subject is prose and §9 says so:

- **`collect()` floors on the recovery being non-zero.** If the referent leg ever stops
  recovering a field the alternation misses, the census **exits 2** rather than quietly
  reverting to a word list. This is the anti-vacuity property `0037` generalizes — *delete the
  subject and re-run it* — expressed as a live floor instead of a one-off probe.
- **Row `S10` is a negative control on the mechanism.** It starves the tracked-path set and
  requires the referent leg to go **silent**, then requires it to fire again once restored. A
  leg that still fired would be matching on shape, and the claim *"it reads the tree"* would be
  a description rather than an experiment.
- **Row `S7` carries the motivating defect on a constructed line**, not on one of the four live
  cards it exonerates — the failure `.1` had to repair in a sibling probe, and `.5a` in the
  expectation census.

## Consequences

- The population `.6b` must repair is **`STRICT` 65**, not the `49` `.7` published — the figure
  rose because the predicate was repaired, and every one of the 20 recovered fields is a real
  leg. Corrections in this tree have moved in both directions and are recorded additively
  ([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)); `.7` cut `53` to `49` and
  this leaf takes `49` to `65`.
- **The gap `.6` was opened to classify is 11 and is now read, not estimated.** It is three
  kinds: six annotations that are pure prose or provenance citations (`0049`, `0051`, `0092`,
  `0094`, `0099`, `gate-frequency-is-not-evidence`); two that name a control as a *statement*
  (*"… proves it can fire"*); and — the honest limit — **two that are real legs the referent leg
  structurally cannot see**, because `git show 614ad7e:CHANGES.md` and
  `git show 614ad7e:scripts/check_changes_entry_placement.sh` name paths decision
  [`0053`](0053-changes-md-retirement.md) **deleted**. A predicate that resolves against the
  *current* tree is blind to a citation into history, and that is stated rather than repaired.
- **A third bucket was found while building the second**, and it is the maximal case of the same
  defect: `WHOLE_COMMAND_INERT`, a field whose command region opens a **heredoc a one-line field
  can never terminate**. Two exist. `0069` at least errors (`exit 2`, a syntax error);
  [`paragraph-split-can-cut-a-sentence-in-half`](../knowledge/paragraph-split-can-cut-a-sentence-in-half.md)
  **exits 0 and prints nothing** where it claims to print `breaks inside a sentence: N` — 508
  characters, 11 literal `\n`, and not one of them a newline. `.4`'s parse leg sees the first
  and cannot see the second, which is the sharper half: the field that fails *silently* is the
  one no census's headline reached.
- **`.4`'s overlap is derived rather than asserted**, by `--overlap`, whose floor refuses an
  empty join because an empty join reports perfect disjointness and reads like a clean result.
  On `2026-08-28`: `5` fields are in both sets — one repair, not two — for a union of `86`.

## Rejected alternatives

- **Widen the alternation and move on.** This is the *fresher constant*, and `0114`'s `.5c`
  amendment already ruled on it: it fails again, on the same schedule, and the next failure is
  as silent as this one.
- **Derive the vocabulary from the corpus's own command regions.** Measured, and it is
  *worse* than the pin: the command regions contain embedded Python and SystemVerilog, so the
  derived set of 174 first-words includes `the`, `for`, `check`, `active`, `default`, `logic`
  and `assign`. Deriving a **vocabulary** from a noisy source multiplies the noise; deriving a
  **referent** from `git ls-files` does not.
- **Admit root-level tracked filenames as referents** (drop the `/` requirement). It reads
  better and is wrong: decision prose names `MEMORY.md` and `COMMIT.md` constantly, so the
  predicate goes straight back to vocabulary. Measured on the live corpus, it admits *"Then read
  `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` lines 204-213"* — an instruction to read a file, not an
  inert command.
- **Add `and` to the continuation markers.** Measured: it admits exactly the four fields whose
  comment names a command only as a statement or cites one as provenance — the prose class this
  census exists to hold apart from a leg.
- **Gate it.** Refused, for the reason `0075` and `0111` were refused and the census header
  already states: the comment region is prose, `DOCTRINE_ENFORCEMENT.md` §9's named blind spot,
  and `LOOSE` keeps a false-positive class by construction. Exit status stays *instrument
  health*.

## Amendment — `2026-08-28`, `REVERIFY-EXECUTABILITY.8`: the record's own adjacency figure was measured under the marker set it rejects

**Additive, per [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md). The published
figure is kept and re-labelled; nothing above is rewritten.**

The owner asked whether the findings still stood. Re-derived at the moment of writing, seven of
eight did. **One did not.** §The measurement's first bullet says the adjacency legs miss

> *a continuation with prose between it and the command … — **20** fields, every one a leg
> meant to run*

and **20 is not the shipped predicate's number.** It was measured with `and` in the continuation
marker set — the set this record **rejects**, four bullets down under *Rejected alternatives*,
for admitting exactly the four prose-statement fields. Under the marker set that actually
shipped it is **16**.

Re-derived both ways, on the live corpus, at `.8`: **21** with `and`, **16** without. (The `21`
against the published `20` is `.6b`'s own two repairs landing in between — the same
measured-before-the-repair shape `.7` corrected in `.0` and `.5c`.)

**The class is this tree's own, arriving for the fourth time and at its sharpest.** `.0`
measured an interval open at `HEAD`. `.5c` published a figure measured before its own repairs
landed. `.7` published a figure from a heredoc with no producer. Each time the fix was *give it
a producer*, and each time the next layer failed: **here the producer was correct and the
number beside it came from a configuration the producer does not use.** A tracked, self-tested
instrument does not protect a figure that was taken from a *different run of it* — which is
`0071`'s *"a number taken from a surface other than the one being reported"* on a fifth axis.

**What did NOT move, re-run rather than recalled:** `STRICT 65`, `LOOSE 78`, the `4` fields
neither published predicate reached, `WHOLE_COMMAND_INERT` now `0`, `--overlap` `BOTH 5`, and
every self-test row. The instrument's `--json` never carried the wrong figure —
`recovered_by_referent` is referent-vs-`LOOSE`, which is the `4` — so **no repair decision and
no worklist rested on the 20**, and `.6c`'s worklist of 65 is unaffected.

**The forward-looking surfaces are corrected and the landed ones are left raw**
([`0039`](0039-sweep-exemption-past-vs-present-and-recorded-recall.md) non-license 1): the
census docstring now reads `16` and names the cause, while `.6a`'s Verification field, its
Verification Log row and its commit message keep what they published.
