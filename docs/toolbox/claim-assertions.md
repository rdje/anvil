# `scripts/claim_assertions.py`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a published claim that no longer holds — decided by a process, not by its author.**
`CLAIM-SHAPE-SHADOW-RUN.2` re-audited twenty captured claims and had to record the result
under an independence caveat: the author wrote both the claims and the detector. The owner
refused the frame. A claim is made by one process; the assertion derived from it runs later,
in a **different, unrelated** process, sharing **no context that could skew the outcome**.
Independence is **engineered**, not social — which is `DOCTRINE_ENFORCEMENT.md` §6.1 already
(*a box is EARNED by the oracle re-run, never by the tick*) and this tree's own thesis turned
on the tree: **a claim which can be an assertion should never be a sentence.**

**FOUR PROPERTIES, EACH DOING A DIFFERENT JOB.** Every body **re-derives** — the expected
side is computed at run time and the claim's literal is what is under test, never the
reverse. Each assertion runs in **its own child process**, and the count of **distinct pids**
is a floor, so a regression to in-process calls cannot quietly print the same verdicts. The
order is **seeded rather than wall-clock**: a wall-clock shuffle would break `README.md`'s
third principle, while a seeded one is reproducible *and* decoupled from the order the claims
were written. `--order-independence` re-runs under a second seed and **refuses** on any
disagreement — that is coupling in the harness, never a finding about a claim.

**FOUR OUTCOMES, NOT TWO, AND THE THIRD IS THE ONE THE OWNER'S QUESTION NEEDS.** *Do your
claims still hold?* has three answers: it holds, it fails, or **it is no longer being made**.
`WITHDRAWN` is a claim corrected out of its site; scoring it as either a pass or a failure
would misreport the repository. `NO-RUN` is `0047`'s exit-9 class — evidence unobtainable,
which must never read as a verdict.

**EACH ASSERTION BINDS TO A NEEDLE, AND THAT CLOSES THE LAST COPY.** Before evaluating
anything the child confirms a **verbatim substring of the published sentence** is still at its
site. Without it the assertion carries an unverified copy of the claim, typed by the same
session that wrote it — and a copy can be quietly reworded into something easier to satisfy,
which is the shadow `0033` classifies arriving inside the instrument built to stop
self-ticking.

**EVERY ASSERTION DECLARES ITS BASIS**, because *runs later* is only safe if *later* cannot
move the answer. A pinned revision cannot; `HEAD` is admissible only where the claim asserts
an **ongoing** property, and the reason is printed beside the verdict.

**THE FLAW THIS DOES NOT FIX, STATED HERE RATHER THAN LEFT TO BE FOUND.** Process separation
removes **state** coupling, not **authorship** coupling: the assertion body is still written
by the agent that wrote the claim, so a misunderstood claim yields an assertion that encodes
the misunderstanding and passes. The choice of *which* test decides a sentence is where the
skew moves to, and the mechanical output makes that residue **harder** to see, not easier.
The real reductions are to author the assertion **at claim time**, under uncertainty, and to
have a **different author** write it from the sentence alone.

**THE SECOND FLAW WAS THE SELECTION, AND IT IS CLOSED** — by
[`--challenge`](claim-assertions-challenge.md), which enumerates the fired population itself
and refuses any claim carrying no answer. The registry above was the author's choice of what
to test until `CLAIM-SHAPE-SHADOW-RUN.2b1`; **7 of 20** captured pairs had no answer at all.
Authorship coupling stays open and is `.2b2`'s.

## Output

one block per convertible claim — verdict, child pid, declared basis, the claim as published,
and the measured value — then the tally and the **non-convertible** bucket, reported and never
forced (`0118`): a design premise, a normative thesis, and a definition carrying a normative
consequence — none settled by re-derivation.
`--run-one ID` is the child mode: one assertion, fresh interpreter, verdict as the **exit
code** (`0` holds · `1` fails · `3` withdrawn · `9` could not run), so the verdict survives a
pipe and the parent could be any language. **NOT a gate**: the exit code is harness health.
