---
id: what-makes-a-construct-worth-adding
title: What makes a construct worth adding — criteria set before the tool probes were read
answers:
  - "how does anvil decide which systemverilog construct to add next"
  - "what are the criteria for adding a construct"
  - "when is a construct declined"
  - "what does a construct ruling have to say"
  - "were the capability criteria written before the results"
date: 2026-11-06
status: accepted
tags: [decision, capability, breadth, criteria, ruling, honest-limits]
evidence: docs/tasks/CAPABILITY-BREADTH-EXPANSION.md (.6, the emission and tool measurements); scripts/construct_rulings.py (authored rulings); docs/tasks/CAPABILITY-PROPOSALS.md (survey evidence, including .22); docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md (the last construct added, and how); docs/decisions/0010-sv-version-targeting-first-up-opt-soft-packed-union.md (the per-tool plan precedent)
reverify: "git log --format=%h --diff-filter=A -- docs/decisions/0134-what-makes-a-construct-worth-adding.md; git log --format=%h --diff-filter=A -- scripts/construct_probes.py   # EVERY LEG IS BEFORE THIS COMMENT. Expect this record's commit to be older than the commit adding the probes, which is what makes the criteria blind to probe results. This shows the order only, and says nothing about whether the criteria are good."
---

# 0134 — What makes a construct worth adding

- Date: `2026-11-06`
- Status: accepted
- Owning tree: `CAPABILITY-BREADTH-EXPANSION.6c`

## Context

The owner asked for capability breadth to be elaborated systematically. `CAPABILITY-BREADTH-EXPANSION.1` asks
for the next construct, and criteria chosen after seeing results can be fitted to whatever is already wanted.

**What these criteria are blind to, and what they are not.** Written before any per-construct tool probe was
run. **Not** blind to the emission census, which found 167 of 271 rows never emitted, or to the survey of
published work, which names signed arithmetic, division and modulo in real bugs. I had read both.

## Decision

Every row of the detailed census inventory ends **already delivered**,
**accepted**, or **declined**. A row may be ruled with its family when one
argument covers them all. The authored rulings live in
`scripts/construct_rulings.py`. The renderer writes the detailed report to
`.cache/scratch/construct-census/construct-inventory.md`. The book chapter
records the sample and the command that renders the report.

### Gates: fail one and the row is declined

| Gate | The question | Answered by |
| --- | --- | --- |
| **Synthesizable** | Does a synthesis tool map it? | A Yosys probe. A construct Yosys refuses can still pass if the standard's synthesis practice accepts it and another tool maps it, with that evidence cited. |
| **Valid by construction** | Can the generator emit it without generate-then-filter? | An argument naming the rule. Division must not reach a zero divisor, and a construct that needs a retry loop fails. |
| **Accepted somewhere** | Do tools take it? | Probes through Verilator, Yosys and Icarus. All three refusing is a decline. Some refusing needs a per-tool plan, as `union soft` has, or a reason. |
| **Not a synonym** | Would a tool process it differently from what is emitted now? | An argument. `integer` beside `int`-free output may differ; another spelling of the same token path does not. |

### Value: how accepted rows are ordered

| Criterion | The question | Evidence, strongest first |
| --- | --- | --- |
| **Semantics it carries** | Does it change what a design computes or how a tool must reason, as signedness does, rather than only how it is written? | The standard's rules for it |
| **Tool code it reaches** | Does it reach front-end or optimizer code the current surface does not? | A measurement if `CAPABILITY-PROPOSALS.3` has run; otherwise an argument, labelled as one |
| **Bugs it has carried** | Has it appeared in real tool bugs? | Published reports, labelled by how they were read |
| **Can tools disagree** | Is there room for tools to differ, such as extension rules or 4-state behaviour? | Standard text, then a probe |
| **Can we see the bug** | Would an oracle ANVIL has catch a wrong result? | The oracle named |

### Cost: weighed against value, and stated

The generator rules it needs and how they interact with the structural rules; any effect on solver cost for
equivalence checking; and how many surfaces need it (knob, gate, metric, MCP reach, book).

### Every accepted row carries the standing obligations

A default-off knob, an `sv_version` gate where it applies, a metric, a `tool_matrix` gate, MCP reach, and a
book section, per `0017` and the pattern of `0044`.

### Every declined row says what would reopen it

As `STRUCTURED-EMISSION-EXPANSION-2.2` does: Icarus accepting an interface port reopens that one.

## Rejected alternatives

- **A weighted score.** It would turn judgements into a number that looks measured. The order is argued in
  words, and a reader can disagree with a specific step.
- **Rank by what tools reject.** A construct every tool rejects is not a bug-finding opportunity for a generator
  whose output must be accepted.
- **Add everything accepted.** 167 rows at the cost of a knob, a gate, a metric and a chapter section each would
  bury the work that matters. The survey found the larger gap is the oracle, so breadth competes with that.

## Consequences

- `.6b` measures, `.6d` rules, and `.1` closes through `.6d`.
- A ruling can be challenged at a named step.

## Honest limits

- **These criteria are not blind to everything**, as stated above.
- **Judgement stays judgement.** "Tool code it reaches" stays an argument until something measures it.
- **The owner may weigh this differently.** Breadth against oracle work is a priority call, and `.6d` surfaces
  the ranked result rather than starting it.
