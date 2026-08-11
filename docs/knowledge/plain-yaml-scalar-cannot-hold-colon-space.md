---
id: plain-yaml-scalar-cannot-hold-colon-space
title: A plain (unquoted) YAML scalar may not contain `": "` — so an ordinary one-line `run: echo "… clean: no …"` aborts the whole workflow document, and GitHub's only tell is that it lists the workflow by its **path** instead of its `name:`
answers:
  - "why does my github actions workflow show zero jobs"
  - "why did my workflow never run"
  - "what does 'mapping values are not allowed in this context' mean"
  - "why is my workflow listed by filename instead of its name in the actions API"
  - "can a yaml run: step contain a colon"
  - "how do I write a shell echo with a colon in a workflow step"
  - "how do I check a github workflow file parses without pushing"
  - "does anything in this repo parse .github/workflows"
  - "what is WORKFLOW-PARSE"
  - "python3 has no pyyaml, what do I use to parse yaml here"
  - "how long can a broken CI workflow go unnoticed"
date: 2026-08-12
status: current
tags: [ci, github-actions, yaml, workflow, gotcha, gate-quality, doctrine, e4]
evidence: docs/tasks/CI-GATE-HEALTH.md (`.1` root-caused it from the workflows API and a parser rather than by eye; `.2` repaired it and negative-controlled the repair; `.7` gated the class); scripts/check_workflow_parse.sh; scripts/control_workflow_parse.sh (13-row constructed-fixture control, whose first row replays this exact defect)
reverify: "bash scripts/check_workflow_parse.sh   # every tracked workflow + composite action parses and carries a mapping document; bash scripts/control_workflow_parse.sh proves it can fire"
---

**A plain — that is, unquoted — YAML scalar may not contain a colon followed by a space.** The
parser reads the colon as a mapping separator, so this ordinary step:

```yaml
      - run: echo "Self-test skipped clean: no downstream tools on the runner."
```

is not a step with a message in it. It is a syntax error: `clean: no` is read as a nested mapping
key, and the **whole document** aborts — *"mapping values are not allowed in this context"*. The
double quotes do not help, because they are **inside** the plain scalar, not around it.

It is idiomatic shell, correct English, and visually unremarkable. Only a parser sees it.

**What GitHub does with an unparseable workflow is the part that hides it.** The run shows **zero
jobs** and a generic *"This run likely failed because of a workflow file issue"*. The decisive
signal is elsewhere and is easy to miss: the workflows API lists the file under its **path**
(`.github/workflows/action-selftest.yml`) where its siblings are listed under their `name:` key.
**Falling back to the path is precisely what GitHub does when it cannot read the file's own name.**

**Measured** (`CI-GATE-HEALTH.1`, `2026-08-12`): the file landed `2026-06-21` and **had never once
parsed** — seven weeks, and nothing in the repository observed it. It was one of *three* unrelated
defects that had accumulated behind a CI backstop `DOCTRINE_ENFORCEMENT.md` §7 calls
*un-bypassable*, which its own §9 already conceded is *"only as strong as CI actually running"*.

**The repair is a block scalar, not a reworded message.** Rewording to satisfy a parser damages
correct text to work around a two-character rule:

```yaml
      - run: |
          echo "Self-test skipped clean: no downstream tools on the runner."
```

Quoting the whole value works too. A colon with **no** following space is legal in a plain scalar,
so `echo http://example.invalid/x` needs nothing.

**It is now gated** by the `WORKFLOW-PARSE` doctrine (`scripts/check_workflow_parse.sh`,
`CI-GATE-HEALTH.7`): every tracked `.github/workflows/*` and `action.yml` must parse **and** carry
at least one document whose root is a mapping — the second half because an *empty* file parses
perfectly well into zero documents, which would be a vacuous pass.

**Use ruby, not python, and never let a missing parser become a skip.** `python3` in this
repository has **no** pyyaml; ruby ships psych in its standard library on macOS and on
`ubuntu-latest`. The check uses `Psych.parse_stream`, which builds the node tree and constructs no
Ruby objects — a pure *syntax* verdict that cannot trip over a tag, an alias depth or a safe-load
policy, and that reads every document rather than the first. **The absence of every parser is a hard
failure**, because a check that silently degrades to *"the file exists"* proves nothing and degrades
exactly where a backstop matters most. See [[coverage-check-vacuity]].

**The honest limit, and it is the interesting one.** This proves the document is *parseable*. It
does not prove the job passes, the schema is valid, or that CI ran at all. It narrows the class of
defects that can stop CI **starting**; it says nothing about a gate that runs and whose verdict
nobody reads — the structural blind spot, since a doctrine check must be deterministic and
network-free while CI's verdict lives behind an API. That is the same *"the check and the harm live
on different artefacts"* shape as
[[gfm-table-ends-at-the-first-non-row-line]].
