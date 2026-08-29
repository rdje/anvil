---
id: knob-presets-and-cli-flags
title: ANVIL knob presets (--profile) and the CLI-flag promotion of 16 config-file-only knobs
answers:
  - "how do I set ANVIL's config-file-only knobs from the CLI"
  - "what does the --profile flag do in ANVIL"
  - "what ANVIL presets are there"
  - "does ANVIL have a --profile preset"
  - "how do I turn on ANVIL structured emission from the CLI"
  - "what is the ANVIL knob resolution order"
  - "do explicit ANVIL CLI flags override a --profile preset"
  - "which ANVIL knobs still have no CLI flag"
  - "how do I query the ANVIL knob catalog over MCP"
  - "can I discover ANVIL presets over the API"
  - "what is anvil://catalog/knob-schema"
  - "what is anvil://catalog/presets"
  - "can I apply an ANVIL preset over MCP"
date: 2026-06-18
status: current
tags: [knobs, presets, profile, cli, mcp, api, catalog, usability]
reverify: "python3 scripts/reverify_knob_presets.py; echo knob-presets-exit=$?   # AMENDED 2026-08-29 by REVERIFY-EXECUTABILITY.4c, replaced outright on the 0030 precedent and non-silently per 0056. THREE DEFECTS. ONE, the parenthesised gloss sat in the COMMAND REGION with no comment marker anywhere in the field, so a reader pasting it got a bash syntax error at the opening parenthesis. TWO, the producer was a bare anvil, which resolves to no binary a reader has — on this workstation it resolves to a shell ALIAS — so even repaired quoting would have run the wrong thing; the script uses target/release/anvil and refuses by name when it is absent. THREE, the three claims were PROSE and are now three LEGS, which is what makes them re-checkable; the proof needs two dump-config invocations and does not fit legibly on one line, so it is scripts/reverify_knob_presets.py per this tree's .4 batch rule, with --self-test 5/5. THE FIGURE IS NOW DERIVED THROUGH THE BINARY by DIFFING the default dump against the profile dump, never copied — and that matters because the published one had gone stale. CORRECTION, ADDITIVE AND NOT ABSORBED: the text replaced here said all EIGHT non-version-gated *_emit_prob knobs = 0.25; measured 2026-08-29 it is NINE, the ninth being nested_generate_loop_emit_prob, which joined the preset after this line was written. THE CARD'S OWN PROSE IS NOT REWRITTEN HERE — this tree's acceptance forbids fitting a claim to a repaired command — and it says eight in two places while saying nine in a third; that contradiction is owned by REVERIFY-EXECUTABILITY.12. DATED OBSERVATION, never an expectation: on 2026-08-29 leg 1 reads raised 12, emit_prob-at-0.25 9, selector-at-0.35 3. THE STABLE CLAIMS are that every raised emit knob sits at ONE shared probability and never at 1.0 (decision 0032), that an unknown profile is REJECTED and the error names the real presets, and that an explicit flag beats the preset."
---

`KNOB-ERGONOMICS-AND-PRESETS.2b.1` (decision
[`0021`](../decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md))
made the knob space easier to drive.

**16 previously-config-file-only knobs are now first-class CLI flags**, each the
kebab-case of the field name: `--function-emit-prob`, `--generate-loop-emit-prob`,
`--task-emit-prob`, `--cone-function-emit-prob`, `--soft-union-slice-prob`,
`--width-parameterization-prob`, `--aggregate-prob`, `--aggregate-array-prob`,
`--memory-prob`, `--fsm-prob`, `--multi-clock-prob`, `--cdc-synchronizer-stages`,
plus the four on-only `SetTrue` toggles `--hierarchy-module-dedup`,
`--hierarchy-semantic-module-dedup`, `--hierarchy-sequential-module-dedup`, and
`--bisimulation-flop-merge`. Three knobs stay config-file-only (still settable via
`--config` JSON / MCP `config`): `library_prob`, `use_async_reset`, and
`max_nodes_per_module`.

**`--profile <name>` applies a curated bundle of knob overrides:**
`arithmetic-heavy` (datapath bias), `deep-hierarchy` (bounded recursive hierarchy
with sibling routing + parent-local flops), `structured-emission-max` (all
**nine** non-version-gated emit-projections at `0.25` + the three selector knobs
at `0.35` — **twelve** knobs, derived by the `reverify:` above rather than
counted here), and `sv2023-upopts` (`--sv-version 2023` + the `union soft`
up-opt).

**`structured-emission-max` means maximal surface *diversity*, not every knob at
`1.0`** (`EMIT-SURFACE-INTERACTION-GATE.2`, decision
[`0032`](../decisions/0032-emit-surface-interaction-gate.md)). The **ten**
emit-projections — the `structured_emission` knob group, of which
`soft_union_slice_prob` is the one version-gated member and belongs to
`sv2023-upopts` instead — are mutually exclusive per gate and run in a fixed
order, so under saturation **probability is priority, not intensity**: at `1.0`
`function_emit` runs second and claims every admissible gate, and the later
passes emit nothing. Measured by `0032` over eight surfaces, and left as
measured — the pre-`0032` preset set four surfaces to `1.0` and emitted **one**
(796 combinational functions, everything else exactly `0`); re-measured over
nine at `STRUCTURED-EMISSION-EXPANSION-2.1b.4`, **three** emit and **six** are
silenced. At `0.25` a single module carries all **nine** at once on **20 of 20**
seeds, downstream-accepted across Verilator + both Yosys modes + Icarus with
`coverage_gaps = []` (bank `anvil-emit-surface-interaction-r2`). **A new
non-version-gated surface joins at that same shared value** — stated without an
ordinal, because the ordinal is what went stale here; the
`structured_emission`-group drift test in `src/config.rs` derives the required
set from the knob catalog and fails if the new surface omits itself.

**Resolution order** (lowest → highest precedence): `Config::default()` →
`--config <json>` → `--profile <name>` → explicit CLI flags → `--seed`. So an
**explicit flag always overrides the preset**, and a preset overrides the
`--config`/default base. A given `(seed, profile, explicit overrides)` is
byte-stable; not passing `--profile` (with none of the promoted flags) is
byte-identical to before (default DUT output unchanged). An unknown profile name
errors and lists the valid names.

**Over MCP (decision `0017` queryability), all of this is API-discoverable +
steerable** (`KNOB-ERGONOMICS-AND-PRESETS.2b.2a`/`.2b.2b`): the `profile` tool
argument on `generate`/`introspect`/`analyze`/`dump_config` applies a preset; the
`anvil://catalog/presets` resource lists each preset's name/description/overrides;
and `anvil://catalog/knob-schema` is the per-knob catalog
(`name`/`group`/`ty`/`default`/`validation`/`cli_flag`/`config_only`, one row per
`Config` field — a SCHEMA-DERIVED projection, the richer companion to the bare
`anvil://catalog/knobs` default-`Config` dump, which is kept unchanged).

Full reference: `book/src/knobs.md` ("Knob presets and CLI-flag promotion") +
`book/src/agent-mcp.md`. The API-first mandate this serves is
[[api-first-everything-mcp-accessible]].


## Correction — `REVERIFY-EXECUTABILITY.12`, `2026-08-29`

**This is a CLAIM rewrite, not a pointer repair**, so
[`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) requires it be
done knowingly and non-silently: what the card said, what the binary says, and what moved
are all below, and the replaced wording is preserved here rather than left only in git.
`.4c` was forbidden from fitting this claim to the producer it had just repaired, so it
recorded the contradiction and left the prose alone; this leaf owns the prose.

**The card contradicted itself, which is worse than being stale** — it said **eight** in
two places and **nine** in a third, so a reader could not tell which number it stood
behind:

| Where | It said | The binary says |
| --- | --- | --- |
| the preset bullet | *"all **eight** non-version-gated emit-projections at `0.25`"* | **nine**, plus the three selector knobs — **twelve** raised knobs |
| the diversity paragraph | *"The **nine** emit-projections are mutually exclusive per gate"* | **ten** — the `structured_emission` group, one of them version-gated |
| the same paragraph | *"At `0.25` a single module carries all **eight** surfaces"* | all **nine**, on **20 of 20** seeds |
| the forward rule | *"A **tenth** surface joins at the same shared value"* | the tenth already joined; the rule is now stated with **no ordinal** |

**What moved, and why the two numbers are different numbers.**
`nested_generate_loop_emit_prob` joined the preset at
`STRUCTURED-EMISSION-EXPANSION-2.1b.1`, taking the non-version-gated set `8 → 9` and the
whole `structured_emission` group `9 → 10`. The group's tenth member,
`soft_union_slice_prob`, is **version-gated** and belongs to `sv2023-upopts` — which is
where *"non-version-gated"* comes from, and why the preset raises nine of ten.

**Re-runnable, and derived rather than copied:**
`python3 scripts/reverify_knob_presets.py` diffs `--dump-config` at the default against
`--dump-config --profile structured-emission-max`, so a surface joining or leaving moves
the number with nobody remembering to. Dated observation, never an expectation: on
`2026-08-29` it reads `raised=12 emit_prob-at-0.25=9 selector-at-0.35=3`.

**The figure had spread, and one grep had said it had not.** `.4c1` checked `book/src` and
`USER_GUIDE.md` and reported neither carried it; both did.
`python3 scripts/reverify_knob_presets.py --spread` re-derives the population and prints it
partitioned by the layer that decides who may repair a site — `live` prose, `history` that
[`0039`](../decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md)
non-license 1 leaves raw, and `source`, which needs a code-owning leaf. The `live` sites it
named were repaired with this card: `USER_GUIDE.md`, `book/src/knobs.md` and
`CODEBASE_ANALYSIS.md`.
