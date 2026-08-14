# KNOB-ERGONOMICS-AND-PRESETS: CLI flags, curated presets, and full API knob control

## Metadata

- Tree ID: `KNOB-ERGONOMICS-AND-PRESETS`
- Status: `active`
- Roadmap lane: `Usability — knob ergonomics + presets + full API steerability (north star, idea 4)`
- Created: `2026-06-17`
- Last updated: `2026-08-15`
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
  Children: `KNOB-ERGONOMICS-AND-PRESETS.1`, `KNOB-ERGONOMICS-AND-PRESETS.3`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.1`
  Status: `done`
  Goal: `Design/decision leaf (ADR, no code): audit the current knob surface (config-file-only vs CLI-exposed; the *_emit_prob / hierarchy / identity / aggregate / memory / fsm / sv-version families), pick the high-value knobs to promote to CLI flags + the initial curated preset set (arithmetic-heavy / deep-hierarchy / structured-emission-max / sv2023-upopts), pin the preset registry shape (a named bundle of Config field overrides, the single source of truth), the CLI/MCP/config resolution order + byte-stability contract, and the API-queryable knob-catalog + preset-registry surface (decision 0017). Record as the next decision record + pre-split .2 (impl).`
  Acceptance: `A decision record + a tree/DEVELOPMENT_NOTES entry pinning the promoted knobs, the preset set + registry shape, the resolution order, and the MCP knob-catalog/preset query surface; docs-only; INDEX + this tree + docs/TASK_TREE.md updated.`
  Verification: `done — decision 0021 written (audit: 86 Config fields → 67 CLI-reachable, 19 config-file-only; promote 16, keep 3 config-only; 4 curated presets; declarative-data registry; default→config→profile→explicit→seed resolution; SCHEMA-DERIVED queryable catalog + presets). INDEX + this tree + docs/TASK_TREE.md + DEVELOPMENT_NOTES updated; KM regenerated (54 facts); docs-only / DUT byte-identical.`
  Commit: `KNOB-ERGONOMICS-AND-PRESETS.1 — design ADR (decision 0021): CLI-flag promotion + --profile preset registry + queryable knob catalog`

- ID: `KNOB-ERGONOMICS-AND-PRESETS.2`
  Status: `pending`
  Goal: `Implement the .1 design (decision 0021): the declarative preset registry (4 curated presets) + the 16 promoted Option-based CLI flags + the SCHEMA-DERIVED rich knob catalog + anvil://catalog/presets + the MCP profile input + proofs (default byte-identical + explicit-beats-preset resolution + catalog completeness) + book/USER_GUIDE/README/KM. Default-off / DUT byte-identical (presets opt-in). Pre-split into .2a (design-detail) + .2b (impl) per decision 0021.`
  Acceptance: `set at .1 (decision 0021): preset table is the single declarative source of truth; promoted flags are Option<T> (explicit beats preset); knob catalog projects {name,group,type,default,validation,cli_flag,config_only} with a completeness test; presets + catalog API-queryable; (seed,profile,overrides) byte-stable; no --profile ⇒ snapshots untouched.`
  Verification: `pending`
  Commit: `pending`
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

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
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
| `KNOB-ERGONOMICS-AND-PRESETS` | `USABILITY-LANE-OWNERSHIP.1 — register 7 owner-directed usability/capability lanes + API-first decision 0017` | Tree registered (not yet started); frontier `.1` (design ADR) pending. |
| `KNOB-ERGONOMICS-AND-PRESETS.1` | `KNOB-ERGONOMICS-AND-PRESETS.1 — design ADR (decision 0021): CLI-flag promotion + --profile preset registry + queryable knob catalog` | Design-only; pins promotion set (16/19), 4 presets, declarative registry, resolution order, SCHEMA-DERIVED queryable catalog; pre-splits `.2` into `.2a`/`.2b`. |
| `KNOB-ERGONOMICS-AND-PRESETS.2a` | `KNOB-ERGONOMICS-AND-PRESETS.2a — impl design-detail (Overrides-as-preset-carrier + shared resolver + knob-catalog contract)` | Docs-only; pins the Rust shapes + re-splits `.2b` into `.2b.1`/`.2b.2`/`.2b.3`. |
| `KNOB-ERGONOMICS-AND-PRESETS.2b.1` | `KNOB-ERGONOMICS-AND-PRESETS.2b.1 — promote 16 knobs to CLI flags + --profile preset registry + shared resolve_config` | First code slice; default DUT byte-identical (snapshots 6/6). User-facing docs landed at `.2b.3`. |
| `KNOB-ERGONOMICS-AND-PRESETS.2b.3` | `KNOB-ERGONOMICS-AND-PRESETS.2b.3 — user-facing docs for CLI-flag promotion + --profile presets` | Docs-only; closes the `.2b.1` book-sync gap; mdbook clean; KM 54→55. Catalog docs fold into `.2b.2`. |
| `KNOB-ERGONOMICS-AND-PRESETS.2b.2a` | `KNOB-ERGONOMICS-AND-PRESETS.2b.2a — anvil://catalog/presets resource + MCP profile input` | Code + book API docs; DUT byte-identical; full cargo test green. |
| `KNOB-ERGONOMICS-AND-PRESETS.2b.2b` | `KNOB-ERGONOMICS-AND-PRESETS.2b.2b — SCHEMA-DERIVED knob_catalog + anvil://catalog/knob-schema` | Code + book + KM card; completeness-gated; DUT byte-identical; full cargo test green. **Lane API complete.** |

## Changelog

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
