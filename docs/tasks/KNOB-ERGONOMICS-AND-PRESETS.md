# KNOB-ERGONOMICS-AND-PRESETS: CLI flags, curated presets, and full API knob control

## Metadata

- Tree ID: `KNOB-ERGONOMICS-AND-PRESETS`
- Status: `active`
- Roadmap lane: `Usability — knob ergonomics + presets + full API steerability (north star, idea 4)`
- Created: `2026-06-17`
- Last updated: `2026-12-07`
- Owner: repo-local workflow

## Goal

Lower the barrier to driving ANVIL's large knob space. Two strands: (1) promote
high-value config-file-only knobs to first-class CLI flags, and add curated
`--profile` **presets** (e.g. `arithmetic-heavy`, `deep-hierarchy`,
`structured-emission-max`, `sv2023-upopts`) so a user gets a rich shape without
hand-authoring config JSON; and (2) — per the API-first mandate — guarantee that
**every** knob is fully settable/steerable via the MCP/config API and that the
full knob catalog + the preset registry are themselves **API-queryable** (today
`--dump-config` projects the effective config; this lane makes the knob catalog,
defaults, validation ranges, and presets first-class queryable facts).

## Non-Goals

- No new generator behaviour from the knobs themselves — this is ergonomics +
  surfacing over the existing knob set (a preset is a named bundle of existing
  knob values). Default DUT output stays byte-identical (a preset is opt-in).
- No removal/renaming of existing config-file knobs (no retirement); CLI flags
  and presets are additive over the serde config.

## Acceptance Criteria

- A `--profile <name>` preset mechanism exists with at least the curated presets
  above; selected high-value knobs gain CLI flags; CLI/flag/preset and config
  JSON resolve to the same `Config` deterministically.
- **API-completeness gate (decision `0017`):** every knob is settable via the
  MCP/config API; the **knob catalog** (name, default, validation range, group)
  and the **preset registry** are queryable via the MCP/introspection API
  (SCHEMA-DERIVED — projected from the `Config` definition + a preset table, the
  single source of truth); a preset is applicable via the MCP `generate`/`analyze`
  tool inputs, not just the CLI. The CLI is a shim over the same surface.
- Reproducible: a given `(seed, profile, knob overrides)` is byte-stable; presets
  do not introduce wall-clock/randomness.
- Documented in `book/src/knobs.md` + `book/src/agent-mcp.md` + USER_GUIDE +
  README; committed through `COMMIT.md`.

## Task Tree

- ID: `KNOB-ERGONOMICS-AND-PRESETS`
  Status: `active`
  Goal: `CLI flags for high-value knobs + a curated --profile preset registry + full MCP/config knob steerability + an API-queryable knob catalog & preset registry.`
  Children: `KNOB-ERGONOMICS-AND-PRESETS.1`, `KNOB-ERGONOMICS-AND-PRESETS.3`, `KNOB-ERGONOMICS-AND-PRESETS.4`, `KNOB-ERGONOMICS-AND-PRESETS.5`, `KNOB-ERGONOMICS-AND-PRESETS.6`, `KNOB-ERGONOMICS-AND-PRESETS.7`, `KNOB-ERGONOMICS-AND-PRESETS.8`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.1`
  Status: `done`
  Goal: `Design/decision leaf (ADR, no code): audit the current knob surface (config-file-only vs CLI-exposed; the *_emit_prob / hierarchy / identity / aggregate / memory / fsm / sv-version families), pick the high-value knobs to promote to CLI flags + the initial curated preset set (arithmetic-heavy / deep-hierarchy / structured-emission-max / sv2023-upopts), pin the preset registry shape (a named bundle of Config field overrides, the single source of truth), the CLI/MCP/config resolution order + byte-stability contract, and the API-queryable knob-catalog + preset-registry surface (decision 0017). Record as the next decision record + pre-split .2 (impl).`
  Acceptance: `A decision record + a tree/DEVELOPMENT_NOTES entry pinning the promoted knobs, the preset set + registry shape, the resolution order, and the MCP knob-catalog/preset query surface; docs-only; INDEX + this tree + docs/TASK_TREE.md updated.`
  Verification: `done — decision 0021 written (audit: 86 Config fields → 67 CLI-reachable, 19 config-file-only; promote 16, keep 3 config-only; 4 curated presets; declarative-data registry; default→config→profile→explicit→seed resolution; SCHEMA-DERIVED queryable catalog + presets). INDEX + this tree + docs/TASK_TREE.md + DEVELOPMENT_NOTES updated; KM regenerated (54 facts); docs-only / DUT byte-identical.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.1 — design ADR (decision 0021): CLI-flag promotion + --profile preset registry + queryable knob catalog`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.2`
  Status: `done`
  Goal: `Implement the .1 design (decision 0021): the declarative preset registry (4 curated presets) + the 16 promoted Option-based CLI flags + the SCHEMA-DERIVED rich knob catalog + anvil://catalog/presets + the MCP profile input + proofs (default byte-identical + explicit-beats-preset resolution + catalog completeness) + book/USER_GUIDE/README/KM. Default-off / DUT byte-identical (presets opt-in). Pre-split into .2a (design-detail) + .2b (impl) per decision 0021.`
  Acceptance: `set at .1 (decision 0021): preset table is the single declarative source of truth; promoted flags are Option<T> (explicit beats preset); knob catalog projects {name,group,type,default,validation,cli_flag,config_only} with a completeness test; presets + catalog API-queryable; (seed,profile,overrides) byte-stable; no --profile ⇒ snapshots untouched.`
  Verification: `.2a and .2b.1 through .2b.3 deliver the preset registry, promoted flags, knob and preset resources, and user documentation.`
  Commit: `d7310879`
  Children: `KNOB-ERGONOMICS-AND-PRESETS.2a`, `.2b.1`, `.2b.2`, `.2b.3`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.2a`
  Status: `done`
  Goal: `Impl design-detail: pin the exact Rust shapes — reuse Overrides as the preset carrier (+ Default/Serialize derives), the presets() registry + Preset struct, the shared resolve_config(base, profile, overrides, seed) used by both CLI and MCP, the config_from_args profile arg, and the SCHEMA-DERIVED knob_catalog (KnobInfo + metadata table + completeness test mirroring downstream::adapter_catalog()). Re-split .2b.`
  Acceptance: `A DEVELOPMENT_NOTES design-detail entry pinning the carrier type, registry shape, resolver signature, MCP profile threading, and the knob-catalog completeness-test contract; .2b re-split; docs-only.`
  Verification: `done — DEVELOPMENT_NOTES "Knob ergonomics impl design-detail" entry; .2b re-split into .2b.1/.2b.2/.2b.3; docs-only / DUT byte-identical.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.2a — impl design-detail (Overrides-as-preset-carrier + shared resolver + knob-catalog contract)`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.2b.1`
  Status: `done`
  Goal: `Code: the presets() registry (4 curated presets) + Preset struct + preset_overrides/preset_names; the shared resolve_config(base, profile, overrides, seed); the --profile CLI flag + the 16 promoted Option<T> CLI flags threaded through Overrides + apply_cli_overrides + cli_overrides; ConfigError::UnknownProfile. (Serialize on Overrides deferred to .2b.2 where the presets catalog needs it.) Proofs: default (no --profile) byte-identical; explicit flag beats preset; unknown profile errors.`
  Acceptance: `The 16 knobs are CLI-settable; --profile applies a preset; explicit flags beat the preset; default (no --profile) DUT output byte-identical (snapshots 6/6 untouched); unknown profile errors with the available names. cargo check/test/clippy/fmt green.`
  Verification: `done — config.rs presets()/resolve_config + ConfigError::UnknownProfile; main.rs --profile + 16 Option flags + cli_overrides mapping (SetTrue bools via .then_some(true)) + resolve_config wired into the DUT path. lib 553→558 (+5 preset/resolver tests), anvil bin 14 (+2 CLI-wiring tests), snapshots 6/6 byte-identical, clippy -D warnings clean, fmt clean, full cargo test green; --dump-config smoke confirms presets/explicit-beats-preset/unknown-error/bool-toggle. User-facing docs deferred to .2b.3.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.2b.1 — promote 16 knobs to CLI flags + --profile preset registry + shared resolve_config`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.2b.2`
  Status: `done`
  Goal: `The decision-0017 queryable + steerable preset/knob API. Split into .2b.2a (presets resource + MCP profile input — DONE) and .2b.2b (the SCHEMA-DERIVED knob catalog — DONE).`
  Children: `KNOB-ERGONOMICS-AND-PRESETS.2b.2a`, `KNOB-ERGONOMICS-AND-PRESETS.2b.2b`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.2b.2a`
  Status: `done`
  Goal: `Code: Serialize on Overrides; presets_catalog() (SCHEMA-DERIVED projection of presets() with unset overrides filtered); the anvil://catalog/presets MCP resource; the MCP generate/introspect/analyze/dump_config profile input routed through the shared resolve_config (config base -> profile -> seed). FOLD agent-mcp.md / api-tools.md / api-resources-prompts.md docs inline.`
  Acceptance: `presets resource lists the 4 presets with only the knobs each sets; the MCP profile input applies a preset (and an unknown name is a tool error); no profile ⇒ config unchanged; book documents the resource + the profile arg; mdbook clean; cargo test/clippy/fmt green; snapshots 6/6.`
  Verification: `done — lib 558→563 (+1 presets_catalog test, +4 MCP tests: presets-resource/profile-applies/unknown-errors/no-profile-unchanged); snapshots 6/6; clippy -D warnings + fmt clean; mdbook clean; full cargo test green. DUT byte-identical (no generator change).`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.2b.2a — anvil://catalog/presets resource + MCP profile input`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.2b.2b`
  Status: `done`
  Goal: `Code: the SCHEMA-DERIVED knob_catalog() (KnobInfo {name,group,ty,default,validation,cli_flag,config_only}, names+defaults from serde_json::to_value(Config::default()), cli_flag/config_only from the Overrides serde key set ∪ {seed}, group via a curated prefix-classifier, validation best-effort) + a completeness test (no field unclassified) + the anvil://catalog/knob-schema resource (raw anvil://catalog/knobs kept). FOLD its agent-mcp.md / api docs inline.`
  Acceptance: `knob_catalog() covers every Config field exactly once with no "other" group; cli_flag/config_only is a correct partition; anvil://catalog/knob-schema resource lists all knobs with metadata; raw anvil://catalog/knobs kept; SCHEMA-DERIVED (no recomputed truth); cargo test/clippy/fmt + mdbook green; snapshots 6/6.`
  Verification: `done — config.rs knob_catalog()/KnobInfo/knob_group/knob_validation/json_type_name + completeness test; mcp.rs anvil://catalog/knob-schema resource (list+read); book agent-mcp.md + api-resources-prompts.md; KM card extended (MCP catalog answer keys). lib 563→566 (+1 completeness test, +1 MCP resource test — and the .2b.2a +4 already counted); snapshots 6/6; clippy -D warnings + fmt clean; mdbook clean; full cargo test green. DUT byte-identical.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.2b.2b — SCHEMA-DERIVED knob_catalog + anvil://catalog/knob-schema`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.2b.3`
  Status: `done`
  Goal: `User-facing docs for the SHIPPED .2b.1 surface (CLI-flag promotion + --profile presets + resolution order): book/src/knobs.md + structured-emission.md + sequential.md + USER_GUIDE + README CLI-truth + a Knowledge Map how-to card. (Re-scoped: the catalog/MCP-profile docs in agent-mcp.md fold into .2b.2 when that ships, so the book never documents an unbuilt surface.) Docs-only.`
  Acceptance: `Every now-false "no CLI flag"/"config-file-only" claim for the 16 promoted knobs corrected; a presets section + the resolution order documented; KM card added; mdbook build clean; documents ONLY shipped behaviour (not the .2b.2 catalog).`
  Verification: `done — README (2 CLI-truth bullets + emit-knob rewrites), USER_GUIDE (17 table rows + Presets subsection + prose fixes), book/knobs.md (new presets section + CLI-coverage + inline fixes), structured-emission.md (4 fixes), sequential.md (multi-clock fix), new KM card knob-presets-and-cli-flags (KM 54→55). mdbook build clean; KM gen/check + mem-arch green. Docs-only / DUT byte-identical.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.2b.3 — user-facing docs for CLI-flag promotion + --profile presets`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.3`
  Status: `done`
  Goal: `--config must REJECT an unknown knob key instead of silently dropping it. Measured at CAPABILITY-BREADTH-EXPANSION.5a (2026-08-14): Config carries no serde deny_unknown_fields, so a config JSON whose fsm_prob was typed fsm_probb and set to 1.0 produced output BYTE-IDENTICAL to the default config and exited 0, with no diagnostic on any surface. Reproduce: take anvil --dump-config, rename any knob key, set it to a value that would visibly change the output, and cmp the emitted SV against the unrenamed run. THE ASYMMETRY IS THE ARGUMENT AND IT IS ON THE SAME BINARY: anvil --steer no_such_key=2.0 exits 1 and names the nine valid categories, so this project has already ruled that an unknown key from the user is an error worth naming -- on the sibling surface, in the same resolution path (0021's resolve_config). That is what makes this a defect rather than a documented tolerance.`
  Acceptance: `An unknown key in a --config JSON is a named, non-zero error on every surface that ingests a Config -- the CLI, the MCP config input, and hunt --config (which parses the same struct) -- with a message naming the offending key, in the shape ConfigError::UnknownSteerKey already sets. DECIDE AND RECORD THE COMPATIBILITY QUESTION rather than assuming it: deny_unknown_fields makes an OLDER binary reject a NEWER --dump-config, which is the direction that matters for a config file kept beside a pinned release, so state whether that is the intended contract or whether a warn-and-name path is preferred, and say which surfaces are in scope for a Deserialize the MCP layer shares. Default DUT output byte-identical (a rejection path emits no RTL); the guard proven by a #[test] that FAILS when deny_unknown_fields is removed from the struct (DOCTRINE_ENFORCEMENT.md section 9 -- delete the subject). Note scripts/hunt_sweep.py floors on the key set precisely because this hole exists; once fixed, that floor becomes redundant belt-and-braces rather than the only guard, and its comment should say so.`
  Verification: `done 2026-08-15. Config now carries #[serde(deny_unknown_fields)], so an unknown key is a NAMED, non-zero error on every surface that ingests a Config -- the CLI, hunt --config and the MCP config input all deserialize the SAME struct, so one attribute covers all three rather than three checks (one mechanism, never two). LIVE PROOF: the exact .5a reproducer -- a config whose fsm_prob is typed fsm_probb at 1.0 -- went from exit 0 with output BYTE-IDENTICAL to the default, to exit 1 with `unknown field `fsm_probb`, expected one of ...` listing every valid knob. That is better than the acceptance asked for: it names the offending key AND the whole valid set, so the fix is visible without opening a doc. THE COMPATIBILITY QUESTION WAS DECIDED, NOT ASSUMED, which the acceptance required. deny_unknown_fields makes an OLDER binary reject a NEWER --dump-config. That is the CORRECT failure: such a file asks for knobs the binary does not have, and honouring it silently would run something the author did not describe. The reverse -- an older config read by a newer binary -- is UNAFFECTED, because the missing fields are filled by #[serde(default)] exactly as before, and that is the direction a config kept beside a pinned release actually travels. A warn-and-name path was rejected: this project already errors by name on the sibling surface (ConfigError::UnknownSteerKey), and a warning on one surface beside an error on the other is the inconsistency that made the defect invisible in the first place. PROOFS: two lib tests. an_unknown_config_key_is_rejected_by_name asserts the parse FAILS and that the message NAMES the key; a_config_missing_a_field_still_parses is the near miss that must stay accepted, so the repair cannot be satisfied by making Config brittle in both directions. DELETE-THE-SUBJECT (DOCTRINE_ENFORCEMENT.md section 9): removing the attribute makes the first test FAIL -- the parse succeeds and the typo is swallowed into a default-valued Config -- and the source was restored byte-identical against a digest. CHECKS: cargo check --all-targets, clippy --all-targets -D warnings, fmt --all --check clean; full cargo test green; tests/snapshots.rs 6/6 BYTE-IDENTICAL (a rejection path emits no RTL and the default config is unchanged). scripts/hunt_sweep.py's own unknown-key floor is now belt-and-braces rather than the only guard, and its header says so -- it is KEPT because it fails EARLIER, naming the offending profile before a seed runs where the binary names only the key. book/src/knobs.md records the new strictness and the compatibility direction.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.3`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.4`
  Status: `done`
  Goal: `Repair every surface still asserting the pre-.3 behaviour: five sites across four files say -- in the present tense -- that Config has no deny_unknown_fields and that --config silently drops an unknown key.`
  Acceptance: `.3'S OWN ACCEPTANCE NAMED THIS OBLIGATION AND ITS VERIFICATION TICKED IT ON ONE SURFACE. The acceptance said scripts/hunt_sweep.py's floor becomes belt-and-braces once fixed AND ITS COMMENT SHOULD SAY SO; the verification recorded ITS HEADER SAYS SO. The header was updated and four other sites were not, including two inside that same file -- so the file contradicts itself -- and one in TOOLBOX.md, a Tier-1 MANDATORY-IN-FULL read, which means every session since 2026-08-15 has been told a shipped safety property does not exist. That is DOCTRINE_ENFORCEMENT.md section 6.1's ticked-not-earned box, arriving through a documentation obligation. THE POPULATION IS MEASURED, NOT GUESSED: git grep over tracked files returns 5 sites in 4 files -- TOOLBOX.md section 4, docs/toolbox/structured-emission-max-calibration.md, scripts/hunt_sweep.py x2 (a docstring and a USER-FACING SweepError message), scripts/structured_emission_max_calibration.py. STATE THE COMMAND so the next reader can re-run the census rather than trust this list. EVERY FLOOR STAYS. None of these floors is redundant: each fails EARLIER than the binary and names the offending PROFILE where the binary names only the key. Only the JUSTIFICATION is stale, so rewrite the reason and keep the mechanism -- deleting a floor because its original motivation was repaired is the weakening this leaf must not perform. DO NOT WIDEN to a general staleness sweep; whether anything can watch this class is a separate question and this leaf may register it.`
  Verification: `DONE 2026-08-30. FIVE SITES IN FOUR FILES REPAIRED, POPULATION MEASURED RATHER THAN READ OFF. Census command, re-runnable and SCOPED: git grep -n <the four needles> -- . ':!docs/tasks/' -- it returned 5 hits in 4 files before this leaf and returns 0 after. The exclusion is not cosmetic: this record QUOTES the needles to name what it repaired, so an unscoped census matches its own evidence forever and would read as an unfixed defect. THE SITES: (1) TOOLBOX.md section 4's hunt_sweep.py row -- a Tier-1 mandatory-in-full read, so the false claim was in the one document every session pays for in full; (2) docs/toolbox/structured-emission-max-calibration.md S1; (3) scripts/hunt_sweep.py derive_config docstring; (4) scripts/hunt_sweep.py's SweepError message, which is USER-FACING OUTPUT and told the operator the binary would silently ignore a key it now rejects by name; (5) scripts/structured_emission_max_calibration.py S1. WHAT MAKES THIS A FINDING RATHER THAN A TYPO SWEEP: .3's acceptance explicitly required the comment to say so and .3's verification recorded that it does -- truthfully, of the header. The header was the one surface updated; sites (3) and (4) are in that same file and contradict it. A claim discharged on the surface the author was looking at, while its siblings keep asserting the opposite, is the ticked-not-earned box DOCTRINE_ENFORCEMENT.md section 6.1 disqualifies, arriving through prose where no gate looks (section 9's NOTHING HERE READS A CLAIM PUBLISHED IN PROSE). EVERY FLOOR IS KEPT AND ONLY THE JUSTIFICATION REWRITTEN: each floor fails earlier than the binary and names the offending PROFILE, where the binary names only the key -- the reason hunt_sweep.py's own header already gives for keeping it. Deleting a floor whose original motivation was repaired would be a weakening recorded as a cleanup, which is the move TOOLBOX.md section 10 warns about under ask what its comparison was catching that nothing else does. NO BEHAVIOUR CHANGE: no src/ edit, no floor removed, no exit code moved. CHECKS RUN: the census command before and after (5 -> 0); both edited scripts parse (ast.parse); scripts/hunt_sweep.py --self-test 10/10 PASS, and its row S1 DOES exercise the repaired message -- it calls derive_config with an unknown key, catches the SweepError and stringifies it, so the edited text is on a covered path rather than an asserted-but-unrun one (S1 asserts only the first clause, does not define, which this edit left untouched); scripts/check_doctrines.sh (13/13, incl. LIVE-DOC-CONTAINMENT over the edited TOOLBOX.md and its docs/toolbox/ record). REGISTERED, NOT SILENTLY DROPPED: whether anything can WATCH this class -- a published claim about the binary's own behaviour that the binary has since falsified -- is .5's question, and it is deliberately not answered here.`
  Commit: `this KNOB-ERGONOMICS-AND-PRESETS.4 commit`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.5`
  Status: `pending`
  Goal: `Decide whether anything can watch a published claim that nothing re-reads, over TWO measured classes: (A) a claim about the binary's own behaviour that a later repair falsified, and (B) a CAUSAL claim whose experiment does not discriminate.`
  Acceptance: `WIDENED 2026-08-30 ON AN OWNER RULING to cover TWO classes, not one. The owner adopted the proposal verbatim -- widen .5's scope from claims the binary falsified to include a causal claim whose experiment does not discriminate, since the second class has a mechanical tell: a root-cause claim citing only disable-one evidence. The original class-A text is preserved below unchanged; class B is added.

CLASS A -- A CLAIM THE BINARY HAS SINCE FALSIFIED. Measured once: .4 found 5 sites surviving 15 days across 4 files after the behaviour they describe was changed, and nothing observed it -- the repair's own leaf believed it had discharged the obligation. Its candidate tell is a claim of the form X has no Y or X silently Z about a NAMED SOURCE SYMBOL, which is a JOIN against the tree rather than a predicate over prose -- the structure that made PASS-ORDER-CLAIMS registrable where a general prose predicate was not.

CLASS B -- A CAUSAL CLAIM WHOSE EXPERIMENT DOES NOT DISCRIMINATE. Measured once at UNUSED-BITS-OF-SIGNAL.4a1b (decision 0122 (D)): a record published four redundant causes where measurement says two, from a disable-one sweep presented as a root-cause. A disable-one sweep establishes only that NO CANDIDATE IS NECESSARY; it cannot establish which candidates are SUFFICIENT, and those are different questions. The discriminating experiment is leave-one-active.

READ THE PRODUCER, NOT THE CLAIM -- this is class B's whole tractability and the leaf must test it first. CLAIM_VERIFICATION.md leg 3 already requires a published claim to cite a re-runnable producer, and whether that producer enumerates candidates and mutates them ONE AT A TIME ONLY is a property of the SCRIPT, which is mechanical, where the sentence is not. scripts/static_fold_pass_attribution.py is the positive exemplar: it runs both arms and reports counts. A predicate over the producer set is therefore the first thing to cost, and it is a different and better subject than the prose predicate 0075 refused.

THE DEFAULT IS STILL NO, FOR BOTH CLASSES, AND THIS LEAF MUST BEAT IT OR RECORD THE REFUSAL WITH ITS NUMBERS. DOCTRINE_ENFORCEMENT.md section 9 records that nothing in the registry reads a claim published in prose, and 0075 measured a candidate prose predicate at 1 real defect against 2 cries and refused it. MEASURE THE POPULATION AND THE CRY-WOLF RATE ON THE REAL CORPUS BEFORE RULING. Note honestly that class B's producer population is currently ONE script: a gate fitted to a population of one is fitted to its only member, so state the population before proposing a predicate over it, and prefer an instrument to a gate while it stays that small.

AND THE LEAF MUST NOT COMMIT THE ERROR IT STUDIES. Whatever predicate it proposes, its own control must DISCRIMINATE: fire on the known-positive instances (.4's five sites, 0122 (D)'s attribution) AND stay silent on the near misses, with the exit code discriminated -- 1 is a breach, 0 is silent, anything else is the check being broken. A control that only shows the predicate firing repeats disable-one at one level up: it establishes nothing about what the predicate EXCLUDES. If the leaf refuses to gate, it still owes a re-runnable instrument, because a refusal whose only leg is prose is the defect both classes describe.

DO NOT WIDEN FURTHER without a third measured instance. Two classes with one measurement each is a population of two, and a taxonomy grown ahead of its evidence is how a checklist stops discriminating.`
  Verification: `pending`
  Commit: `pending`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.6`
  Status: `pending`
  Goal: `Rule on whether dynamic_decision_operand_prob and slice_read_source_prob stay default-off.`
  Acceptance: `0131 says whether the default moves is a separate ruling, and no leaf held it. Both knobs default to 0.0. Together they take partial-read warnings from 477, 385 and 404 to 10, 11 and 24 at seed 7 across the strategies, but the slice rule narrows what the operator can reach. Measure what default-on costs: bytes moved, gate mix, construct coverage, downstream verdicts, generation time, over a stated corpus. A default move changes every seed's output, so this produces a recommendation with the numbers, and the owner rules. [ADDED 2026-11-07, from TRUST-HARDENING.41: measure activity too, which nobody had. Over 4 seeds and 256 vectors, dynamic_decision_operand_prob at 1.0 takes default from 30.5 % of nets still to 33.0 %, with moving nets 3,054 to 3,003, so the default gains nothing there, against two to fourfold in the mux-heavy profiles. It is now on in the structured-emission-max preset and in 3 sweep profiles, and those 3 profiles and that preset are the evidence that it holds on real tools: 0 new mismatches over 80 designs on Verilator 5.054. Turning it on at default would also remove the static-fold path from default, where 158 of 917 structured gates fold over 5 seeds.]`
  Verification: `pending`
  Commit: `pending`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.7`
  Status: `done`
  Goal: `Expose every declared setting and its actual default through the MCP knob catalog.`
  Acceptance: `Priority before target planning. At a220d612 read anvil://catalog/knob-schema from the stdio server and compare its names with the declared Config fields. The resource lists 122 of 135. It omits bare_generate, defparam_overrides, gate_primitives, group_design_modules, inline_genvar, instance_arrays, instance_connection_style, memory_form, no_port_module, non_ansi_ports, output_generate_form, positional_param_overrides and steering. Each has a skip_serializing_if default in Config. The completeness test reads the same filtered projection as the producer, so it passes with all 13 absent. Expose the omitted defaults and their actual CLI access, including --steer. Make the completeness test independent of the catalog's default-value projection. Preserve saved configuration behavior and existing content addresses. Verify with a live resource read and an omission control.`
  Verification: `2026-12-07. The live stdio catalog now lists all 135 declared settings, up from 122. The previous binary fails the independent declared-field comparison with the expected 13 omissions. The Rust check derives accepted fields from Serde's deserializer declaration and verifies actual catalog membership, and the CLI test checks each advertised option against Clap. The catalog reports the correct defaults for all missing fields. It names --steer and --child-instances-per-depth for the two CLI aliases. Config, resource address and SystemVerilog bytes match the previous binary for a default DUT, a steered async memory and a positional grouped hierarchy, and anvil://catalog/knobs matches byte-for-byte. The catalog, CLI flag and MCP resource tests passed with the pinned book.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.7 — restore all knob catalog entries`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.8`
  Status: `done`
  Goal: `Recommend a reproducible DUT configuration from supported structural targets and measure its preview.`
  Acceptance: `Use CAPABILITY-PROPOSALS.10 as the measured scope. Reuse typed config resolution, named presets and existing metrics. Choose a deterministic construction-time configuration for selected motifs and structural bounds, generate one preview, and report which requested properties it reaches with the effective seed and config. Give a clear validation error for incompatible flat memory and FSM requests. Keep rules-first generation and default output behavior. Deliver the shared resolver first, expose it through CLI and MCP, then verify both routes with exact replay and a measured unmet goal.`
  Children: `.8a` (shared resolver and preview), `.8b` (CLI), `.8c` (MCP), `.8d` (combined verification)
  Verification: `2026-12-07. The shared planner, plan-target CLI and plan_target MCP routes generate one measured preview with exact source and effective config. The combined verification in .8d passes, including exact replay, intentionally unmet bounds and the full pinned CI gate.`
  Commit: `Closed by KNOB-ERGONOMICS-AND-PRESETS.8d — verify structural previews`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.8a`
  Status: `done`
  Goal: `Resolve a typed structural target to an ordinary DUT config and one measured preview.`
  Acceptance: `Support a combinational leaf, selected memory forms, Moore or Mealy FSMs, and the existing deep hierarchy preset. Accept exact flat output dimensions and optional measured gate count, gate depth and minimum fanout. Reject incompatible requested motifs before generation. Apply the tested soft preview node budget and map only user-requested bounds into generation controls. Generate once through the common generator and return its exact SystemVerilog, effective config, introspection and property judgments. An unmet goal keeps the artifact available for inspection and replay.`
  Verification: `2026-12-07. The shared resolver drafts a validated Config and measures one artifact. All three introspect::target library tests pass. The replay test compares exact SystemVerilog for the combinational, asynchronous memory, Mealy and hierarchy cases. A zero-gate request still returns the async memory artifact and reports three XOR gates. Combined memory and FSM selection fails during resolution. cargo check --all-targets, the CI-pinned fmt and Clippy gate and the mdBook gate pass. CLI and MCP verification remain in their own leaves.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.8a — implement structural previews`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.8b`
  Status: `done`
  Goal: `Expose the shared structural preview through the CLI.`
  Acceptance: `Read a structured target request and print a preview report with the generated artifact. Check usage, error diagnostics, reported unmet goals and exact replay through the ordinary CLI config path.`
  Verification: `2026-12-07. anvil plan-target <REQUEST_JSON> decodes the shared request type and writes a JSON report with its source. The actual CLI test observes an async memory with three gates for a zero-gate request, checks a successful exit and byte-exact replay through --config and --seed, and confirms a combined memory and FSM request exits 1 with a diagnostic and no stdout. The subcommand help shows the request argument. The new book example replays byte-for-byte, cargo check --all-targets passes, and the pinned Rust hygiene and mdBook gates pass.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.8b — expose structural previews in CLI`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.8c`
  Status: `done`
  Goal: `Expose the same structural preview through MCP.`
  Acceptance: `Publish the request schema, return the measured report and use existing artifact resource handling for the generated SystemVerilog. Verify replay and parity with the CLI from a live local MCP session. Repair the required CLI census in this slice. With the complete knob catalog, it guesses --steering from the field name despite the actual option --steer. Run python3 scripts/mcp_surface_census.py --self-test against the candidate release binaries to reproduce the false stale-entry failure. Consume the catalog's actual CLI spelling and prove the failed spelling is detected.`
  Verification: `2026-12-07. The live stdio test exercises both protocol versions, matches all ten published request fields to the CLI report, compares the full measured report with the CLI, and reads identical RTL from the artifact URI. A rejected mixed motif leaves the preview available. Tool result-schema, cargo check --all-targets, pinned Rust hygiene and mdBook all pass. The initial census independently reproduced the stale --steering classification. It now consumes the catalog flag spelling and its new negative control rejects --steering. The live census maps anvil plan-target to plan_target, classifies 202 MCP entries and 30 local controls, and passes all four negative controls.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.8c — expose structural previews over MCP`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.8d`
  Status: `done`
  Goal: `Verify the complete structural preview surface after the CLI and MCP routes land.`
  Acceptance: `Run the pinned local verification and check successful and unmet goals, impossible combinations, artifact replay and the runnable book examples.`
  Verification: `2026-12-07. CLI and live stdio MCP reports match across 12 requests, covering combinational defaults and dimensions, both legacy memory port topologies, async-read, byte-write, true-dual-port, Moore, Mealy, depth-two-to-three hierarchy and two unmet bounds. All exact sources match MCP resource bytes and ordinary CLI replay from the echoed config and seed. Ordinary MCP generate returns the same URI from those effective inputs. The two missed bounds report 3 gates against a maximum of 0, and fanout 2 against a minimum of 500. Both routes reject six invalid requests, and six ordinary CLI seed outputs match the retained pre-catalog binary. Verilator 5.054 lint and Yosys 0.68+post synth -noabc with check -assert pass for all twelve. The pinned Rust 1.98.0 local CI gate at 78c3f2c2 passes with 1452 tests passed, zero failed and 36 ignored across 30 targets, including 144 pipeline cases and all five runnable-book checks. All 15 doctrines and both pinned mdBook 0.4.40 checks pass.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.8d — verify structural previews`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 6.1 | `KNOB-ERGONOMICS-AND-PRESETS.7` | `done` | All 135 settings and the actual CLI flags are available. |
| — | `KNOB-ERGONOMICS-AND-PRESETS.8` | `done` | The shared planner and both entry points pass combined verification. |
| 6.2.1 | `KNOB-ERGONOMICS-AND-PRESETS.8a` | `done` | The shared resolver returns a measured preview with exact RTL and effective config. |
| 6.2.2 | `KNOB-ERGONOMICS-AND-PRESETS.8b` | `done` | The CLI reports measured structural goals and ships a runnable replay example. |
| 6.2.3 | `KNOB-ERGONOMICS-AND-PRESETS.8c` | `done` | The MCP report matches the CLI and its URI serves the same RTL. |
| 6.2.4 | `KNOB-ERGONOMICS-AND-PRESETS.8d` | `done` | Exact replay, missed and invalid goals, native checkers and pinned CI all verified. |
| 7 | `KNOB-ERGONOMICS-AND-PRESETS.5` | `pending` | Whether anything can **watch** a published claim nothing re-reads, over **two** measured classes — **(A)** one the binary has since falsified (`.4`), **(B)** a **causal** claim whose experiment does not discriminate (`0122` §(D)). **Widened `2026-08-30` on an owner ruling.** Class B's tractability is that its tell reads the **producer**, not the prose. Default is still **no** (`DOCTRINE_ENFORCEMENT.md` §9; `0075`); beat it with a measurement or record the refusal with one. |
| 8 | `KNOB-ERGONOMICS-AND-PRESETS.6` | `pending` | A default ruling two decisions pointed at and nobody held. |
| — | `KNOB-ERGONOMICS-AND-PRESETS.4` | `done` | **`.3` ticked the box on the surface it was looking at.** Its acceptance said the floor's *comment should say so*; its verification said *its header says so* — truthfully, of the header. **5 sites in 4 files** still asserted the pre-repair behaviour 15 days later, two of them inside that same file and one in a Tier-1 mandatory-in-full read. Every floor kept; only the justification rewritten. |
| 1 | `KNOB-ERGONOMICS-AND-PRESETS.1` | `done` | Design-first ADR (decision `0021`) audited the knob surface + pinned the promotion set, the 4 presets, the declarative registry shape, the resolution order, and the API-queryable knob-catalog/preset surface (decision `0017`). |
| 2 | `KNOB-ERGONOMICS-AND-PRESETS.2a` | `done` | Impl design-detail: `Overrides` reused as the preset carrier, the `presets()` registry, the shared `resolve_config` (CLI = shim over the same resolver), and the completeness-gated knob catalog; `.2b` re-split. |
| 3 | `KNOB-ERGONOMICS-AND-PRESETS.2b.1` | `done` | Code: preset registry + shared `resolve_config` + `--profile` + 16 promoted `Option` CLI flags + `ConfigError::UnknownProfile`; default byte-identical (snapshots 6/6), explicit-beats-preset + unknown-profile proofs; full `cargo test` green. |
| 4 | `KNOB-ERGONOMICS-AND-PRESETS.2b.3` | `done` | User-facing docs for the shipped CLI-flag promotion + `--profile` presets (README/USER_GUIDE/book/knobs.md/structured-emission.md/sequential.md + KM card); mdbook clean; book back in sync. |
| 5 | `KNOB-ERGONOMICS-AND-PRESETS.2b.2a` | `done` | `anvil://catalog/presets` resource + the MCP `profile` input (routed through the shared `resolve_config`) + `Serialize` on `Overrides` + book API docs; mdbook clean, full `cargo test` green. |
| 6 | `KNOB-ERGONOMICS-AND-PRESETS.2b.2b` | `done` | The SCHEMA-DERIVED `knob_catalog()` (`KnobInfo` + prefix-classified group + completeness test) + the `anvil://catalog/knob-schema` resource (raw `anvil://catalog/knobs` kept); full `cargo test` green. |
| — | `KNOB-ERGONOMICS-AND-PRESETS.3` | `done` | **Fixed `2026-08-15`.** `Config` carries `#[serde(deny_unknown_fields)]`; the `.5a` reproducer went from exit `0` with byte-identical default output to exit `1` naming the key and listing every valid one. |

## Decisions

- `2026-06-17`: Registered as an owner-directed usability lane (idea 4). Binds
  decision [`0017`](../decisions/0017-api-first-everything-mcp-accessible.md):
  beyond CLI ergonomics, **every** knob must be MCP-steerable and the knob
  catalog + presets must be API-queryable. Design-first ADR before code.
- `2026-06-18` (`.1`): Design ADR landed as decision
  [`0021`](../decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md).
  Audit (verified): 86 `Config` fields → 66 CLI via `Overrides` + `seed`
  special-cased = 67 CLI-reachable; **19 genuinely config-file-only**; MCP already
  takes a full `Config` (every knob steerable); the catalog is a raw
  `Config::default()` dump (no metadata, no presets). Decisions: (1) promote 16 of
  19 to `Option<T>` CLI flags (12 capability + 4 identity/dedup), keep 3
  config-only (`library_prob`, `use_async_reset`, `max_nodes_per_module`); (2) a
  declarative `--profile` registry (`arithmetic-heavy` / `deep-hierarchy` /
  `structured-emission-max` / `sv2023-upopts`) as enumerable data, not closures;
  (3) resolution `default → --config → --profile → explicit knobs → --seed`
  (explicit beats preset; one profile in the first cut), byte-stable, default-off
  byte-identical; (4) a SCHEMA-DERIVED rich knob catalog (`Config::default()`
  serde + a metadata table guarded by a completeness test) + an
  `anvil://catalog/presets` resource + a `profile` MCP input, all additive (the
  raw `anvil://catalog/knobs` resource is kept, nothing retired).

## Open Questions

- Preset composition: can presets stack / be overridden by explicit knobs, and
  in what order. *(Resolved at `.1` / decision `0021`: explicit knobs always
  override a preset; first cut = a single `--profile`; stacking is a deferred
  additive `.N`.)*
- How much of the knob catalog is auto-derived from `Config` (serde + a
  `dump-config` extension) vs. a hand-maintained table. *(Resolved at `.1` /
  decision `0021`: names + defaults derived from `Config::default()` serde;
  group + validation range + cli-flag presence from a metadata table guarded by a
  completeness test — SCHEMA-DERIVED + drift-proof.)*

## Blockers

- None. (Feeds `BUG-HUNT-ORCHESTRATION` profiles; not blocked by it.)

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-07` | `KNOB-ERGONOMICS-AND-PRESETS.8d` | Paired reports and resources via `anvil plan-target` and MCP `plan_target`, ordinary replay, Verilator lint, Yosys `synth -noabc` and `check -assert`, then `scripts/check_artifact_index.sh`, `scripts/check_doctrines.sh`, `scripts/hygiene.sh --with-tests`, and `scripts/book_gate.sh`. | 12 exact replays and clean native verdicts, including two unmet targets. Six invalid requests rejected by both routes and six ordinary seed outputs unchanged. Full pinned local CI passed with 1452 tests and zero failures. |
| `2026-12-07` | `KNOB-ERGONOMICS-AND-PRESETS.8c` | Live legacy and current stdio, `listed_tools_describe_their_structured_results`, `cargo check --all-targets`, pinned hygiene and mdBook, `mcp_surface_census.py --self-test`. | CLI and MCP reports and RTL match. Bad targets preserve prior artifacts. The census passes after using published flag spellings, and its control catches the initial false `--steering` entry. |
| `2026-12-07` | `KNOB-ERGONOMICS-AND-PRESETS.8b` | Focused `cli_stdout` integration, `plan-target --help`, runnable book example, `cargo check --all-targets`, pinned hygiene and mdBook. | The planned memory reports three gates and retains the artifact when the zero-gate bound is missed. Ordinary CLI replay is exact and the conflicting motif request exits 1. |
| `2026-12-07` | `KNOB-ERGONOMICS-AND-PRESETS.8a` | `cargo test --release --lib introspect::target`, `cargo check --all-targets`, pinned `scripts/hygiene.sh` and `scripts/book_gate.sh`. | All three targeted tests pass, with four exact replays, an unmet limit that keeps its artifact, and a rejected motif combination. |
| `2026-12-07` | `KNOB-ERGONOMICS-AND-PRESETS.7` | Complete field census, previous-binary omission control, Clap options, live stdio resource and before/after config and RTL bytes. | 135 catalogued settings and 13 old omissions rejected. All three request addresses and emitted RTL match the previous binary. |
| `2026-08-30` | `KNOB-ERGONOMICS-AND-PRESETS.4` | The scoped `git grep` census before and after (**5 → 0**); `ast.parse` on both edited scripts; `python3 scripts/hunt_sweep.py --self-test` (**10/10**, row `S1` exercising the repaired `SweepError` message); `scripts/check_doctrines.sh` (13/13, incl. `LIVE-DOC-CONTAINMENT` over the edited `TOOLBOX.md` and its `docs/toolbox/` record). | **A repair updated one surface and left four.** `.3` added `deny_unknown_fields` on `2026-08-15`; **5 sites across 4 files** still said `Config` has none and that `--config` silently drops an unknown key — including `TOOLBOX.md` §4, which every session reads **in full**, and a **user-facing** `SweepError` message. Two of the four are in the very file whose header `.3` did update, so it contradicted itself. **No floor removed and no exit code moved** — each fires earlier than the binary and names the profile, so only the justification was stale. `.5` registered for whether anything can watch the class. |

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-06-17` | `KNOB-ERGONOMICS-AND-PRESETS` | `tree registered (docs-only); no code` | `registered` |
| `2026-06-18` | `KNOB-ERGONOMICS-AND-PRESETS.1` | `decision 0021 written; knob-surface audit verified programmatically (86 fields → 67 CLI-reachable, 19 config-only); INDEX + tree + TASK_TREE + DEVELOPMENT_NOTES updated; KM regen+check green; mem-arch check green; docs-only / DUT byte-identical` | `done` |
| `2026-06-18` | `KNOB-ERGONOMICS-AND-PRESETS.2a` | `impl design-detail in DEVELOPMENT_NOTES (Overrides-as-preset-carrier, presets() registry, shared resolve_config, knob_catalog completeness test); .2b re-split into .2b.1/.2b.2/.2b.3; docs-only / DUT byte-identical` | `done` |
| `2026-06-18` | `KNOB-ERGONOMICS-AND-PRESETS.2b.1` | `lib 553→558 (+5 preset/resolver tests); anvil bin 14 (+2 CLI-wiring tests); snapshots 6/6 byte-identical; clippy -D warnings clean; fmt clean; full cargo test green; --dump-config smoke (presets/explicit-beats-preset/unknown-error/bool-toggle)` | `done` |
| `2026-06-18` | `KNOB-ERGONOMICS-AND-PRESETS.2b.3` | `user-facing docs (README/USER_GUIDE/book knobs+structured-emission+sequential + KM card) for the shipped CLI flags + presets; all now-false "no CLI flag" claims corrected; mdbook build clean; KM 54→55; mem-arch green; docs-only / DUT byte-identical` | `done` |
| `2026-06-18` | `KNOB-ERGONOMICS-AND-PRESETS.2b.2a` | `Serialize on Overrides + presets_catalog() + anvil://catalog/presets resource + MCP profile input (resolve_config); lib 558→563 (+5 tests), snapshots 6/6, clippy/fmt clean, mdbook clean, full cargo test green; DUT byte-identical` | `done` |
| `2026-06-18` | `KNOB-ERGONOMICS-AND-PRESETS.2b.2b` | `knob_catalog()/KnobInfo + completeness test (every Config field classified, no "other") + anvil://catalog/knob-schema resource; lib 563→566 (+2 tests), snapshots 6/6, clippy -D warnings + fmt clean, mdbook clean, full cargo test green; DUT byte-identical` | `done` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `KNOB-ERGONOMICS-AND-PRESETS.8d` | `KNOB-ERGONOMICS-AND-PRESETS.8d — verify structural previews` | Close the structural preview feature after exact replay and pinned local CI. |
| `KNOB-ERGONOMICS-AND-PRESETS.8c` | `KNOB-ERGONOMICS-AND-PRESETS.8c — expose structural previews over MCP` | Publish the measured report and retain its exact source through the ordinary cache. |
| `KNOB-ERGONOMICS-AND-PRESETS.8b` | `KNOB-ERGONOMICS-AND-PRESETS.8b — expose structural previews in CLI` | Add one JSON request and response route with exact replay through ordinary CLI generation. |
| `KNOB-ERGONOMICS-AND-PRESETS.8a` | `KNOB-ERGONOMICS-AND-PRESETS.8a — implement structural previews` | Share one resolver and measured DUT preview across the planned entry points. |
| `KNOB-ERGONOMICS-AND-PRESETS.7` | `KNOB-ERGONOMICS-AND-PRESETS.7 — restore all knob catalog entries` | Include fields elided from the compact default config and advertise actual CLI flag spellings. |
| `KNOB-ERGONOMICS-AND-PRESETS.4` | `KNOB-ERGONOMICS-AND-PRESETS.4 — the repair that updated one surface and left four` | Repairs 5 stale sites in 4 files (`TOOLBOX.md` §4, `docs/toolbox/structured-emission-max-calibration.md`, `scripts/hunt_sweep.py` ×2, `scripts/structured_emission_max_calibration.py`). No floor removed, no behaviour change. Registers `.5`. |
| `KNOB-ERGONOMICS-AND-PRESETS` | `USABILITY-LANE-OWNERSHIP.1 — register 7 owner-directed usability/capability lanes + API-first decision 0017` | Tree registered (not yet started); frontier `.1` (design ADR) pending. |
| `KNOB-ERGONOMICS-AND-PRESETS.1` | `KNOB-ERGONOMICS-AND-PRESETS.1 — design ADR (decision 0021): CLI-flag promotion + --profile preset registry + queryable knob catalog` | Design-only; pins promotion set (16/19), 4 presets, declarative registry, resolution order, SCHEMA-DERIVED queryable catalog; pre-splits `.2` into `.2a`/`.2b`. |
| `KNOB-ERGONOMICS-AND-PRESETS.2a` | `KNOB-ERGONOMICS-AND-PRESETS.2a — impl design-detail (Overrides-as-preset-carrier + shared resolver + knob-catalog contract)` | Docs-only; pins the Rust shapes + re-splits `.2b` into `.2b.1`/`.2b.2`/`.2b.3`. |
| `KNOB-ERGONOMICS-AND-PRESETS.2b.1` | `KNOB-ERGONOMICS-AND-PRESETS.2b.1 — promote 16 knobs to CLI flags + --profile preset registry + shared resolve_config` | First code slice; default DUT byte-identical (snapshots 6/6). User-facing docs landed at `.2b.3`. |
| `KNOB-ERGONOMICS-AND-PRESETS.2b.3` | `KNOB-ERGONOMICS-AND-PRESETS.2b.3 — user-facing docs for CLI-flag promotion + --profile presets` | Docs-only; closes the `.2b.1` book-sync gap; mdbook clean; KM 54→55. Catalog docs fold into `.2b.2`. |
| `KNOB-ERGONOMICS-AND-PRESETS.2b.2a` | `KNOB-ERGONOMICS-AND-PRESETS.2b.2a — anvil://catalog/presets resource + MCP profile input` | Code + book API docs; DUT byte-identical; full cargo test green. |
| `KNOB-ERGONOMICS-AND-PRESETS.2b.2b` | `KNOB-ERGONOMICS-AND-PRESETS.2b.2b — SCHEMA-DERIVED knob_catalog + anvil://catalog/knob-schema` | Code + book + KM card; completeness-gated; DUT byte-identical; full cargo test green. **Lane API complete.** |

## Changelog

- `2026-11-06` (`.6`): Registered, because 0131 points at a default ruling that no leaf held.
- `2026-08-30` (`.5`, owner ruling): **Scope widened from one class to two.** The owner
  adopted the proposal to include **(B)** *a causal claim whose experiment does not
  discriminate*, on the ground that it carries a mechanical tell — *a root-cause claim citing
  only `disable-one` evidence*. Its measured instance is `0122` §(D), where four redundant
  causes were published and measurement found two. **Class B's tell reads the producer, not
  the claim**, which is a different and more tractable subject than the prose predicate
  `0075` refused. The class-A text is preserved unchanged; the leaf now also carries a
  standing constraint that **its own control must discriminate**, since a control that only
  shows a predicate firing repeats `disable-one` one level up.

- `2026-08-30` (`.4`): **A repair updated one surface and left four.** `.3`'s own acceptance
  named the obligation and its verification ticked it on the header; **5 sites in 4 files**
  still asserted the pre-repair behaviour 15 days later, two of them in that same file and one
  in a Tier-1 mandatory-in-full read. Repaired, floors kept, `.5` registered for whether
  anything can watch the class.

- `2026-06-17`: Created task tree (registration via `USABILITY-LANE-OWNERSHIP.1`).
- `2026-06-18`: `.1` design ADR (decision `0021`); `.2a` impl design-detail (re-split
  `.2b`); `.2b.1` first code slice — 16 knobs promoted to CLI flags + `--profile`
  preset registry + shared `resolve_config`, default DUT byte-identical; `.2b.3`
  user-facing docs for that surface (book back in sync); `.2b.2a` the
  `anvil://catalog/presets` resource + the MCP `profile` input; `.2b.2b` the
  SCHEMA-DERIVED per-knob `knob_catalog()` + `anvil://catalog/knob-schema`.
  **Lane API complete** (CLI flags + presets + resolver + docs + MCP preset API +
  per-knob catalog); tree stays `active` with no current frontier (open-ended).
- `2026-08-15`: `.3` **done — a typo'd knob is now an error, not a silent default.**
  `Config` carries `#[serde(deny_unknown_fields)]`, and because the CLI, `hunt --config` and
  the MCP config input all deserialize the *same* struct, one attribute covers all three
  surfaces rather than three checks. The `.5a` reproducer — `fsm_prob` typed `fsm_probb` at
  `1.0` — went from **exit 0 with output byte-identical to the default** to **exit 1** with
  `unknown field \`fsm_probb\`, expected one of …` listing every valid knob.
  **The compatibility direction was decided rather than inherited**: an *older* binary now
  rejects a *newer* `--dump-config`, which is the correct failure — that file asks for knobs
  the binary does not have. The reverse is unaffected (`#[serde(default)]` fills the gaps),
  and that is the direction a config kept beside a pinned release actually travels. A
  warn-and-name path was rejected: `--steer` already *errors* by name on this same class of
  mistake, and a warning on one surface beside an error on the other is exactly what made
  the defect invisible.
- `2026-08-14`: `.3` registered — **`--config` silently drops an unknown knob key**, so a
  typo'd `fsm_probb = 1.0` emits output byte-identical to the default and exits `0`.
  Measured and reproduced at
  [`CAPABILITY-BREADTH-EXPANSION.5a`](CAPABILITY-BREADTH-EXPANSION.md) while building the
  hunt campaign harness, which has to floor on the key set precisely because of it.
  **Homed here rather than in the tree that found it** because the subject is this lane's:
  `Config` ingestion and the shared `resolve_config` are `0021`'s, and the sibling surface
  that already gets this right — `--steer`, which errors by name — is this lane's too.
  Frontier moves from *none* to `.3`.
