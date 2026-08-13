---
id: negative-control-must-be-able-to-fail
title: Check that a negative control **can** fail before trusting that it did — three passed on the first try and all three were too weak — and recognise `e3b0c44298fc…` on sight: it is the SHA-256 of the empty string
answers:
  - "how do I know my negative control actually proves anything"
  - "my control passed on the first try is that suspicious"
  - "what is e3b0c44298fc"
  - "two hashes matched but did the comparison compare anything"
  - "why did a byte-identity check pass when the run had errored"
  - "does hashing stdout capture --metrics or --trace output"
  - "is asserting the length of a hash a real assertion"
  - "one half of my compound assertion is real, does that make the row real"
date: 2026-07-31
status: current
tags: [testing, control, evidence, gate-quality, hashing, gotcha]
evidence: docs/tasks/COVERAGE-STEERED-GENERATION.md (`.6` — three controls that passed and were all too weak); docs/decisions/0033-shadow-enumeration-classification.md (b) (the both-directions control requirement); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md (`.27` — a hash-length leg that is 42 for every input, beside a real leg in one assertion)
reverify: `python3 scripts/pinned_git_tally_census.py   # the candidate set the .27 site left: 7 files, and scripts/control_task_index.py is not among them. Then: python3 scripts/control_task_index.py   # 26 rows, 0 failed — row B now asserts only the byte-identical-renders claim its description always stated.`
---

**A control that passes on the first attempt deserves suspicion, not relief.** Three did in
`COVERAGE-STEERED-GENERATION.6`, and all three were too weak to fail:

- a `datapath` → `datapathXX` mask that the predicate still **substring**-matched;
- a reshaped row for a category that has three rows, so the other two carried it;
- a prediction that was never actually run.

**Check that the control is capable of failing before you trust that it did.** Break the thing it
guards in a way the predicate must see, and watch it go red.

**Two hashes to recognise on sight.**

- **`e3b0c44298fc…` is the SHA-256 of the empty string.** If both sides of a byte-identity
  comparison "match" at that value, they compared **nothing** — a run errored with stderr
  suppressed and produced no bytes.
- **A comparison that hashes only stdout silently ignores `--metrics` and `--trace`**, which write
  to **stderr**. Two runs can be declared byte-identical while their telemetry differs completely.

**A digest's LENGTH is not a digest, and it hides inside a real assertion.**
`len(sha256(x).hexdigest()[:42])` is `42` for every `x` — a hex digest is 64 characters whatever
it hashes — so an assertion pinned to it never reads `x` at all. That is not a hypothetical:
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.27` found exactly that leg sitting **beside a real one**
inside a single `assert_eq`, where it read as a second piece of evidence and was arithmetic.
Assert the digest's **value**, or assert nothing — its length is a property of SHA-256, not of the
thing under test. Two habits follow. **Break each leg of a compound assertion separately:** a
compound that passes tells you nothing about which half earned it, and the half that cannot fail is
the half that looks most like diligence. And when a census hands you a candidate, classify it by
*"can this ever be false?"* rather than by *"where did this number come from?"* — `.25`'s literal
was dead because git history **moves** it, `.27`'s because arithmetic **fixes** it, opposite causes
that the same census surfaces and that only the falsifiability question separates.

This sits alongside [[coverage-check-vacuity]], not instead of it: a control proves the check *can*
fire; the vacuity probe (*delete the subject and re-run*) proves it fires on the **right input**.
Decision [`0033`](../decisions/0033-shadow-enumeration-classification.md) (b) requires both
directions — delete an entry, the guard fails; restore it, the guard passes.
