# Knowledge Map

> **AUTO-GENERATED — DO NOT EDIT.** Regenerate with `knowledge-map/scripts/gen_knowledge_map.sh`.
> Source of truth = YAML front-matter in: `docs/knowledge docs/decisions`. Edit the fact files, never this map.
> A fact is any `.md` whose front-matter has a non-empty `answers:` list.
> **167** facts · **1627** question keys.

## Questions → fact

- "CHANGES.md is 2.6 MB and growing, is that a problem" -> [live-document-size-containment-adoption](docs/decisions/0052-live-document-size-containment-adoption.md) · 2026-08-08
- "ENUMERATION-PARITY says ok but the docs do not name my new id" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "MEMORY.md keeps hitting its byte cap on commits that changed nothing in it" -> [the-resume-pointer-is-updated-when-resumable-state-changes](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) · 2026-08-08
- "MEMORY.md keeps hitting its byte cap, what is actually growing" -> [resume-pointer-holds-one-work-unit-not-a-roster](docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md) · 2026-08-07
- "a book paragraph ends with a dangling word and the next one starts lowercase" -> [paragraph-split-can-cut-a-sentence-in-half](docs/knowledge/paragraph-split-can-cut-a-sentence-in-half.md) · 2026-08-02
- "a card cites a file that no longer exists, what do I do" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "a check fires every session, should I change it" -> [gate-frequency-is-not-evidence](docs/knowledge/gate-frequency-is-not-evidence.md) · 2026-08-01
- "a debt record names a remediation owner but no operation can repay it, now what" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "a docs section contradicts itself — repair it or delete it" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "a gate started failing after I added an explanatory note" -> [an-anti-vacuity-floor-must-be-scoped-to-its-construct](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md) · 2026-08-12
- "a knowledge map card described the wrong mechanism, what stops that" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "a retirement broke citations in other files, who repairs them" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "a task tree closed but the thing it promised did not land" -> [a-delegated-bound-expires-when-its-owner-closes](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md) · 2026-08-12
- "a test failed but captured no stdout or stderr at all" -> [sandbox-clear-during-test-run](docs/knowledge/sandbox-clear-during-test-run.md) · 2026-07-30
- "a tree is paused but its file says active, where should the pause live" -> [resume-pointer-holds-one-work-unit-not-a-roster](docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md) · 2026-08-07
- "always_comb process has no sensitivities" -> [iverilog-compile-matrix-axis](docs/knowledge/iverilog-compile-matrix-axis.md) · 2026-06-05
- "am I qualified to make this scope call" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "anvil hunt flags vs anvil flags" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "are /tmp evidence paths durable" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "are ANVIL presets byte-stable and reproducible" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "are ANVIL's emitted case and casez blocks full and parallel" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "are ANVIL's nine structured-emission surfaces proven downstream-clean together" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "are case casez or for-fold gates function-emitted" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "are enum/typedef or packed multidimensional arrays version-distinctive SV up-opts" -> [mealy-fsm-outputs](docs/decisions/0024-mealy-fsm-outputs.md) · 2026-06-22
- "are local checkout paths allowed in the book" -> [live-doc-path-portability](docs/decisions/0002-live-doc-path-portability.md) · 2026-06-04
- "are max coverage and max diversity the same thing" -> [probability-is-priority-under-mutual-exclusion](docs/knowledge/probability-is-priority-under-mutual-exclusion.md) · 2026-07-30
- "are memory blocks state by instance" -> [memory-identity-boundary](docs/knowledge/memory-identity-boundary.md) · 2026-06-05
- "are microdesign and frontend lanes run through the tool_matrix acceptance columns" -> [signoff-automation-first-increment](docs/decisions/0006-signoff-automation-first-increment.md) · 2026-06-15
- "are new downstream adapters selectable and queryable over MCP" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "are operand_duplication_rate and mux_arm_duplication_rate steerable" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "are shared $HOME stores a policy violation" -> [ssd-volume-exclusivity](docs/decisions/0031-ssd-volume-exclusivity.md) · 2026-07-29
- "are the five post-phase follow-up trees still active" -> [post-phase-followup-frontier-closed](docs/knowledge/post-phase-followup-frontier-closed.md) · 2026-06-05
- "are there dead anchors in the book" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "are there prebuilt ANVIL release binaries" -> [ci-packaging-prebuilt-binaries-and-github-action](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md) · 2026-06-18
- "can ANVIL answer derived queries about a generated artifact" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "can ANVIL bias generation toward under-exercised constructs" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "can ANVIL check frontend manifests with Verilator JSON" -> [verilator-json-frontend-parity](docs/knowledge/verilator-json-frontend-parity.md) · 2026-06-05
- "can ANVIL co-emit two gates that share an input into one task" -> [structured-emission-sixth-surface-multi-output-task](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md) · 2026-06-22
- "can ANVIL compare verilator and yosys accept reject verdicts" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "can ANVIL emit 2023-only or 2017-only constructs" -> [sv-version-targeting](docs/decisions/0009-sv-version-targeting.md) · 2026-06-15
- "can ANVIL emit a 2:1 mux as an if/else statement instead of a ternary" -> [structured-emission-seventh-surface-procedural-if-else](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md) · 2026-06-22
- "can ANVIL emit a 2:1 mux as an if/else statement" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "can ANVIL emit a SystemVerilog function" -> [structured-emission-first-surface-combinational-function](docs/decisions/0012-structured-emission-first-surface-combinational-function.md) · 2026-06-16
- "can ANVIL emit a SystemVerilog generate construct in the DUT lane" -> [structured-emission-second-surface-generate-loop](docs/decisions/0013-structured-emission-second-surface-generate-loop.md) · 2026-06-16
- "can ANVIL emit a SystemVerilog task in the DUT lane" -> [structured-emission-third-surface-combinational-task](docs/decisions/0014-structured-emission-third-surface-combinational-task.md) · 2026-06-16
- "can ANVIL emit a case statement as a chain of if else if" -> [structured-emission-eighth-surface-case-mux-priority-chain](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md) · 2026-06-22
- "can ANVIL emit a casez statement as a chain of if else if with a mask" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "can ANVIL emit a generate for loop with a part-select body" -> [structured-emission-fourth-surface-wide-lane-generate-loop](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md) · 2026-06-17
- "can ANVIL emit a task with multiple output arguments" -> [structured-emission-sixth-surface-multi-output-task](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md) · 2026-06-22
- "can ANVIL emit a unique case or a priority case" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "can ANVIL emit a wildcard casez as an if else if chain with a mask" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "can ANVIL emit an N-way mux as an if else if chain" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "can ANVIL emit an always_comb if else block" -> [structured-emission-seventh-surface-procedural-if-else](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md) · 2026-06-22
- "can ANVIL fold a gate to an input under egraph" -> [combinational-semantic-endpoint-fold](docs/knowledge/combinational-semantic-endpoint-fold.md) · 2026-06-05
- "can ANVIL generate Mealy state-machine outputs" -> [mealy-fsm-outputs](docs/decisions/0024-mealy-fsm-outputs.md) · 2026-06-22
- "can ANVIL generate N-flop CDC synchronizers" -> [n-flop-cdc-synchronizer](docs/knowledge/n-flop-cdc-synchronizer.md) · 2026-06-05
- "can ANVIL merge duplicate FSM blocks" -> [fsm-identity-merge](docs/knowledge/fsm-identity-merge.md) · 2026-06-05
- "can ANVIL merge mutually-recursive registers" -> [bisimulation-flop-merge](docs/knowledge/bisimulation-flop-merge.md) · 2026-06-15
- "can ANVIL merge non-exact feedback flops" -> [identity-deepening-first-extension](docs/decisions/0007-identity-deepening-first-extension.md) · 2026-06-15
- "can ANVIL merge semantically equivalent modules" -> [bounded-semantic-module-identity](docs/knowledge/bounded-semantic-module-identity.md) · 2026-06-05
- "can ANVIL merge whole stateful modules by sequential equivalence" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "can ANVIL render a casez as an if/else if chain" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "can ANVIL render an N-way case as an if/else if chain" -> [structured-emission-eighth-surface-case-mux-priority-chain](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md) · 2026-06-22
- "can ANVIL target a specific SystemVerilog version" -> [sv-version-targeting](docs/decisions/0009-sv-version-targeting.md) · 2026-06-15
- "can ANVIL wrap a whole combinational cone as one function" -> [structured-emission-fifth-surface-cone-function](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md) · 2026-06-17
- "can ANVIL write to /tmp" -> [ssd-volume-exclusivity](docs/decisions/0031-ssd-volume-exclusivity.md) · 2026-07-29
- "can ENUMERATION-PARITY's declared documentation sites be derived instead of hand-listed" -> [enumeration-parity-declared-sites-and-list-scoped-coverage](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) · 2026-07-31
- "can I add a bank to the grandfathered list" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "can I apply an ANVIL preset over MCP" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "can I archive closed task trees out of docs/tasks/" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "can I archive closed task trees to shrink docs/tasks/" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "can I count links to decide whether an archive is safe" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "can I discover ANVIL presets over the API" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "can I fix a citation that points at a file that was deleted" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "can I git add -f the reference cache" -> [reference-cache-stays-untracked-public-repo](docs/decisions/0043-reference-cache-stays-untracked-public-repo.md) · 2026-08-01
- "can I grep -- --x out of --help to get the flag set" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "can I link from an mdBook chapter to a file outside book/src" -> [book-never-links-outside-book-src](docs/decisions/0046-book-never-links-outside-book-src.md) · 2026-08-01
- "can I list ANVIL's presets over the API" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "can I pin a number that counts commits" -> [a-fixpoint-converges-for-content-not-for-history](docs/knowledge/a-fixpoint-converges-for-content-not-for-history.md) · 2026-08-12
- "can I plug a new SystemVerilog tool into ANVIL as an acceptance column" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "can I put a blank line between markdown table rows" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "can I put a note or blockquote in the middle of a markdown table" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "can I reuse DOCTRINE_STAGED_OVERRIDE in a new check" -> [test-seam-bypassing-the-extraction-under-test](docs/knowledge/test-seam-bypassing-the-extraction-under-test.md) · 2026-08-01
- "can I say retired in an evidence field and have a check believe me" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "can I sed the old schema version to the new one" -> [introspection-schema-bump-classification](docs/knowledge/introspection-schema-bump-classification.md) · 2026-08-01
- "can I select slang over the MCP tools arg" -> [slang-adapter](docs/knowledge/slang-adapter.md) · 2026-06-21
- "can I select sv2v over the MCP tools arg" -> [sv2v-adapter](docs/knowledge/sv2v-adapter.md) · 2026-06-18
- "can I set a coverage target over the ANVIL API" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "can I use --report-time on stable rust" -> [a-test-name-can-encode-the-wrong-variable](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md) · 2026-08-12
- "can I use the complement of the doctrine registry as a candidate set" -> [practice-survives-as-a-by-product-not-by-a-gate](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md) · 2026-08-02
- "can a check tell whether a cited file supports the card that cites it" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "can a check verify a promise about a future commit" -> [a-delegated-bound-expires-when-its-owner-closes](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md) · 2026-08-12
- "can a debt baseline increase on one axis and fall on another" -> [an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking](docs/knowledge/an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking.md) · 2026-08-12
- "can a doctrine check call the github api" -> [the-un-bypassable-layer-is-unobserved-by-construction](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) · 2026-08-12
- "can a doctrine check pass because it never read the value" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "can a feature ship CLI-only without an API" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "can a forgotten merge_coverage line make a tool_matrix gate report false coverage" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "can a helper script make people run negative controls correctly" -> [negative-control-carrier-is-the-mutation](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) · 2026-08-01
- "can a landed CHANGES.md entry be moved to its correct position" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "can a lexical predicate tell whether a duration names its endpoints" -> [a-proximity-predicate-is-not-an-endpoint-binding](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) · 2026-08-16
- "can a multi-output task have more than two outputs" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "can a per-part target be unreachable by construction" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "can a reverify leg catch an error in its own denominator" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "can a rollover move open work out of a sealed file" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "can a source comment depend on a documentation file" -> [deleting-a-live-doc-safely](docs/knowledge/deleting-a-live-doc-safely.md) · 2026-07-30
- "can a task file declare zero nodes" -> [a-registration-commit-cannot-name-a-resolvable-id](docs/knowledge/a-registration-commit-cannot-name-a-resolvable-id.md) · 2026-08-13
- "can a yaml run: step contain a colon" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "can an AI agent drive ANVIL to find downstream tool bugs" -> [agent-introspection-mcp-lane](docs/decisions/0004-agent-introspection-mcp-lane.md) · 2026-06-14
- "can an agent drive the whole bug-hunt loop over MCP" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "can an agent supply an arbitrary downstream tool binary" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "can an id contain an underscore or a hyphen in check_enumeration_parity" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "can equivalent flops merge across clock domains" -> [domain-aware-flop-identity](docs/knowledge/domain-aware-flop-identity.md) · 2026-06-05
- "can hierarchy_module_dedup merge structurally different modules" -> [hierarchy-identity-boundary](docs/knowledge/hierarchy-identity-boundary.md) · 2026-06-05
- "can same-shape cones over different inputs merge" -> [endpoint-identity-boundary](docs/knowledge/endpoint-identity-boundary.md) · 2026-06-05
- "can self-holding flops merge" -> [reset-defined-self-hold-flop-identity](docs/knowledge/reset-defined-self-hold-flop-identity.md) · 2026-06-05
- "can semantic gate merge target non-gate nodes" -> [combinational-semantic-endpoint-fold](docs/knowledge/combinational-semantic-endpoint-fold.md) · 2026-06-05
- "can the ANVIL MCP server generate microdesign or frontend artifacts" -> [agent-mcp-expansion-surface](docs/decisions/0005-agent-mcp-expansion-surface.md) · 2026-06-15
- "can the MEMORY.md cap squeeze out the next-frontier pointer itself" -> [gate-frequency-is-not-evidence](docs/knowledge/gate-frequency-is-not-evidence.md) · 2026-08-01
- "can the project reference Macintosh HD" -> [ssd-volume-exclusivity](docs/decisions/0031-ssd-volume-exclusivity.md) · 2026-07-29
- "can two casez arms overlap in anvil output" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "case endcase missing from a consumer grammar" -> [pgen-first-contact-parser-gap](docs/knowledge/pgen-first-contact-parser-gap.md) · 2026-07-29
- "coverage or exact parity for an enumeration pair" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "cross-references in a fenced list break my coverage check" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "decision 0033 says delete the copy, when does that not apply" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "did .10's seal shrink the task-tree collection" -> [a-delegated-bound-expires-when-its-owner-closes](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md) · 2026-08-12
- "did ANVIL adopt the claim-verification standard" -> [a-provenance-tag-is-a-self-tick](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) · 2026-08-15
- "did ANVIL find a parser bug" -> [pgen-first-contact-parser-gap](docs/knowledge/pgen-first-contact-parser-gap.md) · 2026-07-29
- "did retiring CHANGES.md fix the five-section template erosion" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "did the two seeded leg-3 breaches get promoted or re-labelled" -> [a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve](docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md) · 2026-08-15
- "difference between ERE and BRE interval syntax in this repo" -> [never-parse-a-formatter-for-a-semantic-set](docs/knowledge/never-parse-a-formatter-for-a-semantic-set.md) · 2026-07-31
- "do ANVIL's two routing tables disagree and is that a bug" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "do CARGO_HOME and RUSTUP_HOME move to the SSD" -> [ssd-volume-exclusivity](docs/decisions/0031-ssd-volume-exclusivity.md) · 2026-07-29
- "do I have to read every live doc in full at session start" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "do I have to walk every rust file under src before changing code" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "do I need a task tree before changing code" -> [task-tree-and-commit-doctrine](docs/decisions/0001-task-tree-and-commit-doctrine.md) · 2026-06-04
- "do I need to read CHANGES.md or DEVELOPMENT_NOTES.md at bootstrap" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "do I need to read the whole mdBook at session start" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "do backticks protect a pipe character inside a markdown table" -> [gfm-table-unescaped-pipe-drops-content](docs/knowledge/gfm-table-unescaped-pipe-drops-content.md) · 2026-07-31
- "do banked tool_matrix reports survive reboot" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "do book links work when browsing the rendered book locally" -> [book-links-to-the-file-it-stopped-duplicating](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md) · 2026-08-02
- "do downstream tools enforce IEEE 1800 version acceptance" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "do explicit ANVIL CLI flags override a --profile preset" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "do explicit knobs override a preset" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "do new actions have to be invocable via an MCP tool" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "do new knobs have to be settable via the MCP/config API" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "docs/tasks/ aggregate is not bounded by anything" -> [a-delegated-bound-expires-when-its-owner-closes](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md) · 2026-08-12
- "does && protect a cleanup command from a failed commit" -> [gated-workflow-shell-gotchas](docs/knowledge/gated-workflow-shell-gotchas.md) · 2026-07-30
- "does .cursorrules count as a live document" -> [a-clean-residual-only-covers-its-own-universe](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md) · 2026-08-08
- "does .githooks/commit-msg prove a work-unit id exists" -> [a-registration-commit-cannot-name-a-resolvable-id](docs/knowledge/a-registration-commit-cannot-name-a-resolvable-id.md) · 2026-08-13
- "does 0031's append-only rule cover entry POSITION or only entry CONTENT" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "does ANVIL call a task from always_comb" -> [structured-emission-third-surface-combinational-task](docs/decisions/0014-structured-emission-third-surface-combinational-task.md) · 2026-06-16
- "does ANVIL detect tool-version-vs-version divergence" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "does ANVIL emit a Mealy FSM" -> [mealy-fsm-outputs](docs/decisions/0024-mealy-fsm-outputs.md) · 2026-06-22
- "does ANVIL emit a SystemVerilog 2023 soft packed union" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "does ANVIL emit a SystemVerilog 2023 union soft" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "does ANVIL emit a function body with more than one statement" -> [structured-emission-fifth-surface-cone-function](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md) · 2026-06-17
- "does ANVIL emit a function with local variables" -> [structured-emission-fifth-surface-cone-function](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md) · 2026-06-17
- "does ANVIL emit a generate block or genvar" -> [structured-emission-second-surface-generate-loop](docs/decisions/0013-structured-emission-second-surface-generate-loop.md) · 2026-06-16
- "does ANVIL emit a generate for loop" -> [structured-emission-second-surface-generate-loop](docs/decisions/0013-structured-emission-second-surface-generate-loop.md) · 2026-06-16
- "does ANVIL emit a masked if else if priority chain" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "does ANVIL emit a multi-output task" -> [structured-emission-sixth-surface-multi-output-task](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md) · 2026-06-22
- "does ANVIL emit a multi-statement function automatic" -> [structured-emission-fifth-surface-cone-function](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md) · 2026-06-17
- "does ANVIL emit a procedural if/else" -> [structured-emission-seventh-surface-procedural-if-else](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md) · 2026-06-22
- "does ANVIL emit a task automatic with more than one output" -> [structured-emission-sixth-surface-multi-output-task](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md) · 2026-06-22
- "does ANVIL emit a task automatic" -> [structured-emission-third-surface-combinational-task](docs/decisions/0014-structured-emission-third-surface-combinational-task.md) · 2026-06-16
- "does ANVIL emit a wider-lane generate for loop" -> [structured-emission-fourth-surface-wide-lane-generate-loop](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md) · 2026-06-17
- "does ANVIL emit a wider-lane generate-for part-select" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "does ANVIL emit an if else if priority chain" -> [structured-emission-eighth-surface-case-mux-priority-chain](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md) · 2026-06-22
- "does ANVIL emit an indexed part-select inside a generate loop" -> [structured-emission-fourth-surface-wide-lane-generate-loop](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md) · 2026-06-17
- "does ANVIL emit function automatic or task bodies" -> [structured-emission-first-surface-combinational-function](docs/decisions/0012-structured-emission-first-surface-combinational-function.md) · 2026-06-16
- "does ANVIL expose FSM provenance" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "does ANVIL expose a node's GateOp over introspection" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "does ANVIL expose dependency cones over MCP" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "does ANVIL expose memory port provenance" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "does ANVIL expose per-flop reset provenance" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "does ANVIL expose the design module / instance graph" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "does ANVIL expose the flop / register dependency graph" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "does ANVIL generate async FIFOs or pulse synchronizers" -> [n-flop-cdc-synchronizer](docs/knowledge/n-flop-cdc-synchronizer.md) · 2026-06-05
- "does ANVIL handle a multi-bit lane replication as a generate loop" -> [structured-emission-fourth-surface-wide-lane-generate-loop](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md) · 2026-06-17
- "does ANVIL have a --profile preset" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "does ANVIL have a behavioral oracle or shadow simulator" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "does ANVIL have a fuzz minimize reproducer loop" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "does ANVIL have a mixed surface" -> [task-tree-index-is-a-mixed-surface](docs/decisions/0042-task-tree-index-is-a-mixed-surface.md) · 2026-07-31
- "does ANVIL have a slang column" -> [slang-adapter](docs/knowledge/slang-adapter.md) · 2026-06-21
- "does ANVIL have an acceptance divergence finder" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "does ANVIL have an sv2v column" -> [sv2v-adapter](docs/knowledge/sv2v-adapter.md) · 2026-06-18
- "does ANVIL have coverage-steered or coverage-feedback generation" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "does ANVIL have presets or profiles" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "does ANVIL merge mutually-recursive registers" -> [identity-deepening-first-extension](docs/decisions/0007-identity-deepening-first-extension.md) · 2026-06-15
- "does ANVIL merge resetless self-hold flops" -> [reset-defined-self-hold-flop-identity](docs/knowledge/reset-defined-self-hold-flop-identity.md) · 2026-06-05
- "does ANVIL merge retimed state" -> [identity-deepening-first-extension](docs/decisions/0007-identity-deepening-first-extension.md) · 2026-06-15
- "does ANVIL merge sequentially-equivalent modules" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "does ANVIL merge stateful modules by semantic equivalence" -> [bounded-semantic-module-identity](docs/knowledge/bounded-semantic-module-identity.md) · 2026-06-05
- "does ANVIL merge swapped-feedback flops" -> [bisimulation-flop-merge](docs/knowledge/bisimulation-flop-merge.md) · 2026-06-15
- "does ANVIL project a CaseMux to a procedural priority chain" -> [structured-emission-eighth-surface-case-mux-priority-chain](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md) · 2026-06-22
- "does ANVIL project a CasezMux to a procedural masked priority chain" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "does ANVIL re-render a replication as a generate loop" -> [structured-emission-second-surface-generate-loop](docs/decisions/0013-structured-emission-second-surface-generate-loop.md) · 2026-06-16
- "does ANVIL recurse through flops or child instances in a support cone" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "does ANVIL render a mux as a procedural conditional" -> [structured-emission-seventh-surface-procedural-if-else](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md) · 2026-06-22
- "does ANVIL report a memory's addr_width / data_width / kind / single_port" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "does ANVIL report whether an FSM is Moore or Mealy over introspection" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "does ANVIL ship a GitHub Action to fuzz my parser or elaborator" -> [ci-packaging-prebuilt-binaries-and-github-action](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md) · 2026-06-18
- "does ANVIL support IEEE 1800-2017 or 1800-2023" -> [sv-version-targeting](docs/decisions/0009-sv-version-targeting.md) · 2026-06-15
- "does ANVIL wrap a combinational cone as a function" -> [structured-emission-first-surface-combinational-function](docs/decisions/0012-structured-emission-first-surface-combinational-function.md) · 2026-06-16
- "does BOOK-LINK-TARGETS have a control" -> [a-tracked-universe-derivation-is-blind-to-an-untracked-member](docs/decisions/0074-a-tracked-universe-derivation-is-blind-to-an-untracked-member.md) · 2026-08-15
- "does DECIDE DONT ASK apply to how I report as well as what I choose" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "does Verilator expose frontend top localparams and package constants" -> [verilator-json-frontend-parity](docs/knowledge/verilator-json-frontend-parity.md) · 2026-06-05
- "does WORKFLOW-PARSE mean CI is now watched" -> [the-un-bypassable-layer-is-unobserved-by-construction](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) · 2026-08-12
- "does a and b or not b simplify to a" -> [combinational-semantic-endpoint-fold](docs/knowledge/combinational-semantic-endpoint-fold.md) · 2026-06-05
- "does a cross-reference in prose count as a list entry" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "does a gate made only of exemptions need a floor" -> [test-seam-bypassing-the-extraction-under-test](docs/knowledge/test-seam-bypassing-the-extraction-under-test.md) · 2026-08-01
- "does a knob name ending in _emit_prob mean anything" -> [knob-name-suffix-enrolls-a-preset](docs/knowledge/knob-name-suffix-enrolls-a-preset.md) · 2026-08-01
- "does a practice erode when no gate watches it" -> [practice-survives-as-a-by-product-not-by-a-gate](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md) · 2026-08-02
- "does a reverify field prove a card is correct" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "does a self-declared Last updated field detect a stale standing claim" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "does a table row after a blockquote still render" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "does adding a KnobId change the introspection schema version" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "does adding a tool break the allow-list or sandbox discipline" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "does an ANVIL FSM output depend on the current input" -> [mealy-fsm-outputs](docs/decisions/0024-mealy-fsm-outputs.md) · 2026-06-22
- "does anvil count memory and fsm ports when deciding cone absorption" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "does anvil-mcp support an HTTP transport" -> [agent-mcp-expansion-surface](docs/decisions/0005-agent-mcp-expansion-surface.md) · 2026-06-15
- "does anything in this repo parse .github/workflows" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "does cone function emission change the emitted RTL behaviour" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "does cone_function absorption interact safely with the other emit surfaces" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "does cone_function_emit_prob change the default output" -> [structured-emission-fifth-surface-cone-function](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md) · 2026-06-17
- "does counting distinct dates in a file tell you whether it is a log or a status view" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "does coverage steering stay reproducible and byte-stable" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "does decision 0040 already cover document size containment" -> [live-document-size-containment-adoption](docs/decisions/0052-live-document-size-containment-adoption.md) · 2026-08-08
- "does docs/TASK_TREE.md index every task tree" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "does every anvil case block have a default arm" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "does every queryable fact have to be exposed via introspect or analyze" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "does flop merge key on Module::flop_domain" -> [domain-aware-flop-identity](docs/knowledge/domain-aware-flop-identity.md) · 2026-06-05
- "does flop_dependencies keep the other analyze queries byte-identical" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "does fsm_provenance keep the other analyze queries byte-identical" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "does fsm_provenance report num_states / encoding / state_width / is_mealy" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "does full factorization include FSM state" -> [fsm-identity-merge](docs/knowledge/fsm-identity-merge.md) · 2026-06-05
- "does full factorization merge memories" -> [memory-identity-boundary](docs/knowledge/memory-identity-boundary.md) · 2026-06-05
- "does function emission change the emitted RTL behaviour" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "does generate-loop emission change the emitted RTL behaviour" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "does generated mean fresh" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "does grep -E want {0,1} or escaped braces" -> [never-parse-a-formatter-for-a-semantic-set](docs/knowledge/never-parse-a-formatter-for-a-semantic-set.md) · 2026-07-31
- "does hashing stdout capture --metrics or --trace output" -> [negative-control-must-be-able-to-fail](docs/knowledge/negative-control-must-be-able-to-fail.md) · 2026-07-31
- "does hierarchy module dedup prove semantic equivalence" -> [hierarchy-identity-boundary](docs/knowledge/hierarchy-identity-boundary.md) · 2026-06-05
- "does hierarchy module dedup remove unreachable modules" -> [hierarchy-dedup-prune](docs/knowledge/hierarchy-dedup-prune.md) · 2026-06-05
- "does hierarchy_module_dedup change under-instantiation" -> [hierarchy-dedup-prune](docs/knowledge/hierarchy-dedup-prune.md) · 2026-06-05
- "does if/else if priority-chain emission change the emitted RTL behaviour" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "does instance_input_bindings keep the other analyze queries byte-identical" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "does instance_provenance keep the other analyze queries byte-identical" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "does iverilog support unique case" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "does longest_path keep the other analyze queries byte-identical" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "does masked if/else if priority-chain emission change the emitted RTL behaviour" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "does mdbook build check links" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "does mdbook build fail on a broken markdown table" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "does mdbook build fail on a dead link" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "does memory_provenance keep the other analyze queries byte-identical" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "does module_reachability keep the other analyze queries byte-identical" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "does multi-output task emission change the emitted RTL behaviour" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "does node_drivers keep the operand order" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "does node_drivers keep the other analyze queries byte-identical" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "does node_reach keep the other analyze queries byte-identical" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "does node_readers keep the other analyze queries byte-identical" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "does piping to tail hide a command's exit status" -> [gated-workflow-shell-gotchas](docs/knowledge/gated-workflow-shell-gotchas.md) · 2026-07-30
- "does print.html double-count a bad book link" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "does procedural if/else emission change the emitted RTL behaviour" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "does reach_path keep the other analyze queries byte-identical" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "does routed-out MEMORY.md content come back" -> [gate-frequency-is-not-evidence](docs/knowledge/gate-frequency-is-not-evidence.md) · 2026-08-01
- "does semantic gate merge ignore endpoint identity" -> [endpoint-identity-boundary](docs/knowledge/endpoint-identity-boundary.md) · 2026-06-05
- "does sequential module dedup merge modules with memories or FSMs" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "does sharding stop a generated projection from growing" -> [a-bounded-shard-set-must-be-allowed-to-grow](docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md) · 2026-08-16
- "does supersede-never-rewrite forbid repairing a broken pointer" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "does task emission change the emitted RTL behaviour" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "does the ANVIL Action fail my CI on a finding" -> [ci-github-action](docs/knowledge/ci-github-action.md) · 2026-06-21
- "does the ANVIL Action vendor the downstream tools" -> [ci-packaging-prebuilt-binaries-and-github-action](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md) · 2026-06-18
- "does the ANVIL FSM output decode read the transition-select cone" -> [mealy-fsm-outputs](docs/decisions/0024-mealy-fsm-outputs.md) · 2026-06-22
- "does the ANVIL introspection adapter compute new truth" -> [agent-introspection-schema](docs/knowledge/agent-introspection-schema.md) · 2026-06-14
- "does the adapter allow-list pair actually check anything" -> [enumeration-parity-declared-sites-and-list-scoped-coverage](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) · 2026-07-31
- "does the count floor catch a missing id" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "does the coverage_gaps MCP tool recompute coverage" -> [agent-mcp-expansion-surface](docs/decisions/0005-agent-mcp-expansion-surface.md) · 2026-06-15
- "does the divergence detector reuse run_verilator run_yosys run_iverilog" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "does the downstream adapter allow-list pair check anything" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "does the flop_reset_provenance surface keep the other queries byte-identical" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "does the hunt detect warnings and rejects and cross-sim mismatches" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "does the input_reach surface keep output_support byte-identical" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "does the knowledge map check that an evidence path exists" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "does the knowledge map scan docs/decisions as well as docs/knowledge" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "does the sv-version matrix gate change emitted RTL" -> [sv-version-targeted-acceptance-gate](docs/knowledge/sv-version-targeted-acceptance-gate.md) · 2026-06-16
- "does the union soft overlay change behaviour" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "does tool_matrix support Icarus Verilog compile checks" -> [iverilog-compile-matrix-axis](docs/knowledge/iverilog-compile-matrix-axis.md) · 2026-06-05
- "does tool_matrix support slang" -> [slang-adapter](docs/knowledge/slang-adapter.md) · 2026-06-21
- "does tool_matrix support sv2v" -> [sv2v-adapter](docs/knowledge/sv2v-adapter.md) · 2026-06-18
- "does verilator --language reject newer SystemVerilog constructs" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "does verilator 5.046 differentiate 1800-2012 1800-2017 1800-2023" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "does whole-module sequential equivalence retire the combinational module dedup" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "has ANVIL found a real bug in a downstream consumer" -> [pgen-first-contact-parser-gap](docs/knowledge/pgen-first-contact-parser-gap.md) · 2026-07-29
- "how are ANVIL presets defined" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "how are ANVIL's doctrines enforced" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "how are ANVIL's doctrines mechanically enforced" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "how are downstream coverage gaps surfaced over MCP" -> [agent-mcp-expansion-surface](docs/decisions/0005-agent-mcp-expansion-surface.md) · 2026-06-15
- "how bad is a stale not-yet-supported list" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "how big can a document be before a tool refuses to open it" -> [a-capacity-ceiling-is-rarely-one-number](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md) · 2026-08-08
- "how big can a per-part target legitimately get" -> [a-target-no-admissible-derivation-can-reach](docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md) · 2026-08-14
- "how big may MEMORY.md be" -> [a-pointer-file-is-bounded-by-its-section-set](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md) · 2026-08-14
- "how can ANVIL prove a 3-flop CDC synchronizer was generated" -> [n-flop-cdc-synchronizer](docs/knowledge/n-flop-cdc-synchronizer.md) · 2026-06-05
- "how can a census be complete and still miss files" -> [a-clean-residual-only-covers-its-own-universe](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md) · 2026-08-08
- "how deep is a module in the hierarchy / what is its depth from the top" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "how did the seal's authority cost go from 222 to 0" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "how do I add a metric to the introspection document" -> [introspection-schema-bump-classification](docs/knowledge/introspection-schema-bump-classification.md) · 2026-08-01
- "how do I add a new enforced doctrine to ANVIL" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "how do I add a new enforced doctrine" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "how do I add a new steerable knob to ANVIL" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "how do I add a new steerable knob to anvil" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "how do I add slang or sv2v or surelog to ANVIL" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "how do I add the ANVIL GitHub Action to my workflow" -> [ci-github-action](docs/knowledge/ci-github-action.md) · 2026-06-21
- "how do I add the slang elaboration acceptance column" -> [slang-adapter](docs/knowledge/slang-adapter.md) · 2026-06-21
- "how do I add the sv2v transpile acceptance column" -> [sv2v-adapter](docs/knowledge/sv2v-adapter.md) · 2026-06-18
- "how do I amend a claim in the live-doc registry" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "how do I ask a flop's reset kind or reset value over MCP" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "how do I ask what an ANVIL output depends on" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "how do I ask which modules are dead or unreachable over MCP" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "how do I ask which outputs an input drives over MCP" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "how do I audit a defect class properly" -> [defect-class-audit-rules](docs/knowledge/defect-class-audit-rules.md) · 2026-07-30
- "how do I bank a new evidence digest" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "how do I bound a collection whose size grows with the amount of work done" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "how do I bound a part I am not allowed to delete anything from" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "how do I bump the introspection schema version" -> [introspection-schema-bump-classification](docs/knowledge/introspection-schema-bump-classification.md) · 2026-08-01
- "how do I call the anvil-mcp tools" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "how do I capture a command's exit status safely in bash" -> [gated-workflow-shell-gotchas](docs/knowledge/gated-workflow-shell-gotchas.md) · 2026-07-30
- "how do I check a github workflow file parses without pushing" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "how do I check a whitespace-only book edit did not split a sentence" -> [paragraph-split-can-cut-a-sentence-in-half](docs/knowledge/paragraph-split-can-cut-a-sentence-in-half.md) · 2026-08-02
- "how do I check a word-residue measurement before acting on it" -> [an-exact-token-residue-cannot-see-its-own-prefix](docs/knowledge/an-exact-token-residue-cannot-see-its-own-prefix.md) · 2026-08-11
- "how do I check that a CHANGES.md entry was added at the top" -> [changes-entry-placement-authoring-path-check](docs/decisions/0045-changes-entry-placement-authoring-path-check.md) · 2026-08-01
- "how do I check that a steer actually changed generation" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "how do I check the front-door completeness clause mechanically" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "how do I check whether all X really funnel through one place" -> [defect-class-audit-rules](docs/knowledge/defect-class-audit-rules.md) · 2026-07-30
- "how do I choose between an archive transition, a reclassification and an exemption" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "how do I choose the universe for a census" -> [a-clean-residual-only-covers-its-own-universe](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md) · 2026-08-08
- "how do I close a file to writes without retiring the strategy in it" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "how do I commit and clear the message file safely" -> [gated-workflow-shell-gotchas](docs/knowledge/gated-workflow-shell-gotchas.md) · 2026-07-30
- "how do I confirm the anvil hunt loop works end to end" -> [bug-hunt-cli](docs/knowledge/bug-hunt-cli.md) · 2026-06-17
- "how do I confirm the divergence detector works end to end" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "how do I continuously fuzz my downstream tool against ANVIL" -> [ci-packaging-prebuilt-binaries-and-github-action](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md) · 2026-06-18
- "how do I correct a landed number without rewriting it" -> [a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve](docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md) · 2026-08-15
- "how do I count CHANGES.md provenance lines correctly" -> [changes-entry-placement-authoring-path-check](docs/decisions/0045-changes-entry-placement-authoring-path-check.md) · 2026-08-01
- "how do I count the CLI flags of a clap app" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "how do I decide between a gate, a redesign, and a recorded acceptance" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "how do I decide between sealing a collection and splitting its parts" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "how do I decide whether a doc claim is a standing claim or a historical record" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "how do I decide whether to split a task leaf into per-subject children" -> [an-operation-that-has-never-had-a-subject-is-not-a-bound](docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) · 2026-08-14
- "how do I declare an unreachable limit without storing the set it applies to" -> [a-target-no-admissible-derivation-can-reach](docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md) · 2026-08-14
- "how do I delete a section from a live document without losing information" -> [deleting-a-live-doc-safely](docs/knowledge/deleting-a-live-doc-safely.md) · 2026-07-30
- "how do I derive a cap for a live doc instead of fitting it to current size" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "how do I derive an anvil steering config from coverage" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "how do I derive an authoritative flag set without trusting --help" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "how do I derive the set of config fields with no CLI flag" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "how do I detect a mixed surface without a distinct-date count" -> [task-tree-index-is-a-mixed-surface](docs/decisions/0042-task-tree-index-is-a-mixed-surface.md) · 2026-07-31
- "how do I detect tool-version-vs-version disagreement" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "how do I detect when one tool accepts and another rejects ANVIL output" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "how do I dispose of a live document part that is out of headroom" -> [a-rollover-adopts-the-open-work-it-cannot-rewrite](docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) · 2026-08-13
- "how do I drive the bug-hunt loop without writing my own script" -> [bug-hunt-cli](docs/knowledge/bug-hunt-cli.md) · 2026-06-17
- "how do I find markdown table rows that are not in a table" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "how do I find markdown table rows that silently lose content" -> [gfm-table-unescaped-pipe-drops-content](docs/knowledge/gfm-table-unescaped-pipe-drops-content.md) · 2026-07-31
- "how do I find self-feedback registers (counters/accumulators) over MCP" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "how do I find the expensive tests in a cargo test target" -> [a-test-name-can-encode-the-wrong-variable](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md) · 2026-08-12
- "how do I find verilator-vs-yosys acceptance disagreements" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "how do I fire every control in this repository" -> [a-constructed-fixture-protects-the-input-not-the-premise](docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md) · 2026-08-15
- "how do I fix an entry that was appended to the bottom of a newest-first file" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "how do I free space in MEMORY.md without trimming prose" -> [resume-pointer-holds-one-work-unit-not-a-roster](docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md) · 2026-08-07
- "how do I fuzz a downstream tool with the anvil CLI" -> [bug-hunt-cli](docs/knowledge/bug-hunt-cli.md) · 2026-06-17
- "how do I fuzz my SystemVerilog tool with ANVIL in CI" -> [ci-packaging-prebuilt-binaries-and-github-action](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md) · 2026-06-18
- "how do I gate a property of a change rather than a property of the tree" -> [a-change-scoped-gate-must-name-its-comparison-basis](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md) · 2026-08-14
- "how do I get ANVIL release binaries" -> [ci-packaging-prebuilt-binaries-and-github-action](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md) · 2026-06-18
- "how do I get ANVIL to co-emit several gates in one task with multiple outputs" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "how do I get ANVIL to emit an always_comb if else block" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "how do I get ANVIL to emit an always_comb if else if chain instead of a case" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "how do I get ANVIL to emit an always_comb masked if else if chain instead of a casez" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "how do I get ANVIL to print a function automatic" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "how do I get ANVIL to print a generate block or genvar" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "how do I get ANVIL to print a task or always_comb task call" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "how do I get ANVIL to wrap a whole cone in one function automatic" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "how do I get a Mealy state machine output from ANVIL" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "how do I get a reproducer bundle from anvil hunt" -> [bug-hunt-cli](docs/knowledge/bug-hunt-cli.md) · 2026-06-17
- "how do I get the ordered chain of gates between an output and a leaf" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "how do I get the per-FSM or per-memory reach in ANVIL" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "how do I give a collection a complete front door" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "how do I hold a historical fact that cannot be repaired" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "how do I know a doctrine check actually checks anything" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "how do I know if a new flag needs a USER_GUIDE row" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "how do I know my mutation mutated what I meant" -> [matched-mutation-is-not-the-intended-mutation](docs/knowledge/matched-mutation-is-not-the-intended-mutation.md) · 2026-08-02
- "how do I know my negative control actually proves anything" -> [negative-control-must-be-able-to-fail](docs/knowledge/negative-control-must-be-able-to-fail.md) · 2026-07-31
- "how do I land a size repair without raising a pinned baseline" -> [an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking](docs/knowledge/an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking.md) · 2026-08-12
- "how do I link from a book chapter to a repo-root file like USER_GUIDE.md" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "how do I link-check a rendered mdBook" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "how do I lint a generated module written to a fixed path" -> [verilator-declfilename-on-fixed-filename-dumps](docs/knowledge/verilator-declfilename-on-fixed-filename-dumps.md) · 2026-07-30
- "how do I make ANVIL emit a Mealy FSM" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "how do I make ANVIL emit a combinational function" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "how do I make ANVIL emit a generate for loop" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "how do I make ANVIL emit a masked if/else if priority chain" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "how do I make ANVIL emit a multi-gate cone function" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "how do I make ANVIL emit a multi-output task" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "how do I make ANVIL emit a priority case statement" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "how do I make ANVIL emit a procedural if/else if priority chain" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "how do I make ANVIL emit a procedural if/else" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "how do I make ANVIL emit a task automatic" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "how do I make ANVIL emit a union soft overlay" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "how do I make ANVIL emit a unique case statement" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "how do I make ANVIL emit more of a specific construct" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "how do I make a citation self-describing" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "how do I make a generated index trustworthy" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "how do I make anvil hunt write reproducer bundles to a directory" -> [bug-hunt-cli](docs/knowledge/bug-hunt-cli.md) · 2026-06-17
- "how do I make the LRM durable without committing it" -> [reference-cache-stays-untracked-public-repo](docs/decisions/0043-reference-cache-stays-untracked-public-repo.md) · 2026-08-01
- "how do I map a child input back to the parent node in ANVIL" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "how do I measure a file's size before my own changes" -> [baseline-from-git-show-not-the-worktree](docs/knowledge/baseline-from-git-show-not-the-worktree.md) · 2026-07-30
- "how do I measure how often each structured-emission surface fires" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "how do I measure whether a document can actually be read" -> [a-capacity-ceiling-is-rarely-one-number](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md) · 2026-08-08
- "how do I merge sequentially-equivalent stateful modules" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "how do I name the successor of a sealed task tree" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "how do I narrow a floor without losing its coverage" -> [an-anti-vacuity-floor-must-be-scoped-to-its-construct](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md) · 2026-08-12
- "how do I negative-control a doctrine check" -> [test-seam-bypassing-the-extraction-under-test](docs/knowledge/test-seam-bypassing-the-extraction-under-test.md) · 2026-08-01
- "how do I open the opaque InstanceOutput leaf in ANVIL introspection" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "how do I order size remediation work across many parts" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "how do I pick a carrier file for a negative control" -> [saturated-instrument-cannot-discriminate](docs/knowledge/saturated-instrument-cannot-discriminate.md) · 2026-08-07
- "how do I pick the denominator for a practice audit" -> [practice-survives-as-a-by-product-not-by-a-gate](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md) · 2026-08-02
- "how do I pin the ANVIL Action to a release" -> [ci-github-action](docs/knowledge/ci-github-action.md) · 2026-06-21
- "how do I point at a section of a repo-root doc from the book" -> [book-never-links-outside-book-src](docs/decisions/0046-book-never-links-outside-book-src.md) · 2026-08-01
- "how do I promote a scratch producer without changing its measurement" -> [a-tracked-universe-derivation-is-blind-to-an-untracked-member](docs/decisions/0074-a-tracked-universe-derivation-is-blind-to-an-untracked-member.md) · 2026-08-15
- "how do I prove a GFM table cell was lifted into a list correctly" -> [clause-boundary-is-destroyed-by-the-list-conversion](docs/knowledge/clause-boundary-is-destroyed-by-the-list-conversion.md) · 2026-08-02
- "how do I prove a documentation deletion lost nothing" -> [deleting-a-live-doc-safely](docs/knowledge/deleting-a-live-doc-safely.md) · 2026-07-30
- "how do I prove a full/parallel case claim over a real corpus" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "how do I prove a lift moved text without losing any of it" -> [clause-boundary-is-destroyed-by-the-list-conversion](docs/knowledge/clause-boundary-is-destroyed-by-the-list-conversion.md) · 2026-08-02
- "how do I prove a parser repair changed no measurement" -> [an-anti-vacuity-floor-must-be-scoped-to-its-construct](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md) · 2026-08-12
- "how do I prove a zero in a measurement is real" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "how do I prove an inventory is complete" -> [a-clean-residual-only-covers-its-own-universe](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md) · 2026-08-08
- "how do I prove content is duplicate before changing the rule that produces it" -> [a-one-value-field-is-not-a-completion-journal](docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md) · 2026-08-13
- "how do I put a pipe character in a markdown table cell" -> [gfm-table-unescaped-pipe-drops-content](docs/knowledge/gfm-table-unescaped-pipe-drops-content.md) · 2026-07-31
- "how do I query ANVIL's achieved construct coverage" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "how do I query ANVIL's knob catalog over MCP" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "how do I query the ANVIL knob catalog over MCP" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "how do I read the anvil API contract" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "how do I reclassify a surface without silently deleting its checks" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "how do I record that another task owns a surface's limit" -> [a-delegated-bound-expires-when-its-owner-closes](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md) · 2026-08-12
- "how do I render a CaseMux as an if/else if priority chain instead of a parallel case" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "how do I render a CasezMux as a masked if/else if priority chain instead of a parallel casez" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "how do I render a mux as a procedural conditional instead of a ternary" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "how do I revert one experimental edit without losing others" -> [baseline-from-git-show-not-the-worktree](docs/knowledge/baseline-from-git-show-not-the-worktree.md) · 2026-07-30
- "how do I run ANVIL in CI" -> [ci-packaging-prebuilt-binaries-and-github-action](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md) · 2026-06-18
- "how do I run a downstream-tool bug hunt over MCP vs the CLI" -> [bug-hunt-cli](docs/knowledge/bug-hunt-cli.md) · 2026-06-17
- "how do I run a turnkey downstream bug hunt with ANVIL" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "how do I run an acceptance-divergence check" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "how do I run anvil hunt from the command line" -> [bug-hunt-cli](docs/knowledge/bug-hunt-cli.md) · 2026-06-17
- "how do I run anvil hunt with divergence detection" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "how do I run slang on ANVIL output" -> [slang-adapter](docs/knowledge/slang-adapter.md) · 2026-06-21
- "how do I run sv2v on ANVIL output" -> [sv2v-adapter](docs/knowledge/sv2v-adapter.md) · 2026-06-18
- "how do I run the doctrine checks" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "how do I safely run a repo-wide string replacement" -> [sweep-must-not-rewrite-its-own-subject](docs/knowledge/sweep-must-not-rewrite-its-own-subject.md) · 2026-07-30
- "how do I satisfy full-factorization without merging work items" -> [a-shared-host-is-not-a-shared-leaf](docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md) · 2026-08-13
- "how do I scope an anti-vacuity floor" -> [an-anti-vacuity-floor-must-be-scoped-to-its-construct](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md) · 2026-08-12
- "how do I see inside a child instance over MCP" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "how do I see the deepest dependency chain of an output over MCP" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "how do I see the longest forward path a node drives over MCP" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "how do I see what a node ultimately drives over MCP" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "how do I see what feeds a memory's write data or write enable over MCP" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "how do I see what feeds an FSM's sel input over MCP" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "how do I see what the parent feeds each child input over MCP" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "how do I set ANVIL's config-file-only knobs from the CLI" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "how do I set ANVIL's config-file-only knobs from the CLI" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "how do I set a size target for a document a session must read in full" -> [a-capacity-ceiling-is-rarely-one-number](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md) · 2026-08-08
- "how do I steer all nine emit-projection surfaces at once" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "how do I stop a grandfather list from becoming an escape hatch" -> [doctrine-check-must-classify-not-guess](docs/knowledge/doctrine-check-must-classify-not-guess.md) · 2026-07-30
- "how do I stop a negative control passing on a sabotage that never applied" -> [negative-control-carrier-is-the-mutation](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) · 2026-08-01
- "how do I stop a one-value field from growing into a journal" -> [a-one-value-field-is-not-a-completion-journal](docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md) · 2026-08-13
- "how do I stop a resume pointer from needing to be trimmed every session" -> [a-pointer-file-is-bounded-by-its-section-set](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md) · 2026-08-14
- "how do I stop an extractor from silently skipping an item" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "how do I surface a decision I have already made" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "how do I tell a cap that is too small from a cap measuring the wrong thing" -> [a-standard-and-a-view-under-one-cap](docs/decisions/0069-a-standard-and-a-view-under-one-cap.md) · 2026-08-14
- "how do I tell an authoritative enumeration from a shadow one" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "how do I tell whether a coverage check is vacuous" -> [enumeration-parity-declared-sites-and-list-scoped-coverage](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) · 2026-07-31
- "how do I tell whether a generated module contains a memory" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "how do I tell whether a generated module contains an FSM" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "how do I tell whether a module used a packed aggregate interface" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "how do I tell whether a sweep had good recall or just got lucky" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "how do I tell whether an archive transition would actually bound a collection" -> [an-operation-that-has-never-had-a-subject-is-not-a-bound](docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) · 2026-08-14
- "how do I test a script that reads git diff --cached" -> [test-seam-bypassing-the-extraction-under-test](docs/knowledge/test-seam-bypassing-the-extraction-under-test.md) · 2026-08-01
- "how do I test whether a coverage check is vacuous" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "how do I test whether a doctrine's remedy is the wrong one" -> [gate-frequency-is-not-evidence](docs/knowledge/gate-frequency-is-not-evidence.md) · 2026-08-01
- "how do I test whether a rule about process actually predicts anything" -> [practice-survives-as-a-by-product-not-by-a-gate](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md) · 2026-08-02
- "how do I trace a signal across the module boundary with analyze" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "how do I turn on ANVIL structured emission from the CLI" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "how do I turn on case_mux_if_emit_prob" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "how do I turn on casez_mux_if_emit_prob" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "how do I turn on cone_function_emit_prob" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "how do I turn on fsm_mealy_prob" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "how do I turn on function_emit_prob" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "how do I turn on generate_loop_emit_prob" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "how do I turn on multi_output_task_emit_prob" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "how do I turn on mux_if_emit_prob" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "how do I turn on priority_case_prob" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "how do I turn on task_emit_prob" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "how do I turn on the tool_matrix divergence column" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "how do I turn on unique_case_prob" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "how do I use a locally-built anvil with the Action (anvil-bin)" -> [ci-github-action](docs/knowledge/ci-github-action.md) · 2026-06-21
- "how do I use the anvil --steer flag" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "how do I validate a new analysis tool" -> [run-a-new-tool-against-real-output](docs/knowledge/run-a-new-tool-against-real-output.md) · 2026-07-30
- "how do I walk the ANVIL construction DAG in either direction" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "how do I walk the ANVIL gate graph fan-out one hop at a time over MCP" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "how do I walk the ANVIL gate graph one hop at a time over MCP" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "how do I write a control row that will not go stale" -> [a-constructed-fixture-protects-the-input-not-the-premise](docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md) · 2026-08-15
- "how do I write a gate for a path rule without inheriting the sweep's blind spot" -> [sweep-must-not-rewrite-its-own-subject](docs/knowledge/sweep-must-not-rewrite-its-own-subject.md) · 2026-07-30
- "how do I write a one-sided size assertion without firing on compliance" -> [a-change-scoped-gate-must-name-its-comparison-basis](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md) · 2026-08-14
- "how do I write a shell echo with a colon in a workflow step" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "how do an ANVIL module's registers feed each other" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "how do non-DUT lanes reach the MCP interface" -> [agent-mcp-expansion-surface](docs/decisions/0005-agent-mcp-expansion-surface.md) · 2026-06-15
- "how do you find every knob-roll site in anvil" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "how does ANVIL add a new downstream tool" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "how does ANVIL address a flop D cone in analyze" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "how does ANVIL classify a tool verdict accept warn reject" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "how does ANVIL compute flop dependencies" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "how does ANVIL compute input_reach" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "how does ANVIL compute module reachability" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "how does ANVIL detect when one tool accepts and another rejects" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "how does ANVIL differ from --diff-sim for finding tool bugs" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "how does ANVIL discover which downstream tools are installed" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "how does ANVIL down-gate a union soft slice below 2023" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "how does ANVIL emit a co-supported-sink task" -> [structured-emission-sixth-surface-multi-output-task](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md) · 2026-06-22
- "how does ANVIL emit a combinational task as an emit-projection" -> [structured-emission-third-surface-combinational-task](docs/decisions/0014-structured-emission-third-surface-combinational-task.md) · 2026-06-16
- "how does ANVIL emit a generate-for as an emit-projection" -> [structured-emission-second-surface-generate-loop](docs/decisions/0013-structured-emission-second-surface-generate-loop.md) · 2026-06-16
- "how does ANVIL emit a heterogeneous-width packed union" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "how does ANVIL emit a procedural conditional mux" -> [structured-emission-seventh-surface-procedural-if-else](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md) · 2026-06-22
- "how does ANVIL emit a wildcard casez priority mux" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "how does ANVIL emit an N-way priority mux" -> [structured-emission-eighth-surface-case-mux-priority-chain](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md) · 2026-06-22
- "how does ANVIL emit richer structured SystemVerilog" -> [structured-emission-first-surface-combinational-function](docs/decisions/0012-structured-emission-first-surface-combinational-function.md) · 2026-06-16
- "how does ANVIL extend the Phase-6 FSM motif with input-dependent outputs" -> [mealy-fsm-outputs](docs/decisions/0024-mealy-fsm-outputs.md) · 2026-06-22
- "how does ANVIL extract facts from slang --ast-json" -> [slang-adapter](docs/knowledge/slang-adapter.md) · 2026-06-21
- "how does ANVIL generalize run_verilator run_yosys run_iverilog" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "how does ANVIL handle duplicate operands in an emitted function" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "how does ANVIL know the case statement is full and parallel" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "how does ANVIL merge sequentially equivalent flops beyond exact self-hold" -> [bisimulation-flop-merge](docs/knowledge/bisimulation-flop-merge.md) · 2026-06-15
- "how does ANVIL open the opaque FsmOut leaf boundary" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "how does ANVIL open the opaque MemRead leaf boundary" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "how does ANVIL prove a memory module and an FSM module in one design" -> [signoff-knob-sweep-gate](docs/knowledge/signoff-knob-sweep-gate.md) · 2026-06-15
- "how does ANVIL prove aggregate_array_prob selected an array-packed aggregate" -> [signoff-knob-sweep-gate](docs/knowledge/signoff-knob-sweep-gate.md) · 2026-06-15
- "how does ANVIL prove an up-opted 2023 construct is downstream-accepted" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "how does ANVIL prove operand_duplication_rate fired" -> [signoff-knob-sweep-gate](docs/knowledge/signoff-knob-sweep-gate.md) · 2026-06-15
- "how does ANVIL prove two whole stateful leaf modules sequentially equivalent in code" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "how does ANVIL prove version-targeted RTL is accepted by downstream tools" -> [sv-version-targeted-acceptance-gate](docs/knowledge/sv-version-targeted-acceptance-gate.md) · 2026-06-16
- "how does ANVIL prove version-targeted RTL is accepted by downstream tools" -> [sv-version-targeting](docs/decisions/0009-sv-version-targeting.md) · 2026-06-15
- "how does ANVIL remove hidden bias from the adversarial knob sweep" -> [signoff-automation-first-increment](docs/decisions/0006-signoff-automation-first-increment.md) · 2026-06-15
- "how does ANVIL render a W-bit replication as a generate for loop" -> [structured-emission-fourth-surface-wide-lane-generate-loop](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md) · 2026-06-17
- "how does ANVIL render a combinational cone as a function automatic" -> [structured-emission-fifth-surface-cone-function](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md) · 2026-06-17
- "how does ANVIL render a multi-bit lane replication as a generate loop" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "how does ANVIL render a multi-statement cone function body" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "how does ANVIL render an emitted combinational task" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "how does ANVIL render an emitted function automatic" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "how does ANVIL render an emitted generate for loop" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "how does ANVIL report a flop's mux kind or default behavior" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "how does ANVIL run Verilator in a specific SystemVerilog language mode" -> [sv-version-targeted-acceptance-gate](docs/knowledge/sv-version-targeted-acceptance-gate.md) · 2026-06-16
- "how does ANVIL steer generation without generate-then-filter" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "how does ANVIL target a chosen SystemVerilog standard" -> [sv-version-targeting](docs/decisions/0009-sv-version-targeting.md) · 2026-06-15
- "how does SESSION_BOOTSTRAP.md relate to MEMORY_ARCHITECTURE.md section 5" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "how does a knob get added to a --profile automatically" -> [knob-name-suffix-enrolls-a-preset](docs/knowledge/knob-name-suffix-enrolls-a-preset.md) · 2026-08-01
- "how does a reader navigate a sharded knowledge map" -> [a-bounded-shard-set-must-be-allowed-to-grow](docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md) · 2026-08-16
- "how does a sealed task tree keep its work-unit ids resolvable" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "how does an ANVIL agent ask what coverage is not yet exercised" -> [agent-mcp-expansion-surface](docs/decisions/0005-agent-mcp-expansion-surface.md) · 2026-06-15
- "how does an agent ask what drives output Y over MCP" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "how does an agent query a generated module's structure semantically" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "how does an agent query a generated module's support cone over MCP" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "how does anvil stop a second knob-roll primitive from being written" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "how does the ANVIL Action find its release binary" -> [ci-github-action](docs/knowledge/ci-github-action.md) · 2026-06-21
- "how does the bug-hunt loop compose validate and minimize" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "how does the matrix run Verilator --language 1800-2017 or 1800-2023" -> [sv-version-targeted-acceptance-gate](docs/knowledge/sv-version-targeted-acceptance-gate.md) · 2026-06-16
- "how does the sv-version gate prove the union soft up-opt" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "how is CODE-CHANGE-EVIDENCE enforced" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "how is a child instance addressed in instance_input_bindings" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "how is a child instance addressed in the analyze tool" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "how is a child-instance output addressed as a reach source" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "how is a closure claim re-verified when its banked artifact is gone" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "how is a flop addressed in the analyze tool" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "how is a flop addressed in the analyze tool" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "how is a longest_path target addressed" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "how is a memory addressed in the analyze tool" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "how is a module addressed in the analyze tool" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "how is a node_reach target addressed" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "how is a reach_path sink addressed" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "how is a sealed file proved immutable" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "how is acceptance divergence different from --diff-sim" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "how is acceptance divergence surfaced over MCP" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "how is an ANVIL FSM output Moore vs Mealy" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "how is an FSM addressed in the analyze tool" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "how is an IR node addressed in the analyze tool" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "how is an IR node's fan-out addressed in the analyze tool" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "how is deep semantic introspection kept SCHEMA-DERIVED" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "how is emit-surface co-occurrence proven without a new identifier token" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "how is longest_path's path made deterministic / unique" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "how is node_drivers different from output_support" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "how is node_readers different from node_drivers" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "how is task emission different from function emission" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "how is the ANVIL introspection schema kept from drifting" -> [agent-introspection-schema](docs/knowledge/agent-introspection-schema.md) · 2026-06-14
- "how is the README growth guard enforced" -> [readme-landing-page-restoration](docs/decisions/0036-readme-landing-page-restoration.md) · 2026-07-30
- "how is the bisimulation flop merge proven sound and downstream-clean" -> [bisimulation-flop-merge](docs/knowledge/bisimulation-flop-merge.md) · 2026-06-15
- "how is the bisimulation flop merge proven sound" -> [identity-deepening-first-extension](docs/decisions/0007-identity-deepening-first-extension.md) · 2026-06-15
- "how is the bug-hunt loop sandboxed and reproducible" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "how is the case-mux-if emit surface proven downstream-clean" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "how is the casez-mux-if emit surface proven downstream-clean" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "how is the combinational function emit surface proven downstream-clean" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "how is the combinational task emit surface proven downstream-clean" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "how is the cone function different from the single-gate function_emit surface" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "how is the cone function emit surface proven downstream-clean" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "how is the generate for loop emit surface proven downstream-clean" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "how is the if/else if priority chain different from the case render or the 2:1 mux if/else" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "how is the masked if/else if chain different from the casez render or the bare-equality case-mux chain" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "how is the multi-output task different from the single-gate task_emit surface" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "how is the multi-output task emit surface proven downstream-clean" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "how is the mux-if emit surface proven downstream-clean" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "how is the procedural if/else different from CaseMux / casez" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "how is the union soft overlay rendered" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "how is this different from TABLE-RENDER-FIDELITY" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "how is whole-module sequential equivalence proven sound" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "how long can a broken CI workflow go unnoticed" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "how long does tests/pipeline.rs take locally" -> [a-test-name-can-encode-the-wrong-variable](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md) · 2026-08-12
- "how long was ANVIL's CI red before anyone noticed" -> [the-un-bypassable-layer-is-unobserved-by-construction](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) · 2026-08-12
- "how many ANVIL knobs are config-file-only" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "how many CHANGES.md entries are misplaced" -> [changes-entry-placement-authoring-path-check](docs/decisions/0045-changes-entry-placement-authoring-path-check.md) · 2026-08-01
- "how many anvil knobs are config-file-only" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "how many endpoint bits can semantic gate merge prove" -> [semantic-proof-budget](docs/knowledge/semantic-proof-budget.md) · 2026-06-05
- "how many fact cards have evidence but no reverify" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "how many interval claims are published in ANVIL's decision records" -> [a-proximity-predicate-is-not-an-endpoint-binding](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) · 2026-08-16
- "how many knowledge map evidence citations are broken" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "how many knowledge map facts are there" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "how many links does the anvil book have" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "how many modules does a depth-5 branching-4 design have" -> [a-test-name-can-encode-the-wrong-variable](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md) · 2026-08-12
- "how many ordering defects does CHANGES.md actually have" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "how many outputs can a multi-output task have" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "how many published claims in docs/tasks name a producer a reader can re-run" -> [a-provenance-tag-is-a-self-tick](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) · 2026-08-15
- "how many roll sites does an emit-projection knob have" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "how many structured-emission surfaces can one ANVIL module carry at once" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "how many tracked scripts write scratch off the repository volume" -> [a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve](docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md) · 2026-08-15
- "how many unpushed commits are acceptable" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "how much does running tests in parallel distort a timing measurement" -> [a-test-name-can-encode-the-wrong-variable](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md) · 2026-08-12
- "how much headroom is left in MEMORY.md before something load-bearing must go" -> [gate-frequency-is-not-evidence](docs/knowledge/gate-frequency-is-not-evidence.md) · 2026-08-01
- "how much of MEMORY.md is layer-C content" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "how much of docs/tasks/ is protected evidence" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "how much of the repo should I read before making a change" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "how much of the task-tree index row is already held elsewhere" -> [a-standard-and-a-view-under-one-cap](docs/decisions/0069-a-standard-and-a-view-under-one-cap.md) · 2026-08-14
- "how often should I push to the remote" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "how severe is a forgotten merge_coverage line" -> [defect-class-audit-rules](docs/knowledge/defect-class-audit-rules.md) · 2026-07-30
- "how severe is a forgotten merge_coverage line" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "how should I rank which duplicated list to fix first" -> [defect-class-audit-rules](docs/knowledge/defect-class-audit-rules.md) · 2026-07-30
- "how should I read the anatomy of a duplicate proof" -> [an-exact-token-residue-cannot-see-its-own-prefix](docs/knowledge/an-exact-token-residue-cannot-see-its-own-prefix.md) · 2026-08-11
- "how should KNOWLEDGE_MAP.md be sharded" -> [a-bounded-shard-set-must-be-allowed-to-grow](docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md) · 2026-08-16
- "how should a book chapter reference USER_GUIDE.md or another repo-root file" -> [book-never-links-outside-book-src](docs/decisions/0046-book-never-links-outside-book-src.md) · 2026-08-01
- "how should a docs-side enumeration be marked for checking" -> [enumeration-parity-declared-sites-and-list-scoped-coverage](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) · 2026-07-31
- "how should a fact card cite a constant" -> [introspection-schema-bump-classification](docs/knowledge/introspection-schema-bump-classification.md) · 2026-08-01
- "how should a registry name a bounding operation" -> [a-delegated-bound-expires-when-its-owner-closes](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md) · 2026-08-12
- "how should a sweep record its result so its coverage can be audited" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "how should an enumeration be marked so a check can read it" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "how should mutually exclusive emit probabilities be calibrated" -> [probability-is-priority-under-mutual-exclusion](docs/knowledge/probability-is-priority-under-mutual-exclusion.md) · 2026-07-30
- "how should project file paths be written in live docs" -> [live-doc-path-portability](docs/decisions/0002-live-doc-path-portability.md) · 2026-06-04
- "how should the book reference content it used to duplicate" -> [book-links-to-the-file-it-stopped-duplicating](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md) · 2026-08-02
- "how would ANVIL prove two stateful modules equivalent" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "is 'only as strong as CI actually running' a real limit or a formality" -> [the-un-bypassable-layer-is-unobserved-by-construction](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) · 2026-08-12
- "is --divergence a stale row in USER_GUIDE" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "is --sv-version default-off / byte-identical" -> [sv-version-targeting](docs/decisions/0009-sv-version-targeting.md) · 2026-06-15
- "is ANVIL case-mux priority-chain emission default-off and byte-identical" -> [structured-emission-eighth-surface-case-mux-priority-chain](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md) · 2026-06-22
- "is ANVIL casez-mux priority-chain emission default-off and byte-identical" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "is ANVIL fully automatable via API" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "is ANVIL function emission combinational only" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "is ANVIL function emission default-off and byte-identical" -> [structured-emission-first-surface-combinational-function](docs/decisions/0012-structured-emission-first-surface-combinational-function.md) · 2026-06-16
- "is ANVIL generate emission default-off and byte-identical" -> [structured-emission-second-surface-generate-loop](docs/decisions/0013-structured-emission-second-surface-generate-loop.md) · 2026-06-16
- "is ANVIL generate-loop emission combinational only" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "is ANVIL multi-output task emission default-off and byte-identical" -> [structured-emission-sixth-surface-multi-output-task](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md) · 2026-06-22
- "is ANVIL procedural if/else emission default-off and byte-identical" -> [structured-emission-seventh-surface-procedural-if-else](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md) · 2026-06-22
- "is ANVIL task emission combinational only" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "is ANVIL task emission default-off and byte-identical" -> [structured-emission-third-surface-combinational-task](docs/decisions/0014-structured-emission-third-surface-combinational-task.md) · 2026-06-16
- "is CODEBASE_ANALYSIS.md a substitute for reading the source" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "is MEMORY.md a rotating log with entries to overwrite" -> [gate-frequency-is-not-evidence](docs/knowledge/gate-frequency-is-not-evidence.md) · 2026-08-01
- "is MEMORY.md within its size limit" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "is SIGNOFF-SURFACE-EXPANSION closed" -> [post-phase-followup-frontier-closed](docs/knowledge/post-phase-followup-frontier-closed.md) · 2026-06-05
- "is `assert needle in text` enough before a scripted replace" -> [matched-mutation-is-not-the-intended-mutation](docs/knowledge/matched-mutation-is-not-the-intended-mutation.md) · 2026-08-02
- "is a DECLFILENAME warning a generator bug" -> [verilator-declfilename-on-fixed-filename-dumps](docs/knowledge/verilator-declfilename-on-fixed-filename-dumps.md) · 2026-07-30
- "is a Mealy output a behaviour-preserving emit-projection like the structured surfaces" -> [mealy-fsm-outputs](docs/decisions/0024-mealy-fsm-outputs.md) · 2026-06-22
- "is a TOOLBOX entry enough to enforce a control practice" -> [negative-control-carrier-is-the-mutation](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) · 2026-08-01
- "is a byte limit enough to model a read path" -> [a-capacity-ceiling-is-rarely-one-number](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md) · 2026-08-08
- "is a dated claim history and therefore exempt from a sweep" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "is a heterogeneous-width packed union legal before SystemVerilog 2023" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "is a line count a safe axis to pin a baseline on" -> [an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking](docs/knowledge/an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking.md) · 2026-08-12
- "is a long hand-maintained list more dangerous than a short one" -> [defect-class-audit-rules](docs/knowledge/defect-class-audit-rules.md) · 2026-07-30
- "is a low residue percentage safe to delete on" -> [an-exact-token-residue-cannot-see-its-own-prefix](docs/knowledge/an-exact-token-residue-cannot-see-its-own-prefix.md) · 2026-08-11
- "is a negative control valid on a file the check already fails" -> [saturated-instrument-cannot-discriminate](docs/knowledge/saturated-instrument-cannot-discriminate.md) · 2026-08-07
- "is a not-yet-exposed-via-CLI list a shadow enumeration" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "is a per-part rollover trigger the same thing as a milestone" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "is a residue word that survives the widest corpus really unrecoverable" -> [a-one-value-field-is-not-a-completion-journal](docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md) · 2026-08-13
- "is a self-ticked checklist box observed" -> [practice-survives-as-a-by-product-not-by-a-gate](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md) · 2026-08-02
- "is a smaller worst-block number always an improvement" -> [paragraph-split-can-cut-a-sentence-in-half](docs/knowledge/paragraph-split-can-cut-a-sentence-in-half.md) · 2026-08-02
- "is a substitution count of 1 enough to trust a control" -> [matched-mutation-is-not-the-intended-mutation](docs/knowledge/matched-mutation-is-not-the-intended-mutation.md) · 2026-08-02
- "is a task tree's Last updated field's growth gated, or still only prose" -> [a-change-scoped-gate-must-name-its-comparison-basis](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md) · 2026-08-14
- "is a unique case qualifier valid by construction in ANVIL" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "is acceptance divergence a hunt detection axis" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "is an archive transition safe for docs/decisions or docs/knowledge" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "is anvil's test suite dominated by one test or uniformly slow" -> [a-test-name-can-encode-the-wrong-variable](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md) · 2026-08-12
- "is asserting the length of a hash a real assertion" -> [negative-control-must-be-able-to-fail](docs/knowledge/negative-control-must-be-able-to-fail.md) · 2026-07-31
- "is coverage steering rules-first or post-hoc filtering" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "is cross-volume access ever allowed" -> [ssd-volume-exclusivity](docs/decisions/0031-ssd-volume-exclusivity.md) · 2026-07-29
- "is decision 0046 still in force" -> [book-links-to-the-file-it-stopped-duplicating](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md) · 2026-08-02
- "is deep semantic introspection first-class in ANVIL" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "is docs/TASK_TREE.md a bounded surface or an append-only record" -> [task-tree-index-is-a-mixed-surface](docs/decisions/0042-task-tree-index-is-a-mixed-surface.md) · 2026-07-31
- "is docs/TASK_TREE.md still a mixed surface after 0042 was executed" -> [a-standard-and-a-view-under-one-cap](docs/decisions/0069-a-standard-and-a-view-under-one-cap.md) · 2026-08-14
- "is editing front matter the same as rewriting history" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "is every KnobId roll steered by SteeringConfig" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "is git commit -F brief && truncate safe" -> [gated-workflow-shell-gotchas](docs/knowledge/gated-workflow-shell-gotchas.md) · 2026-07-30
- "is glob *.md a safe universe for live documents" -> [a-clean-residual-only-covers-its-own-universe](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md) · 2026-08-08
- "is hierarchy_parent_flop_prob steerable" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "is hierarchy_sequential_module_dedup default-off" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "is high gate-firing frequency a defect" -> [gate-frequency-is-not-evidence](docs/knowledge/gate-frequency-is-not-evidence.md) · 2026-08-01
- "is it enough to cap README.md and MEMORY.md" -> [live-document-size-containment-adoption](docs/decisions/0052-live-document-size-containment-adoption.md) · 2026-08-08
- "is it enough to record a finding in MEMORY.md" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "is it safe for ANVIL to emit a unique case" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "is it safe to clear the anvil sandbox during a test run" -> [sandbox-clear-during-test-run](docs/knowledge/sandbox-clear-during-test-run.md) · 2026-07-30
- "is it safe to git checkout a file during a negative-control sweep" -> [baseline-from-git-show-not-the-worktree](docs/knowledge/baseline-from-git-show-not-the-worktree.md) · 2026-07-30
- "is it safe to grep rustfmt output for a match arm" -> [never-parse-a-formatter-for-a-semantic-set](docs/knowledge/never-parse-a-formatter-for-a-semantic-set.md) · 2026-07-31
- "is it safe to mass-rewrite /tmp references" -> [sweep-must-not-rewrite-its-own-subject](docs/knowledge/sweep-must-not-rewrite-its-own-subject.md) · 2026-07-30
- "is longest_path a timing critical path" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "is node_reach consistent with input_reach" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "is node_readers the transpose of node_drivers" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "is reach_path a timing critical path" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "is reach_path consistent with node_reach" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "is renaming my id to fit the regex a valid fix" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "is slang a downstream tool in ANVIL" -> [slang-adapter](docs/knowledge/slang-adapter.md) · 2026-06-21
- "is sv2v a downstream tool in ANVIL" -> [sv2v-adapter](docs/knowledge/sv2v-adapter.md) · 2026-06-18
- "is task-tree ownership of code changes mechanically enforced" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "is task-tree ownership of code mechanically gated" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "is the 1,735 B of the first rollover a structural minimum" -> [a-rollover-adopts-the-open-work-it-cannot-rewrite](docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) · 2026-08-13
- "is the ANVIL FSM output Moore or Mealy by default" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "is the ANVIL FSM output Moore or Mealy" -> [mealy-fsm-outputs](docs/decisions/0024-mealy-fsm-outputs.md) · 2026-06-22
- "is the ANVIL MCP server inside the generator core" -> [agent-introspection-mcp-lane](docs/decisions/0004-agent-introspection-mcp-lane.md) · 2026-06-14
- "is the ANVIL introspection schema versioned" -> [agent-introspection-schema](docs/knowledge/agent-introspection-schema.md) · 2026-06-14
- "is the ANVIL knob catalog API-queryable" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "is the Mealy FSM extension default-off and byte-identical" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "is the active_work_unit field a shadow enumeration" -> [resume-pointer-holds-one-work-unit-not-a-roster](docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md) · 2026-08-07
- "is the analyze MCP tool default-off and DUT byte-identical" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "is the anvil hunt CLI a shim over the MCP hunt tool" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "is the anvil repository public or private" -> [reference-cache-stays-untracked-public-repo](docs/decisions/0043-reference-cache-stays-untracked-public-repo.md) · 2026-08-01
- "is the anvil-mcp HTTP transport on by default" -> [agent-mcp-expansion-surface](docs/decisions/0005-agent-mcp-expansion-surface.md) · 2026-06-15
- "is the bisimulation flop merge default-off" -> [identity-deepening-first-extension](docs/decisions/0007-identity-deepening-first-extension.md) · 2026-06-15
- "is the bisimulation flop merge on by default" -> [bisimulation-flop-merge](docs/knowledge/bisimulation-flop-merge.md) · 2026-06-15
- "is the boot volume allowed" -> [ssd-volume-exclusivity](docs/decisions/0031-ssd-volume-exclusivity.md) · 2026-07-29
- "is the case qualifier one of the structured emission surfaces" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "is the casez ==? wildcard-equality operator accepted by yosys" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "is the claim-verification standard itself in this repository" -> [a-provenance-tag-is-a-self-tick](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) · 2026-08-15
- "is the cone function default-off and byte-identical" -> [structured-emission-fifth-surface-cone-function](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md) · 2026-06-17
- "is the divergence version axis exposed over MCP or the CLI" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "is the emit-projection mutual-exclusion invariant tested end to end" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "is the function emit surface rules-first or generate-then-filter" -> [structured-emission-first-surface-combinational-function](docs/decisions/0012-structured-emission-first-surface-combinational-function.md) · 2026-06-16
- "is the human CLI a shim over the same API" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "is the knowledge map root view O(1) in the fact count" -> [a-bounded-shard-set-must-be-allowed-to-grow](docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md) · 2026-08-16
- "is the push cadence mechanically enforced" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "is the sequential module dedup default-off" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "is the shadow-enumeration defect class mechanizable as a registered doctrine" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "is the union soft overlay byte-identical by default" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "is the union soft up-opt enforced by a repo-owned matrix gate" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "is the version-distinctive up-opt seam exhausted" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "is the wider-lane generate loop default-off and byte-identical" -> [structured-emission-fourth-surface-wide-lane-generate-loop](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md) · 2026-06-17
- "is there a deep semantic introspection query API" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "is there a gate on claims published in decision-record prose" -> [a-proximity-predicate-is-not-an-endpoint-binding](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) · 2026-08-16
- "is there a tool_matrix divergence column" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "is there an ANVIL GitHub Action" -> [ci-packaging-prebuilt-binaries-and-github-action](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md) · 2026-06-18
- "is there an API reference for anvil" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "is there an MCP hunt tool" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "is there an adapter trait or registry for downstream tools" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "is there evidence ANVIL exposes real tool gaps" -> [pgen-first-contact-parser-gap](docs/knowledge/pgen-first-contact-parser-gap.md) · 2026-07-29
- "is widening a regex enough to fix a vacuous check" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "is your call a valid callout label" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "knob_catalog_classifies_every_field is failing" -> [knob-name-suffix-enrolls-a-preset](docs/knowledge/knob-name-suffix-enrolls-a-preset.md) · 2026-08-01
- "live-doc-authority: FAIL: declares governed_commits N, git measures N+1" -> [a-fixpoint-converges-for-content-not-for-history](docs/knowledge/a-fixpoint-converges-for-content-not-for-history.md) · 2026-08-12
- "may I append a Previously entry to a task tree's Last updated field" -> [a-one-value-field-is-not-a-completion-journal](docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md) · 2026-08-13
- "may I append a Previously link to a task tree's Last updated field" -> [a-change-scoped-gate-must-name-its-comparison-basis](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md) · 2026-08-14
- "may I commit the SystemVerilog LRM into the repo" -> [reference-cache-stays-untracked-public-repo](docs/decisions/0043-reference-cache-stays-untracked-public-repo.md) · 2026-08-01
- "may I edit a landed decision record's evidence field" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "may I re-publish a CHANGES.md entry at the top instead of moving it" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "may a book chapter link to a repo file with an absolute GitHub URL" -> [book-links-to-the-file-it-stopped-duplicating](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md) · 2026-08-02
- "may a task tree be sealed while it still has open nodes" -> [a-rollover-adopts-the-open-work-it-cannot-rewrite](docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) · 2026-08-13
- "may an agent delete or migrate ~/Documents/github" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "may durable history grow without bound" -> [live-document-size-containment-adoption](docs/decisions/0052-live-document-size-containment-adoption.md) · 2026-08-08
- "mdbook build exits 0 on a paragraph break inside a sentence" -> [paragraph-split-can-cut-a-sentence-in-half](docs/knowledge/paragraph-split-can-cut-a-sentence-in-half.md) · 2026-08-02
- "must I update MEMORY.md before every commit" -> [the-resume-pointer-is-updated-when-resumable-state-changes](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) · 2026-08-08
- "must every ANVIL feature be exposed over MCP" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "must every defect be owned by a task tree" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "my atomic content reduction raised the line count" -> [an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking](docs/knowledge/an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking.md) · 2026-08-12
- "my clause-multiset proof reports clauses removed on an edit I know is correct" -> [clause-boundary-is-destroyed-by-the-list-conversion](docs/knowledge/clause-boundary-is-destroyed-by-the-list-conversion.md) · 2026-08-02
- "my control passed but I changed the wrong whitespace" -> [matched-mutation-is-not-the-intended-mutation](docs/knowledge/matched-mutation-is-not-the-intended-mutation.md) · 2026-08-02
- "my control passed on the first try is that suspicious" -> [negative-control-must-be-able-to-fail](docs/knowledge/negative-control-must-be-able-to-fail.md) · 2026-07-31
- "my control passes but proves nothing" -> [test-seam-bypassing-the-extraction-under-test](docs/knowledge/test-seam-bypassing-the-extraction-under-test.md) · 2026-08-01
- "my count disagrees with the number recorded in the task tree" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "my denominator was measured over the wrong set" -> [a-clean-residual-only-covers-its-own-universe](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md) · 2026-08-08
- "my extractor treats a whole markdown section as one table" -> [an-anti-vacuity-floor-must-be-scoped-to-its-construct](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md) · 2026-08-12
- "my file is under 256KB but I still could not read it in one call" -> [a-capacity-ceiling-is-rarely-one-number](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md) · 2026-08-08
- "my inventory says residual 0, is it complete" -> [a-clean-residual-only-covers-its-own-universe](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md) · 2026-08-08
- "my negative control applied but the check stayed silent — is the check blind" -> [matched-mutation-is-not-the-intended-mutation](docs/knowledge/matched-mutation-is-not-the-intended-mutation.md) · 2026-08-02
- "my negative control passed but I am not sure it proved anything" -> [saturated-instrument-cannot-discriminate](docs/knowledge/saturated-instrument-cannot-discriminate.md) · 2026-08-07
- "my new steering category passed every doc parity check and it should not have" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "my probe suddenly exits 1 on correct input" -> [an-anti-vacuity-floor-must-be-scoped-to-its-construct](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md) · 2026-08-12
- "my proof fires no matter what I do to the file" -> [saturated-instrument-cannot-discriminate](docs/knowledge/saturated-instrument-cannot-discriminate.md) · 2026-08-07
- "my rendered paragraph starts mid-sentence" -> [paragraph-split-can-cut-a-sentence-in-half](docs/knowledge/paragraph-split-can-cut-a-sentence-in-half.md) · 2026-08-02
- "my residue probe says this identifier exists nowhere else, is that true" -> [an-exact-token-residue-cannot-see-its-own-prefix](docs/knowledge/an-exact-token-residue-cannot-see-its-own-prefix.md) · 2026-08-11
- "my scripted edit asserted the string was present and still edited nothing" -> [matched-mutation-is-not-the-intended-mutation](docs/knowledge/matched-mutation-is-not-the-intended-mutation.md) · 2026-08-02
- "my sed or perl mutation may not have matched, how do I know" -> [negative-control-carrier-is-the-mutation](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) · 2026-08-01
- "negative_control.sh said applied and the proof did not fire" -> [matched-mutation-is-not-the-intended-mutation](docs/knowledge/matched-mutation-is-not-the-intended-mutation.md) · 2026-08-02
- "one half of my compound assertion is real, does that make the row real" -> [negative-control-must-be-able-to-fail](docs/knowledge/negative-control-must-be-able-to-fail.md) · 2026-07-31
- "python3 has no pyyaml, what do I use to parse yaml here" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "repo-root-relative paths in ANVIL docs" -> [live-doc-path-portability](docs/decisions/0002-live-doc-path-portability.md) · 2026-06-04
- "should ANVIL docs use absolute paths" -> [live-doc-path-portability](docs/decisions/0002-live-doc-path-portability.md) · 2026-06-04
- "should ANVIL expose an MCP server for AI agents" -> [agent-introspection-mcp-lane](docs/decisions/0004-agent-introspection-mcp-lane.md) · 2026-06-14
- "should ANVIL generate its CLI reference" -> [readme-landing-page-restoration](docs/decisions/0036-readme-landing-page-restoration.md) · 2026-07-30
- "should CHANGES.md entry placement be gated" -> [changes-entry-placement-authoring-path-check](docs/decisions/0045-changes-entry-placement-authoring-path-check.md) · 2026-08-01
- "should CI run on a schedule" -> [the-un-bypassable-layer-is-unobserved-by-construction](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) · 2026-08-12
- "should I add a gate to stop a practice eroding" -> [practice-survives-as-a-by-product-not-by-a-gate](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md) · 2026-08-02
- "should I ask the owner or decide autonomously" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "should I edit the document to satisfy the checker" -> [an-anti-vacuity-floor-must-be-scoped-to-its-construct](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md) · 2026-08-12
- "should I generate the MEMORY.md current-state block" -> [resume-pointer-holds-one-work-unit-not-a-roster](docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md) · 2026-08-07
- "should I offer to reverse a decision I already decided" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "should I push after every commit or after a batch" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "should I raise a cap that keeps blocking commits" -> [gate-frequency-is-not-evidence](docs/knowledge/gate-frequency-is-not-evidence.md) · 2026-08-01
- "should I reflow a document to satisfy a size clause" -> [an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking](docs/knowledge/an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking.md) · 2026-08-12
- "should I run the full cargo test suite for Knowledge Map docs" -> [resource-safe-validation](docs/decisions/0003-resource-safe-validation.md) · 2026-06-04
- "should I run the full cargo test suite for memory architecture docs" -> [resource-safe-validation](docs/decisions/0003-resource-safe-validation.md) · 2026-06-04
- "should I trust a tool that only ran against a fixture" -> [run-a-new-tool-against-real-output](docs/knowledge/run-a-new-tool-against-real-output.md) · 2026-07-30
- "should I update 1.26 to 1.27 in the schema changelog" -> [introspection-schema-bump-classification](docs/knowledge/introspection-schema-bump-classification.md) · 2026-08-01
- "should I write a claim tag next to a published number" -> [a-provenance-tag-is-a-self-tick](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) · 2026-08-15
- "should I write an archive descriptor for a retired script" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "should MEMORY.md carry a queue of what to do after the next action" -> [the-resume-pointer-is-updated-when-resumable-state-changes](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) · 2026-08-08
- "should MEMORY.md have a freshness or currency check" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "should MEMORY.md list every active task tree" -> [resume-pointer-holds-one-work-unit-not-a-roster](docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md) · 2026-08-07
- "should USER_GUIDE document tool_matrix's options" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "should USER_GUIDE's knob table list --seed and --out" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "should USER_GUIDE.md be included into the book as a chapter" -> [book-never-links-outside-book-src](docs/decisions/0046-book-never-links-outside-book-src.md) · 2026-08-01
- "should a book link pin main or a commit SHA" -> [book-links-to-the-file-it-stopped-duplicating](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md) · 2026-08-02
- "should a control assert a measured value or an invariant" -> [a-constructed-fixture-protects-the-input-not-the-premise](docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md) · 2026-08-15
- "should a doctrine check use a heuristic or an explicit classification" -> [doctrine-check-must-classify-not-guess](docs/knowledge/doctrine-check-must-classify-not-guess.md) · 2026-07-30
- "should a new gate be a new doctrine or a pair in an existing one" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "should a pre-commit check read the worktree, the index, or git diff --cached" -> [a-change-scoped-gate-must-name-its-comparison-basis](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md) · 2026-08-14
- "should a staleness instrument be shared between an inline dated claim and a file freshness field" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "should check_no_boot_volume_refs.sh be widened to untracked files" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "should claim_leg_census.py be widened to docs/decisions" -> [a-proximity-predicate-is-not-an-endpoint-binding](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) · 2026-08-16
- "should my check script have an env seam for its self-test" -> [test-seam-bypassing-the-extraction-under-test](docs/knowledge/test-seam-bypassing-the-extraction-under-test.md) · 2026-08-01
- "should proving the sabotage landed be a doctrine check" -> [negative-control-carrier-is-the-mutation](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) · 2026-08-01
- "should the 181 'this commit' provenance lines be backfilled" -> [changes-entry-placement-authoring-path-check](docs/decisions/0045-changes-entry-placement-authoring-path-check.md) · 2026-08-01
- "should the Last-updated growth gate and the rollover-trigger gate be built together" -> [a-shared-host-is-not-a-shared-leaf](docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md) · 2026-08-13
- "should the book link to GitHub with an absolute URL" -> [book-never-links-outside-book-src](docs/decisions/0046-book-never-links-outside-book-src.md) · 2026-08-01
- "show me the deepest gate chain a node drives" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "shrink-coupled vs growth-coupled guard" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "surface granularity hid a member-level regression" -> [a-delegated-bound-expires-when-its-owner-closes](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md) · 2026-08-12
- "the MEMORY.md byte cap keeps firing, is the doctrine broken" -> [gate-frequency-is-not-evidence](docs/knowledge/gate-frequency-is-not-evidence.md) · 2026-08-01
- "the bootstrap read is bigger than my context window, what do I do" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "the check went red in the commit that recorded it green" -> [a-fixpoint-converges-for-content-not-for-history](docs/knowledge/a-fixpoint-converges-for-content-not-for-history.md) · 2026-08-12
- "the difference between a reader of a collection and a resolver against it" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "the docs list a flag that anvil --help does not have" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "the docs say this knob has no CLI flag but it does" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "the eighth analyze derived query kind" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "the eleventh analyze derived query kind" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "the fence is there and the check is still vacuous" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "the fifth analyze derived query kind" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "the forward complement to longest_path" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "the fourteenth analyze derived query kind" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "the ninth analyze derived query kind" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "the node-addressed generalization of input_reach" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "the parent-side dual of instance_provenance" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "the path-witness for node_reach" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "the proof reports DIFF on a file I have not modified yet" -> [saturated-instrument-cannot-discriminate](docs/knowledge/saturated-instrument-cannot-discriminate.md) · 2026-08-07
- "the proof says N clauses removed and 1 added but nothing was lost" -> [clause-boundary-is-destroyed-by-the-list-conversion](docs/knowledge/clause-boundary-is-destroyed-by-the-list-conversion.md) · 2026-08-02
- "the seventh analyze derived query kind" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "the sixth analyze derived query kind" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "the tenth analyze derived query kind" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "the third opaque-leaf boundary-opener after memory_provenance and fsm_provenance" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "the thirteenth analyze derived query kind" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "the transitive complement to node_readers" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "the twelfth analyze derived query kind" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "the witness for cone_depth / the transitive complement to node_drivers" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "the word-identity proof passed but the prose is broken" -> [paragraph-split-can-cut-a-sentence-in-half](docs/knowledge/paragraph-split-can-cut-a-sentence-in-half.md) · 2026-08-02
- "token cap versus byte cap when reading files" -> [a-capacity-ceiling-is-rarely-one-number](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md) · 2026-08-08
- "two audits of the same doc section disagree on the count" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "two hashes matched but did the comparison compare anything" -> [negative-control-must-be-able-to-fail](docs/knowledge/negative-control-must-be-able-to-fail.md) · 2026-07-31
- "what ANVIL presets are there" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "what JSON-RPC error codes does anvil-mcp return" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "what MCP prompts does anvil expose" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "what RAM threshold stops a full suite" -> [resource-safe-validation](docs/decisions/0003-resource-safe-validation.md) · 2026-06-04
- "what RTL-simulator MCP advice applies to ANVIL" -> [agent-introspection-mcp-lane](docs/decisions/0004-agent-introspection-mcp-lane.md) · 2026-06-14
- "what SystemVerilog version does ANVIL emit" -> [sv-version-targeting](docs/decisions/0009-sv-version-targeting.md) · 2026-06-15
- "what acceptance columns does tool_matrix run today" -> [signoff-automation-first-increment](docs/decisions/0006-signoff-automation-first-increment.md) · 2026-06-15
- "what anvil:// resource URIs are there" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "what are ANVIL's own diagnostic tools" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "what are scripts/book_link_scan.py and book_link_source.py" -> [a-tracked-universe-derivation-is-blind-to-an-untracked-member](docs/decisions/0074-a-tracked-universe-derivation-is-blind-to-an-untracked-member.md) · 2026-08-15
- "what are the ANVIL steering categories" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "what are the README line and byte caps" -> [readme-landing-page-restoration](docs/decisions/0036-readme-landing-page-restoration.md) · 2026-07-30
- "what are the anvil-mcp JSON-RPC methods" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "what are the motifs and emission steering categories" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "what are the owner's standing directives for this project" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "what are the three proofs of collection completeness" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "what belongs in a task-tree index row and what does not" -> [task-tree-index-is-a-mixed-surface](docs/decisions/0042-task-tree-index-is-a-mixed-surface.md) · 2026-07-31
- "what belongs in the ANVIL README" -> [readme-landing-page-restoration](docs/decisions/0036-readme-landing-page-restoration.md) · 2026-07-30
- "what blocks archiving an evidence digest" -> [an-operation-that-has-never-had-a-subject-is-not-a-bound](docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) · 2026-08-14
- "what bounds a knowledge-map shard" -> [a-bounded-shard-set-must-be-allowed-to-grow](docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md) · 2026-08-16
- "what breaks if a task file leaves the repository" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "what budget bounds whole-module sequential equivalence" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "what charset should an extractor capture" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "what class does the task-tree index belong to" -> [task-tree-index-is-a-mixed-surface](docs/decisions/0042-task-tree-index-is-a-mixed-surface.md) · 2026-07-31
- "what class of CI defect is gated and what class is not" -> [the-un-bypassable-layer-is-unobserved-by-construction](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) · 2026-08-12
- "what command emits a Mealy FSM" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "what construct does sv_version >= 2023 gate" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "what count floor should an extractor have" -> [never-parse-a-formatter-for-a-semantic-set](docs/knowledge/never-parse-a-formatter-for-a-semantic-set.md) · 2026-07-31
- "what counts as a downstream-tool bug finding in ANVIL" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "what counts as an acceptance divergence finding" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "what cross-cutting acceptance criterion do the usability lanes share" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "what depends on input X in an ANVIL module" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "what did PGEN find with ANVIL" -> [pgen-first-contact-parser-gap](docs/knowledge/pgen-first-contact-parser-gap.md) · 2026-07-29
- "what did the docs/tasks per-part multiplicand re-measure change" -> [a-target-no-admissible-derivation-can-reach](docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md) · 2026-08-14
- "what did the reset-all memory probe show" -> [memory-identity-boundary](docs/knowledge/memory-identity-boundary.md) · 2026-06-05
- "what do I do when MEMORY.md exceeds its cap" -> [a-pointer-file-is-bounded-by-its-section-set](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md) · 2026-08-14
- "what do I do when a live document is out of headroom and its ceiling may not be raised" -> [a-standard-and-a-view-under-one-cap](docs/decisions/0069-a-standard-and-a-view-under-one-cap.md) · 2026-08-14
- "what do I have to do when I add a new Config knob" -> [knob-name-suffix-enrolls-a-preset](docs/knowledge/knob-name-suffix-enrolls-a-preset.md) · 2026-08-01
- "what doctrines does ANVIL mechanically check" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "what doctrines does the driver check" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "what does 'mapping values are not allowed in this context' mean" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "what does --iverilog-compile do" -> [iverilog-compile-matrix-axis](docs/knowledge/iverilog-compile-matrix-axis.md) · 2026-06-05
- "what does --profile do in ANVIL" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "what does --sv-version do" -> [sv-version-targeting](docs/decisions/0009-sv-version-targeting.md) · 2026-06-15
- "what does DECIDE DON'T ASK mean and when do I escalate anyway" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "what does a clean anvil hunt sweep look like" -> [bug-hunt-cli](docs/knowledge/bug-hunt-cli.md) · 2026-06-17
- "what does a flop Q reach in an ANVIL design" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "what does a minimal seal actually cost in the part it seals" -> [a-rollover-adopts-the-open-work-it-cannot-rewrite](docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) · 2026-08-13
- "what does a partial view mean when reading a file" -> [a-capacity-ceiling-is-rarely-one-number](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md) · 2026-08-08
- "what does a per-axis monotonicity check miss" -> [an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking](docs/knowledge/an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking.md) · 2026-08-12
- "what does a task file's Last updated field cost across the collection" -> [a-change-scoped-gate-must-name-its-comparison-basis](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md) · 2026-08-14
- "what does a zero residual actually prove" -> [a-clean-residual-only-covers-its-own-universe](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md) · 2026-08-08
- "what does an exact-token word set miss" -> [an-exact-token-residue-cannot-see-its-own-prefix](docs/knowledge/an-exact-token-residue-cannot-see-its-own-prefix.md) · 2026-08-11
- "what does an unresolvable evidence path mean in this repo" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "what does analyze flop_reset_provenance return for a flopless module" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "what does analyze input_reach return for an unknown source" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "what does analyze module_reachability return for a combinational DUT" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "what does analyze return for an unknown query or target" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "what does anvil hunt print" -> [bug-hunt-cli](docs/knowledge/bug-hunt-cli.md) · 2026-06-17
- "what does bisimulation_flop_merge do" -> [bisimulation-flop-merge](docs/knowledge/bisimulation-flop-merge.md) · 2026-06-15
- "what does case_mux_if_emit_prob do" -> [structured-emission-eighth-surface-case-mux-priority-chain](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md) · 2026-06-22
- "what does casez_mux_if_emit_prob do" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "what does cdc_synchronizer_stages do" -> [n-flop-cdc-synchronizer](docs/knowledge/n-flop-cdc-synchronizer.md) · 2026-06-05
- "what does checked mean in this repository" -> [a-provenance-tag-is-a-self-tick](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) · 2026-08-15
- "what does dedup_sequential_modules do" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "what does default_behavior zero vs hold mean for a flop" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "what does endpoint-preserving identity mean" -> [endpoint-identity-boundary](docs/knowledge/endpoint-identity-boundary.md) · 2026-06-05
- "what does fsms_merged measure" -> [fsm-identity-merge](docs/knowledge/fsm-identity-merge.md) · 2026-06-05
- "what does function_emit_prob do" -> [structured-emission-first-surface-combinational-function](docs/decisions/0012-structured-emission-first-surface-combinational-function.md) · 2026-06-16
- "what does generate_loop_emit_prob do" -> [structured-emission-second-surface-generate-loop](docs/decisions/0013-structured-emission-second-surface-generate-loop.md) · 2026-06-16
- "what does headroom measured in transactions mean" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "what does hierarchy_semantic_module_dedup do" -> [bounded-semantic-module-identity](docs/knowledge/bounded-semantic-module-identity.md) · 2026-06-05
- "what does hierarchy_sequential_module_dedup do" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "what does input X reach in an ANVIL module" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "what does knob_rolls.record mean and who may call it" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "what does modules_sequentially_equivalent do" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "what does multi_output_task_emit_prob do" -> [structured-emission-sixth-surface-multi-output-task](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md) · 2026-06-22
- "what does mux_if_emit_prob do" -> [structured-emission-seventh-surface-procedural-if-else](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md) · 2026-06-22
- "what does parity_against_real_verilator_json_frontend_ast verify" -> [verilator-json-frontend-parity](docs/knowledge/verilator-json-frontend-parity.md) · 2026-06-05
- "what does priority_case_prob do" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "what does rung R1 actually protect a control from" -> [a-constructed-fixture-protects-the-input-not-the-premise](docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md) · 2026-08-15
- "what does saw_acceptance_divergence mean" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "what does scripts/check_doctrines.sh do" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "what does soft_union_slice_prob do" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "what does task_emit_prob do" -> [structured-emission-third-surface-combinational-task](docs/decisions/0014-structured-emission-third-surface-combinational-task.md) · 2026-06-16
- "what does the --profile flag do in ANVIL" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "what does the CLI flag table in USER_GUIDE contain" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "what does the Last updated field in a task tree hold" -> [a-one-value-field-is-not-a-completion-journal](docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md) · 2026-08-13
- "what does the anvil analyze MCP tool return" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "what does the archive_terminal class require of its candidates" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "what does the case-qualifier-gate prove" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "what does the emit-surface interaction gate prove" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "what does the phase6_mealy_fsm tool_matrix scenario prove" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "what does the residue of a good deletion sweep look like" -> [deleting-a-live-doc-safely](docs/knowledge/deleting-a-live-doc-safely.md) · 2026-07-30
- "what does tool_matrix --case-mux-if-gate prove" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "what does tool_matrix --casez-mux-if-gate prove" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "what does tool_matrix --cone-function-gate prove" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "what does tool_matrix --function-emit-gate prove" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "what does tool_matrix --generate-loop-gate prove" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "what does tool_matrix --multi-output-task-gate prove" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "what does tool_matrix --mux-if-gate prove" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "what does tool_matrix --signoff-knob-sweep-gate do" -> [signoff-knob-sweep-gate](docs/knowledge/signoff-knob-sweep-gate.md) · 2026-06-15
- "what does tool_matrix --sv-version-gate do" -> [sv-version-targeted-acceptance-gate](docs/knowledge/sv-version-targeted-acceptance-gate.md) · 2026-06-16
- "what does tool_matrix --task-emit-gate prove" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "what does unique_case_prob do" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "what does vvp.tgt sorry Case unique/unique0 qualities are ignored mean" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "what does vvp.tgt sorry: Case unique/unique0 qualities are ignored mean" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "what drives a child instance's input ports from the parent" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "what drives a child instance's outputs inside the child module" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "what drives an ANVIL FSM's state transitions" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "what drives an ANVIL memory's read or write address" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "what fields does the ANVIL introspection schema expose" -> [agent-introspection-schema](docs/knowledge/agent-introspection-schema.md) · 2026-06-14
- "what flags does anvil hunt take" -> [bug-hunt-cli](docs/knowledge/bug-hunt-cli.md) · 2026-06-17
- "what fraction of the claim-verification violations does an interval gate catch" -> [a-proximity-predicate-is-not-an-endpoint-binding](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) · 2026-08-16
- "what goes in docs/evidence" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "what guards Config::apply_cli_overrides against a forgotten knob" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "what happens after module dedup rewrites instances" -> [hierarchy-dedup-prune](docs/knowledge/hierarchy-dedup-prune.md) · 2026-06-05
- "what happens if a derived site list includes CHANGES.md" -> [enumeration-parity-declared-sites-and-list-scoped-coverage](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) · 2026-07-31
- "what happens to a gate that produces false positives" -> [doctrine-check-must-classify-not-guess](docs/knowledge/doctrine-check-must-classify-not-guess.md) · 2026-07-30
- "what happens to a recorded reason that expires" -> [a-tracked-universe-derivation-is-blind-to-an-untracked-member](docs/decisions/0074-a-tracked-universe-derivation-is-blind-to-an-untracked-member.md) · 2026-08-15
- "what happens to a relative ../../X.md link in an mdBook chapter" -> [book-links-to-the-file-it-stopped-duplicating](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md) · 2026-08-02
- "what happens to flop_domains when flops are merged or compacted" -> [domain-aware-flop-identity](docs/knowledge/domain-aware-flop-identity.md) · 2026-06-05
- "what happens to helper endpoints that cancel out" -> [combinational-semantic-endpoint-fold](docs/knowledge/combinational-semantic-endpoint-fold.md) · 2026-06-05
- "what happens to open leaves when the tree that owns them is rolled over" -> [a-rollover-adopts-the-open-work-it-cannot-rewrite](docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) · 2026-08-13
- "what happens to per-part limits when a surface changes lifecycle class" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "what happens when a table row has more cells than the header" -> [gfm-table-unescaped-pipe-drops-content](docs/knowledge/gfm-table-unescaped-pipe-drops-content.md) · 2026-07-31
- "what happens when re-running a published claim disagrees with it" -> [a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve](docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md) · 2026-08-15
- "what happens when slang is not installed" -> [slang-adapter](docs/knowledge/slang-adapter.md) · 2026-06-21
- "what happens when sv2v is not installed" -> [sv2v-adapter](docs/knowledge/sv2v-adapter.md) · 2026-06-18
- "what immediately drives an ANVIL IR node" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "what immediately reads an ANVIL IR node" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "what inputs does the ANVIL GitHub Action take" -> [ci-github-action](docs/knowledge/ci-github-action.md) · 2026-06-21
- "what introspection schema version adds the sequential module proof metric" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "what invariants constrain the AGENT-MCP-EXPANSION lane" -> [agent-mcp-expansion-surface](docs/decisions/0005-agent-mcp-expansion-surface.md) · 2026-06-15
- "what is ANVIL's agent / MCP interface architecture" -> [agent-introspection-mcp-lane](docs/decisions/0004-agent-introspection-mcp-lane.md) · 2026-06-14
- "what is ANVIL's first up-opted SystemVerilog construct" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "what is ANVIL's task-tree doctrine" -> [task-tree-and-commit-doctrine](docs/decisions/0001-task-tree-and-commit-doctrine.md) · 2026-06-04
- "what is CODE-CHANGE-EVIDENCE / TASK-TREE-OWNERSHIP" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "what is GFM lazy continuation and how does it eat a table row" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "what is ROADMAP steering gap 3 about adversarial axis coverage" -> [signoff-automation-first-increment](docs/decisions/0006-signoff-automation-first-increment.md) · 2026-06-15
- "what is TOOLBOX.md for" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "what is TOOLBOX.md" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "what is WORKFLOW-PARSE" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "what is a DerivedAnalysisDocument" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "what is a DivergenceReport and what fields does it have" -> [acceptance-divergence](docs/knowledge/acceptance-divergence.md) · 2026-06-17
- "what is a DivergenceReport" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "what is a FlopDependencies" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "what is a FlopProvenance" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "what is a LongestPath / PathStep" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "what is a MINOR vs MAJOR introspection schema bump" -> [introspection-schema-bump-classification](docs/knowledge/introspection-schema-bump-classification.md) · 2026-08-01
- "what is a MemoryProvenance" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "what is a ModuleReachability" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "what is a NodeDrivers / NodeRef" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "what is a NodeReach" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "what is a NodeReaders" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "what is a ReachPath" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "what is a ReachResult" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "what is a SupportCone" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "what is a bounded-in-kind surface" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "what is a historical evidence breadcrumb" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "what is a lazy continuation in mdbook" -> [matched-mutation-is-not-the-intended-mutation](docs/knowledge/matched-mutation-is-not-the-intended-mutation.md) · 2026-08-02
- "what is a mixed surface and how is it repaired" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "what is a number taken from a different surface than the one being reported" -> [a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve](docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md) · 2026-08-15
- "what is a pointer stub in CHANGES.md and where does it go" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "what is a resolution domain and where should it live" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "what is a saturated instrument" -> [saturated-instrument-cannot-discriminate](docs/knowledge/saturated-instrument-cannot-discriminate.md) · 2026-08-07
- "what is acceptance divergence hunting" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "what is an FsmProvenance" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "what is an InstanceInputBindings" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "what is an InstanceProvenance" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "what is anvil schema_version" -> [agent-introspection-schema](docs/knowledge/agent-introspection-schema.md) · 2026-06-14
- "what is anvil://catalog/knob-schema" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "what is anvil://catalog/presets" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "what is connected co-support" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "what is depends_on_flops / driven_flops / self_dependent" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "what is e3b0c44298fc" -> [negative-control-must-be-able-to-fail](docs/knowledge/negative-control-must-be-able-to-fail.md) · 2026-07-31
- "what is exact per-change authority and what makes it real" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "what is exempt from a shadow-enumeration sweep" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "what is invariant SCHEMA-DERIVED" -> [agent-introspection-schema](docs/knowledge/agent-introspection-schema.md) · 2026-06-14
- "what is knob_group and where does a knob's group come from" -> [knob-name-suffix-enrolls-a-preset](docs/knowledge/knob-name-suffix-enrolls-a-preset.md) · 2026-08-01
- "what is library_prob" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "what is merge_bisimilar_flops" -> [bisimulation-flop-merge](docs/knowledge/bisimulation-flop-merge.md) · 2026-06-15
- "what is num_emitted_case_mux_if_chains" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "what is num_emitted_casez_mux_if_chains" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "what is num_emitted_combinational_functions" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "what is num_emitted_combinational_tasks" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "what is num_emitted_cone_functions" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "what is num_emitted_generate_loops" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "what is num_emitted_multi_output_tasks" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "what is num_emitted_mux_if_blocks" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "what is num_emitted_priority_cases" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "what is num_emitted_unique_cases" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "what is num_fsms" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "what is num_mealy_fsm_modules" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "what is num_memories" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "what is num_operator_gates_with_duplicate_operands" -> [signoff-knob-sweep-gate](docs/knowledge/signoff-knob-sweep-gate.md) · 2026-06-15
- "what is num_packed_aggregate_groups" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "what is num_sequentially_duplicate_module_pairs" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "what is read_addr_support / write_addr_support / write_data_support / write_enable_support" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "what is saw_mealy_fsm_design" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "what is saw_sv_version_2023_soft_union_upopt" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "what is saw_sv_version_targeted_acceptance" -> [sv-version-targeted-acceptance-gate](docs/knowledge/sv-version-targeted-acceptance-gate.md) · 2026-06-16
- "what is scripts/check_doctrines.sh" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "what is scripts/claim_leg_census.py" -> [a-provenance-tag-is-a-self-tick](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) · 2026-08-15
- "what is scripts/control_book_link_targets.sh" -> [a-tracked-universe-derivation-is-blind-to-an-untracked-member](docs/decisions/0074-a-tracked-universe-derivation-is-blind-to-an-untracked-member.md) · 2026-08-15
- "what is scripts/km_shard_boundary_probe.py" -> [a-bounded-shard-set-must-be-allowed-to-grow](docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md) · 2026-08-16
- "what is scripts/offvolume_scratch_census.py" -> [a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve](docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md) · 2026-08-15
- "what is scripts/prose_interval_census.py" -> [a-proximity-predicate-is-not-an-endpoint-binding](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) · 2026-08-16
- "what is scripts/sweep_controls.py" -> [a-constructed-fixture-protects-the-input-not-the-premise](docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md) · 2026-08-15
- "what is sel_support" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "what is sequential_module_proof_signatures" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "what is soft_union_slice_prob" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "what is the ANVIL CI packaging plan" -> [ci-packaging-prebuilt-binaries-and-github-action](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md) · 2026-06-18
- "what is the ANVIL introspection API" -> [agent-introspection-mcp-lane](docs/decisions/0004-agent-introspection-mcp-lane.md) · 2026-06-14
- "what is the ANVIL introspection envelope" -> [agent-introspection-schema](docs/knowledge/agent-introspection-schema.md) · 2026-06-14
- "what is the ANVIL knob resolution order" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "what is the ANVIL steering-config" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "what is the API-completeness gate for a new lane" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "what is the API-first mandate" -> [api-first-everything-mcp-accessible](docs/decisions/0017-api-first-everything-mcp-accessible.md) · 2026-06-17
- "what is the CLI vs config-file vs profile vs default resolution order" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "what is the E4 honest limit in practice" -> [the-un-bypassable-layer-is-unobserved-by-construction](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) · 2026-08-12
- "what is the EVIDENCE-CITATIONS doctrine" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "what is the RETIRED class in measure_km_evidence.py" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "what is the SEMANTIC-INTROSPECTION-EXPANSION first query" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "what is the __cf detection token" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "what is the __cv detection token" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "what is the __mt detection token" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "what is the acceptance test for a new coverage-shaped check" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "what is the adapter catalog query" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "what is the anvil action.yml uses snippet" -> [ci-github-action](docs/knowledge/ci-github-action.md) · 2026-06-21
- "what is the anvil analyze MCP tool" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "what is the anvil coverage MCP tool" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "what is the anvil hunt command" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "what is the anvil introspection schema_version" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "what is the anvil-mcp protocolVersion" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "what is the atomic node-level primitive under the support cone" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "what is the authoring-path check for CHANGES.md" -> [changes-entry-placement-authoring-path-check](docs/decisions/0045-changes-entry-placement-authoring-path-check.md) · 2026-08-01
- "what is the authoritative ordering oracle for CHANGES.md" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "what is the authority for the knob set" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "what is the bisimulation flop merge bucket cap" -> [bisimulation-flop-merge](docs/knowledge/bisimulation-flop-merge.md) · 2026-06-15
- "what is the bisimulation flop merge budget" -> [identity-deepening-first-extension](docs/decisions/0007-identity-deepening-first-extension.md) · 2026-06-15
- "what is the care_mask / value_masked idiom in the casez chain" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "what is the checkable rule for book link integrity" -> [book-never-links-outside-book-src](docs/decisions/0046-book-never-links-outside-book-src.md) · 2026-08-01
- "what is the co-supported sink" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "what is the commit workflow" -> [task-tree-and-commit-doctrine](docs/decisions/0001-task-tree-and-commit-doctrine.md) · 2026-06-04
- "what is the coverage_readout in anvil --introspect" -> [coverage-steered-generation](docs/decisions/0023-coverage-steered-generation.md) · 2026-06-21
- "what is the cross-module bisimulation state correspondence" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "what is the current post-phase frontier" -> [post-phase-followup-frontier-closed](docs/knowledge/post-phase-followup-frontier-closed.md) · 2026-06-05
- "what is the derived-analysis introspection section" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "what is the difference between MEMORY_ARCHITECTURE.md and LIVE_DOCUMENT_SIZE_CONTAINMENT.md" -> [live-document-size-containment-adoption](docs/decisions/0052-live-document-size-containment-adoption.md) · 2026-08-08
- "what is the difference between a protocol error and an isError tool result" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "what is the difference between an empty retirement class and an unrepresentable one" -> [an-operation-that-has-never-had-a-subject-is-not-a-bound](docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) · 2026-08-14
- "what is the difference between an eroding practice and a stale specification" -> [practice-survives-as-a-by-product-not-by-a-gate](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md) · 2026-08-02
- "what is the difference between an unreachable limit and a transition debt" -> [a-target-no-admissible-derivation-can-reach](docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md) · 2026-08-14
- "what is the difference between num_fsms and num_fsm_modules" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "what is the doctrine-enforcement architecture" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "what is the downstream adapter interface" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "what is the dual of the output support cone" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "what is the egraph truth table budget" -> [semantic-proof-budget](docs/knowledge/semantic-proof-budget.md) · 2026-06-05
- "what is the eighth STRUCTURED-EMISSION-EXPANSION surface" -> [structured-emission-eighth-surface-case-mux-priority-chain](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md) · 2026-06-22
- "what is the eighth structured emission surface" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "what is the exact-token bias in a recoverability residue figure" -> [a-one-value-field-is-not-a-completion-journal](docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md) · 2026-08-13
- "what is the fifth STRUCTURED-EMISSION-EXPANSION surface" -> [structured-emission-fifth-surface-cone-function](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md) · 2026-06-17
- "what is the file size limit for reading a document" -> [a-capacity-ceiling-is-rarely-one-number](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md) · 2026-08-08
- "what is the first ANVIL up-opted construct that ships" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "what is the first IDENTITY-DEEPENING extension" -> [identity-deepening-first-extension](docs/decisions/0007-identity-deepening-first-extension.md) · 2026-06-15
- "what is the first SIGNOFF-AUTOMATION-EXPANSION increment" -> [signoff-automation-first-increment](docs/decisions/0006-signoff-automation-first-increment.md) · 2026-06-15
- "what is the first STRUCTURED-EMISSION-EXPANSION surface" -> [structured-emission-first-surface-combinational-function](docs/decisions/0012-structured-emission-first-surface-combinational-function.md) · 2026-06-16
- "what is the first SV-VERSION-TARGETING up-opt" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "what is the first fact-bearing downstream adapter in ANVIL" -> [slang-adapter](docs/knowledge/slang-adapter.md) · 2026-06-21
- "what is the first new downstream adapter in ANVIL" -> [sv2v-adapter](docs/knowledge/sv2v-adapter.md) · 2026-06-18
- "what is the floor under a per-part size target" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "what is the flop_dependencies query" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "what is the flop_reset_provenance query" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "what is the fourth STRUCTURED-EMISSION-EXPANSION surface" -> [structured-emission-fourth-surface-wide-lane-generate-loop](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md) · 2026-06-17
- "what is the fourth portable architecture" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "what is the fourth portable architecture" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "what is the fsm_provenance query" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "what is the genvar increment form in an emitted generate loop" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "what is the input_reach query" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "what is the instance_input_bindings query" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "what is the instance_provenance query" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "what is the longest combinational fan-in path of a target in ANVIL" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "what is the longest combinational fan-out path of an IR node in ANVIL" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "what is the longest_path query" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "what is the memory_provenance query" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "what is the model derived-expectation test in anvil" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "what is the module dedup proof boundary" -> [hierarchy-identity-boundary](docs/knowledge/hierarchy-identity-boundary.md) · 2026-06-05
- "what is the module_reachability query" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "what is the multi-output task group size cap" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "what is the ninth STRUCTURED-EMISSION-EXPANSION surface" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "what is the ninth structured emission surface" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "what is the node_drivers query" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "what is the node_reach query" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "what is the node_readers query" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "what is the offline cost of linking the book to GitHub" -> [book-links-to-the-file-it-stopped-duplicating](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md) · 2026-08-02
- "what is the output-var passthrough form in an emitted task" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "what is the output_support query" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "what is the pinned grandfathered authority residue and may I add to it" -> [a-registration-commit-cannot-name-a-resolvable-id](docs/knowledge/a-registration-commit-cannot-name-a-resolvable-id.md) · 2026-08-13
- "what is the pinned grandfathered authority residue" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "what is the push cadence for this project" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "what is the reach_path query" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "what is the register-to-register dependency graph in ANVIL" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "what is the reproducer bundle format" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "what is the right way to sabotage a file for a negative control" -> [negative-control-carrier-is-the-mutation](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) · 2026-08-01
- "what is the second IDENTITY-DEEPENING extension" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "what is the second STRUCTURED-EMISSION-EXPANSION surface" -> [structured-emission-second-surface-generate-loop](docs/decisions/0013-structured-emission-second-surface-generate-loop.md) · 2026-06-16
- "what is the seventh STRUCTURED-EMISSION-EXPANSION surface" -> [structured-emission-seventh-surface-procedural-if-else](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md) · 2026-06-22
- "what is the seventh structured emission surface" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "what is the sixth STRUCTURED-EMISSION-EXPANSION surface" -> [structured-emission-sixth-surface-multi-output-task](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md) · 2026-06-22
- "what is the split operation when a shard outgrows its bound" -> [a-bounded-shard-set-must-be-allowed-to-grow](docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md) · 2026-08-16
- "what is the standard repair for a list that mirrors a growing set" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "what is the support of output Y / what drives output Y" -> [semantic-introspection-derived-query-surface](docs/decisions/0011-semantic-introspection-derived-query-surface.md) · 2026-06-16
- "what is the third CAPABILITY-BREADTH-EXPANSION strand" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "what is the third STRUCTURED-EMISSION-EXPANSION surface" -> [structured-emission-third-surface-combinational-task](docs/decisions/0014-structured-emission-third-surface-combinational-task.md) · 2026-06-16
- "what is the transitive combinational fan-out of an IR node in ANVIL" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "what is the working read budget for a session" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "what is total_or_fail" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "what is unenforced about CLAIM_VERIFICATION.md in this repository" -> [a-proximity-predicate-is-not-an-endpoint-binding](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) · 2026-08-16
- "what is whole-module sequential equivalence in ANVIL" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "what knob controls how big a generated hierarchy design is" -> [a-test-name-can-encode-the-wrong-variable](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md) · 2026-08-12
- "what knob enables Mealy FSM outputs" -> [mealy-fsm-outputs](docs/decisions/0024-mealy-fsm-outputs.md) · 2026-06-22
- "what lifecycle class does a live document get" -> [live-document-size-containment-adoption](docs/decisions/0052-live-document-size-containment-adoption.md) · 2026-08-08
- "what may I cite from the LRM cache in a tracked file" -> [reference-cache-stays-untracked-public-repo](docs/decisions/0043-reference-cache-stays-untracked-public-repo.md) · 2026-08-01
- "what metric counts bisimulation flop merges" -> [bisimulation-flop-merge](docs/knowledge/bisimulation-flop-merge.md) · 2026-06-15
- "what metric counts sequentially-duplicate module pairs" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "what modules does a module instantiate" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "what must a fresh session read before it starts working" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "what must a verification log say about a sweep" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "what must an ANVIL closure claim cite" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "what nodes consume an ANVIL IR node" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "what predicts whether an ungated practice stays healthy" -> [practice-survives-as-a-by-product-not-by-a-gate](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md) · 2026-08-02
- "what probability should a new structured-emission surface get" -> [probability-is-priority-under-mutual-exclusion](docs/knowledge/probability-is-priority-under-mutual-exclusion.md) · 2026-07-30
- "what probability should structured-emission-max set" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "what proof is missing when I insert blank lines into markdown" -> [paragraph-split-can-cut-a-sentence-in-half](docs/knowledge/paragraph-split-can-cut-a-sentence-in-half.md) · 2026-08-02
- "what proves that a front door is complete" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "what realizes output_support's cone_depth" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "what region should a shadow-enumeration audit measure" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "what release mechanism does ANVIL use" -> [ci-packaging-prebuilt-binaries-and-github-action](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md) · 2026-06-18
- "what roadmap work remains after the five follow-up bullets" -> [post-phase-followup-frontier-closed](docs/knowledge/post-phase-followup-frontier-closed.md) · 2026-06-05
- "what runs in the pre-commit hook and CI" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "what sequential coinductive flop class does ANVIL support" -> [reset-defined-self-hold-flop-identity](docs/knowledge/reset-defined-self-hold-flop-identity.md) · 2026-06-05
- "what sequential equivalence does ANVIL prove beyond exact self-hold" -> [identity-deepening-first-extension](docs/decisions/0007-identity-deepening-first-extension.md) · 2026-06-15
- "what should I measure before proposing an archive transition" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "what should I suspect when a failure has no output" -> [sandbox-clear-during-test-run](docs/knowledge/sandbox-clear-during-test-run.md) · 2026-07-30
- "what should a layer-A size cap actually be derived from" -> [a-pointer-file-is-bounded-by-its-section-set](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md) · 2026-08-14
- "what status does a task tree take when it is closed to new writes" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "what stops a dead book link from being committed" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "what structured SV surface comes after the case-mux if/else if priority chain" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "what structured SV surface comes after the combinational function" -> [structured-emission-second-surface-generate-loop](docs/decisions/0013-structured-emission-second-surface-generate-loop.md) · 2026-06-16
- "what structured SV surface comes after the generate for loop" -> [structured-emission-third-surface-combinational-task](docs/decisions/0014-structured-emission-third-surface-combinational-task.md) · 2026-06-16
- "what structured SV surface comes after the multi-gate-cone function" -> [structured-emission-sixth-surface-multi-output-task](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md) · 2026-06-22
- "what structured SV surface comes after the multi-output task" -> [structured-emission-seventh-surface-procedural-if-else](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md) · 2026-06-22
- "what structured SV surface comes after the procedural if/else mux" -> [structured-emission-eighth-surface-case-mux-priority-chain](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md) · 2026-06-22
- "what structured SV surface comes after the task automatic" -> [structured-emission-fourth-surface-wide-lane-generate-loop](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md) · 2026-06-17
- "what structured SV surface comes after the wider-lane generate for" -> [structured-emission-fifth-surface-cone-function](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md) · 2026-06-17
- "what structured SV surfaces does ANVIL support" -> [structured-emission-first-surface-combinational-function](docs/decisions/0012-structured-emission-first-surface-combinational-function.md) · 2026-06-16
- "what tools does the anvil MCP server expose" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "what triggers a rollover on a per-part size limit" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "what unit should a move-tolerant text proof compare" -> [clause-boundary-is-destroyed-by-the-list-conversion](docs/knowledge/clause-boundary-is-destroyed-by-the-list-conversion.md) · 2026-08-02
- "what value maximises the least represented emission surface" -> [probability-is-priority-under-mutual-exclusion](docs/knowledge/probability-is-priority-under-mutual-exclusion.md) · 2026-07-30
- "what verilator flags should a fixed-filename dump use" -> [verilator-declfilename-on-fixed-filename-dumps](docs/knowledge/verilator-declfilename-on-fixed-filename-dumps.md) · 2026-07-30
- "what volume must project data live on" -> [ssd-volume-exclusivity](docs/decisions/0031-ssd-volume-exclusivity.md) · 2026-07-29
- "what watches the negative controls" -> [a-constructed-fixture-protects-the-input-not-the-premise](docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md) · 2026-08-15
- "what work-unit id do I use when registering a NEW task tree" -> [a-registration-commit-cannot-name-a-resolvable-id](docs/knowledge/a-registration-commit-cannot-name-a-resolvable-id.md) · 2026-08-13
- "when am I allowed to stop and ask the owner a question" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "when are unused module definitions pruned" -> [hierarchy-dedup-prune](docs/knowledge/hierarchy-dedup-prune.md) · 2026-06-05
- "when can an ENUMERATION-PARITY pair use exact parity" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "when do two defects of the same shape belong in one leaf" -> [a-shared-host-is-not-a-shared-leaf](docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md) · 2026-08-13
- "when does a collection belong in maintained_reference instead of partitioned_canonical" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "when is a lexical gate over a prose document the wrong mechanism" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "when is an unmet limit's named operation not worth building" -> [an-operation-that-has-never-had-a-subject-is-not-a-bound](docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) · 2026-08-14
- "when is focused workflow validation enough" -> [resource-safe-validation](docs/decisions/0003-resource-safe-validation.md) · 2026-06-04
- "when is it safe to escalate a mechanism-misfires finding" -> [gate-frequency-is-not-evidence](docs/knowledge/gate-frequency-is-not-evidence.md) · 2026-08-01
- "when is refreshing a duplicated list the wrong repair" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "when may I keep a list that duplicates an authoritative set" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "when may an accepted decision record be superseded" -> [book-links-to-the-file-it-stopped-duplicating](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md) · 2026-08-02
- "when must a hand-maintained list in anvil be derived or guarded" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "when should I run check_doctrines.sh relative to git add" -> [gated-workflow-shell-gotchas](docs/knowledge/gated-workflow-shell-gotchas.md) · 2026-07-30
- "when should a collection be maintained_reference instead of partitioned_canonical" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "when should a doctrine check assert that a file was co-staged" -> [the-resume-pointer-is-updated-when-resumable-state-changes](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) · 2026-08-08
- "when should a guard be removed instead of reinforced" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "when should a task tree be split into two trees" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "when should git_message_brief.txt be cleared" -> [task-tree-and-commit-doctrine](docs/decisions/0001-task-tree-and-commit-doctrine.md) · 2026-06-04
- "where are ANVIL's own diagnostic tools listed" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "where did Current CLI truth go" -> [readme-landing-page-restoration](docs/decisions/0036-readme-landing-page-restoration.md) · 2026-07-30
- "where did the growth go after README.md was capped" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "where do ANVIL evidence digests live" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "where do I find the current commit if MEMORY.md does not say" -> [the-resume-pointer-is-updated-when-resumable-state-changes](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) · 2026-08-08
- "where do I put a scratch git repo for a shell control" -> [test-seam-bypassing-the-extraction-under-test](docs/knowledge/test-seam-bypassing-the-extraction-under-test.md) · 2026-08-01
- "where do What Why Validation Impact live now that CHANGES.md is gone" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "where do hunt reproducer bundles get written" -> [bug-hunt-orchestration-loop](docs/decisions/0018-bug-hunt-orchestration-loop.md) · 2026-06-17
- "where do standing directives, gotchas and lane invariants belong" -> [a-pointer-file-is-bounded-by-its-section-set](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md) · 2026-08-14
- "where do the standing directives live now that MEMORY.md points at them" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "where does ANVIL retain a divergent artifact reproducer" -> [acceptance-divergence-hunting](docs/decisions/0019-acceptance-divergence-hunting.md) · 2026-06-17
- "where does ANVIL scratch actually live" -> [sandbox-clear-during-test-run](docs/knowledge/sandbox-clear-during-test-run.md) · 2026-07-30
- "where does ANVIL store its working data" -> [ssd-volume-exclusivity](docs/decisions/0031-ssd-volume-exclusivity.md) · 2026-07-29
- "where does a markdown table actually end for an extractor" -> [an-anti-vacuity-floor-must-be-scoped-to-its-construct](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md) · 2026-08-12
- "where does a task-collection change predicate belong" -> [a-shared-host-is-not-a-shared-leaf](docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md) · 2026-08-13
- "where does anvil apply the coverage steering multiplier" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "where does cross-tree status go when README overflows" -> [task-tree-index-is-a-mixed-surface](docs/decisions/0042-task-tree-index-is-a-mixed-surface.md) · 2026-07-31
- "where does the ANVIL Action upload reproducer bundles" -> [ci-github-action](docs/knowledge/ci-github-action.md) · 2026-06-21
- "where does the coverage_gaps MCP tool get its data" -> [agent-mcp-expansion-surface](docs/decisions/0005-agent-mcp-expansion-surface.md) · 2026-06-15
- "where does the predecessor/successor link between two task trees live" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "where does the record of re-homed work live, the sealed file or the successor" -> [a-rollover-adopts-the-open-work-it-cannot-rewrite](docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) · 2026-08-13
- "where is ANVIL's API documented" -> [api-reference](docs/knowledge/api-reference.md) · 2026-06-17
- "where is ANVIL's knob-roll primitive" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "where is Mealy FSM output emission implemented" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "where is combinational function emission implemented" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "where is cone function emission implemented" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "where is generate-loop emission implemented" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "where is if/else if priority-chain emission implemented" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "where is masked if/else if priority-chain emission implemented" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "where is multi-output task emission implemented" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "where is procedural if/else emission implemented" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "where is task emission implemented" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "where is the ANVIL introspection schema spec" -> [agent-introspection-schema](docs/knowledge/agent-introspection-schema.md) · 2026-06-14
- "where is the ANVIL support-cone analysis implemented" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "where is the authoritative list of ANVIL steerable knobs" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "where is the banked signoff knob-sweep report" -> [signoff-knob-sweep-gate](docs/knowledge/signoff-knob-sweep-gate.md) · 2026-06-15
- "where is the banked sv-version gate report" -> [sv-version-targeted-acceptance-gate](docs/knowledge/sv-version-targeted-acceptance-gate.md) · 2026-06-16
- "where is the doctrine registry and driver" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "where is the doctrine registry and driver" -> [doctrine-enforcement](docs/knowledge/doctrine-enforcement.md) · 2026-06-22
- "where is the list of all active task trees" -> [resume-pointer-holds-one-work-unit-not-a-roster](docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md) · 2026-08-07
- "where is the owner directive that a defect is only handled if a task-tree owns it" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "where is the union soft up-opt implemented" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "where may an over-cap file route its overflow" -> [live-document-size-containment-adoption](docs/decisions/0052-live-document-size-containment-adoption.md) · 2026-08-08
- "where should a negative-control mutation helper live" -> [negative-control-carrier-is-the-mutation](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) · 2026-08-01
- "where should a tool_matrix bank be written" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "where should an agent write scratch files in this repo" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "where should new CLI documentation go" -> [readme-landing-page-restoration](docs/decisions/0036-readme-landing-page-restoration.md) · 2026-07-30
- "which ANVIL knobs are actually reachable by coverage steering" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "which ANVIL knobs are missing from the coverage readout" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "which ANVIL knobs have no CLI flag" -> [knob-ergonomics-presets-and-queryable-catalog](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md) · 2026-06-18
- "which ANVIL knobs still have no CLI flag" -> [knob-presets-and-cli-flags](docs/knowledge/knob-presets-and-cli-flags.md) · 2026-06-18
- "which CHANGES.md entries lack a Landed as provenance line" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "which ENUMERATION-PARITY pairs protect nothing" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "which ENUMERATION-PARITY sites pass vacuously" -> [enumeration-parity-declared-sites-and-list-scoped-coverage](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) · 2026-07-31
- "which analyze query crosses the module boundary" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "which checks run in the pre-commit hook and CI" -> [doctrine-enforcement-adoption](docs/decisions/0026-doctrine-enforcement-adoption.md) · 2026-06-22
- "which collections in this repo are resolution tables" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "which directories are excluded from every audit" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "which documents must be excluded from a mass rewrite" -> [sweep-must-not-rewrite-its-own-subject](docs/knowledge/sweep-must-not-rewrite-its-own-subject.md) · 2026-07-30
- "which files do I update for a schema_version bump" -> [introspection-schema-bump-classification](docs/knowledge/introspection-schema-bump-classification.md) · 2026-08-01
- "which flops are reset-defined vs data-driven in an ANVIL module" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "which flops does a flop depend on / drive" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "which follow-up task trees were exhausted on 2026-06-05" -> [post-phase-followup-frontier-closed](docs/knowledge/post-phase-followup-frontier-closed.md) · 2026-06-05
- "which frontend facts does the Verilator JSON gate check" -> [verilator-json-frontend-parity](docs/knowledge/verilator-json-frontend-parity.md) · 2026-06-05
- "which gates become a cone root and which interior gates get absorbed" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "which gates become a masked procedural if/else if priority chain" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "which gates become a procedural if/else if priority chain" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "which gates become a procedural if/else" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "which gates get co-emitted as one task" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "which gates qualify for function emission" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "which gates qualify for task emission" -> [combinational-task-emit](docs/knowledge/combinational-task-emit.md) · 2026-06-16
- "which generator knobs are not yet swept by tool_matrix" -> [signoff-automation-first-increment](docs/decisions/0006-signoff-automation-first-increment.md) · 2026-06-15
- "which generator knobs does the signoff knob-sweep gate cover" -> [signoff-knob-sweep-gate](docs/knowledge/signoff-knob-sweep-gate.md) · 2026-06-15
- "which half of a hand-maintained list should I audit first" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "which hand-maintained lists in anvil are silent when they fall behind" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "which introspection schema added the motif presence metrics" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "which introspection schema version adds flop_dependencies" -> [semantic-introspection-flop-dependencies](docs/knowledge/semantic-introspection-flop-dependencies.md) · 2026-06-23
- "which introspection schema version adds flop_reset_provenance" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "which introspection schema version adds fsm_provenance" -> [semantic-introspection-fsm-provenance](docs/knowledge/semantic-introspection-fsm-provenance.md) · 2026-06-23
- "which introspection schema version adds input_reach" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "which introspection schema version adds instance_input_bindings" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "which introspection schema version adds instance_provenance" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "which introspection schema version adds longest_path" -> [semantic-introspection-longest-path](docs/knowledge/semantic-introspection-longest-path.md) · 2026-06-24
- "which introspection schema version adds memory_provenance" -> [semantic-introspection-memory-provenance](docs/knowledge/semantic-introspection-memory-provenance.md) · 2026-06-23
- "which introspection schema version adds module_reachability" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "which introspection schema version adds node_drivers" -> [semantic-introspection-node-drivers](docs/knowledge/semantic-introspection-node-drivers.md) · 2026-06-23
- "which introspection schema version adds node_reach" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "which introspection schema version adds node_readers" -> [semantic-introspection-node-readers](docs/knowledge/semantic-introspection-node-readers.md) · 2026-06-24
- "which introspection schema version adds reach_path" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "which introspection schema version adds the analyze surface" -> [semantic-introspection-analyze-tool](docs/knowledge/semantic-introspection-analyze-tool.md) · 2026-06-16
- "which knob adds the unique keyword to a case statement" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "which knob makes the FSM output depend on the input" -> [fsm-mealy-outputs](docs/knowledge/fsm-mealy-outputs.md) · 2026-06-22
- "which live docs may be size-capped and which must never be" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "which metric proves mux_arm_duplication_rate fired" -> [signoff-knob-sweep-gate](docs/knowledge/signoff-knob-sweep-gate.md) · 2026-06-15
- "which modules are excluded from sequential module dedup" -> [sequential-module-dedup](docs/knowledge/sequential-module-dedup.md) · 2026-06-16
- "which modules in an ANVIL design are reachable from the top" -> [semantic-introspection-module-reachability](docs/knowledge/semantic-introspection-module-reachability.md) · 2026-06-16
- "which mutation forms do not need a landing assertion" -> [negative-control-carrier-is-the-mutation](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) · 2026-08-01
- "which new downstream tool does ANVIL integrate first" -> [downstream-adapter-interface](docs/decisions/0020-downstream-adapter-interface.md) · 2026-06-17
- "which of the three claim-verification legs does ANVIL already own" -> [a-provenance-tag-is-a-self-tick](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) · 2026-08-15
- "which outputs and flops does a node reach" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "which part of a collection will breach its ceiling first" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "which portable architecture number is claim verification in ANVIL" -> [a-provenance-tag-is-a-self-tick](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) · 2026-08-15
- "which qualifier is safe on a casez" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "which replications qualify for generate-loop emission" -> [generate-loop-emit](docs/knowledge/generate-loop-emit.md) · 2026-06-17
- "which saw_* facts does the signoff knob-sweep gate require" -> [signoff-knob-sweep-gate](docs/knowledge/signoff-knob-sweep-gate.md) · 2026-06-15
- "which saw_* facts does the sv-version gate require" -> [sv-version-targeted-acceptance-gate](docs/knowledge/sv-version-targeted-acceptance-gate.md) · 2026-06-16
- "which scenarios does the sv-version sweep run" -> [sv-version-targeted-acceptance-gate](docs/knowledge/sv-version-targeted-acceptance-gate.md) · 2026-06-16
- "which separator destroys an unlanded commit message" -> [gated-workflow-shell-gotchas](docs/knowledge/gated-workflow-shell-gotchas.md) · 2026-07-30
- "which tests make tests/pipeline.rs slow" -> [a-test-name-can-encode-the-wrong-variable](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md) · 2026-08-12
- "which tools accept the ANVIL union soft overlay" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "which tree do I pick after the current one closes" -> [the-resume-pointer-is-updated-when-resumable-state-changes](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) · 2026-08-08
- "who consumes the microdesign and frontend lanes" -> [pgen-first-contact-parser-gap](docs/knowledge/pgen-first-contact-parser-gap.md) · 2026-07-29
- "who owns docs/TASK_TREE.md's headroom debt" -> [a-standard-and-a-view-under-one-cap](docs/decisions/0069-a-standard-and-a-view-under-one-cap.md) · 2026-08-14
- "who reads CI's verdict in this project" -> [the-un-bypassable-layer-is-unobserved-by-construction](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) · 2026-08-12
- "why a SystemVerilog version capability gate" -> [sv-version-targeting](docs/decisions/0009-sv-version-targeting.md) · 2026-06-15
- "why a cone function over nested generate or a multi-output task" -> [structured-emission-fifth-surface-cone-function](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md) · 2026-06-17
- "why a masked (sel & care_mask) == value comparison instead of ==?" -> [structured-emission-ninth-surface-casez-mux-masked-priority-chain](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md) · 2026-06-23
- "why a wider-lane generate-for over nested generate or interface modport" -> [structured-emission-fourth-surface-wide-lane-generate-loop](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md) · 2026-06-17
- "why an if/else if priority chain after the 2:1 mux if/else" -> [structured-emission-eighth-surface-case-mux-priority-chain](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md) · 2026-06-22
- "why are check_no_boot_volume_refs's allow-list and the EVIDENCE-CITATIONS §1 pin not shadow enumerations" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "why are cross-domain duplicate flops kept distinct" -> [domain-aware-flop-identity](docs/knowledge/domain-aware-flop-identity.md) · 2026-06-05
- "why are resetless flops excluded from bisimulation merge" -> [bisimulation-flop-merge](docs/knowledge/bisimulation-flop-merge.md) · 2026-06-15
- "why can FSMs merge but memories stay opaque" -> [fsm-identity-merge](docs/knowledge/fsm-identity-merge.md) · 2026-06-05
- "why can FSMs merge but memories stay separate" -> [memory-identity-boundary](docs/knowledge/memory-identity-boundary.md) · 2026-06-05
- "why can I not call KnobRollCounters::record" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "why can I not steer memory_prob or function_emit_prob" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "why can USER_GUIDE.md or the book not be given a size cap" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "why can a doctrine check never require append-only history to stay current" -> [enumeration-parity-declared-sites-and-list-scoped-coverage](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) · 2026-07-31
- "why can a mistaken commit not simply be removed from this repo" -> [reference-cache-stays-untracked-public-repo](docs/decisions/0043-reference-cache-stays-untracked-public-repo.md) · 2026-08-01
- "why can a staleness check not be applied to a closed task tree" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "why can a task file over its per-part target never come back under it" -> [a-target-no-admissible-derivation-can-reach](docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md) · 2026-08-14
- "why can docs/TASK_TREE.md not be opened by an agent read tool" -> [live-document-size-containment-adoption](docs/decisions/0052-live-document-size-containment-adoption.md) · 2026-08-08
- "why can docs/decisions, docs/knowledge and docs/evidence not have a file-count limit" -> [an-operation-that-has-never-had-a-subject-is-not-a-bound](docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) · 2026-08-14
- "why can no fixed partition bound a generated index" -> [a-bounded-shard-set-must-be-allowed-to-grow](docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md) · 2026-08-16
- "why can no new task tree be registered in docs/TASK_TREE.md" -> [a-standard-and-a-view-under-one-cap](docs/decisions/0069-a-standard-and-a-view-under-one-cap.md) · 2026-08-14
- "why can omitting a gate flag from tool_matrix produce a gate that cannot fail" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "why can omitting a gate flag produce a gate that cannot fail" -> [defect-class-audit-rules](docs/knowledge/defect-class-audit-rules.md) · 2026-07-30
- "why can the Active Task Trees frontier not move into docs/TASK_TREE_INDEX.md" -> [a-standard-and-a-view-under-one-cap](docs/decisions/0069-a-standard-and-a-view-under-one-cap.md) · 2026-08-14
- "why can the newest CHANGES.md entry never carry its own hash" -> [changes-entry-placement-authoring-path-check](docs/decisions/0045-changes-entry-placement-authoring-path-check.md) · 2026-08-01
- "why can't the pre-commit driver observe a red build" -> [the-un-bypassable-layer-is-unobserved-by-construction](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) · 2026-08-12
- "why check both a line cap and a byte cap" -> [deleting-a-live-doc-safely](docs/knowledge/deleting-a-live-doc-safely.md) · 2026-07-30
- "why did --debt fail after I made the file smaller" -> [an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking](docs/knowledge/an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking.md) · 2026-08-12
- "why did --partitions start selecting maintained_reference records" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "why did 0054 say 22 of 80 fact cards" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "why did ANVIL adopt LIVE_DOCUMENT_SIZE_CONTAINMENT.md" -> [live-document-size-containment-adoption](docs/decisions/0052-live-document-size-containment-adoption.md) · 2026-08-08
- "why did CODE-CHANGE-EVIDENCE stop requiring MEMORY.md" -> [the-resume-pointer-is-updated-when-resumable-state-changes](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) · 2026-08-08
- "why did ENUMERATION-PARITY pass while a doc was missing an entry" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "why did IDENTITY-DEEPENING pick sequential over module equivalence first" -> [identity-deepening-first-extension](docs/decisions/0007-identity-deepening-first-extension.md) · 2026-06-15
- "why did Icarus warn always_comb process has no sensitivities" -> [iverilog-compile-matrix-axis](docs/knowledge/iverilog-compile-matrix-axis.md) · 2026-06-05
- "why did USER-GUIDE-CLI-TABLE-SHADOW.4 delete the book section instead of fixing it" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "why did a byte-identity check pass when the run had errored" -> [negative-control-must-be-able-to-fail](docs/knowledge/negative-control-must-be-able-to-fail.md) · 2026-07-31
- "why did a commit message claim something that was not in the diff" -> [baseline-from-git-show-not-the-worktree](docs/knowledge/baseline-from-git-show-not-the-worktree.md) · 2026-07-30
- "why did a commit subject starting with MEMORY.md pass the commit hook" -> [a-registration-commit-cannot-name-a-resolvable-id](docs/knowledge/a-registration-commit-cannot-name-a-resolvable-id.md) · 2026-08-13
- "why did a dated test count survive the sweep built to catch it" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "why did a deriver report thousands of gaps for an empty array" -> [run-a-new-tool-against-real-output](docs/knowledge/run-a-new-tool-against-real-output.md) · 2026-07-30
- "why did a docs-only deletion fail a doctrine check" -> [deleting-a-live-doc-safely](docs/knowledge/deleting-a-live-doc-safely.md) · 2026-07-30
- "why did a doctrine check pass while a category was missing" -> [never-parse-a-formatter-for-a-semantic-set](docs/knowledge/never-parse-a-formatter-for-a-semantic-set.md) · 2026-07-31
- "why did a knowledge card go stale after a schema bump" -> [introspection-schema-bump-classification](docs/knowledge/introspection-schema-bump-classification.md) · 2026-08-01
- "why did a path rewrite fire inside target/tmp" -> [sweep-must-not-rewrite-its-own-subject](docs/knowledge/sweep-must-not-rewrite-its-own-subject.md) · 2026-07-30
- "why did a registry role claim a bound that never happened" -> [a-delegated-bound-expires-when-its-owner-closes](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md) · 2026-08-12
- "why did a sweep break a decision record's reverify command" -> [sweep-must-not-rewrite-its-own-subject](docs/knowledge/sweep-must-not-rewrite-its-own-subject.md) · 2026-07-30
- "why did adding a knob category not fail the enumeration gate" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "why did adding a note under a heading break the parser" -> [an-anti-vacuity-floor-must-be-scoped-to-its-construct](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md) · 2026-08-12
- "why did book_examples fail with empty output" -> [sandbox-clear-during-test-run](docs/knowledge/sandbox-clear-during-test-run.md) · 2026-07-30
- "why did cargo test appear to pass when it failed" -> [gated-workflow-shell-gotchas](docs/knowledge/gated-workflow-shell-gotchas.md) · 2026-07-30
- "why did dedenting a markdown list continuation not break the list" -> [matched-mutation-is-not-the-intended-mutation](docs/knowledge/matched-mutation-is-not-the-intended-mutation.md) · 2026-08-02
- "why did every gate stay green while half a table was invisible" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "why did four negative controls go red at once" -> [a-constructed-fixture-protects-the-input-not-the-premise](docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md) · 2026-08-15
- "why did my control fire before I mutated anything" -> [saturated-instrument-cannot-discriminate](docs/knowledge/saturated-instrument-cannot-discriminate.md) · 2026-08-07
- "why did my extractor miss a file that obviously exists" -> [a-clean-residual-only-covers-its-own-universe](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md) · 2026-08-08
- "why did my extractor silently miss one enum variant" -> [never-parse-a-formatter-for-a-semantic-set](docs/knowledge/never-parse-a-formatter-for-a-semantic-set.md) · 2026-07-31
- "why did my flag audit say a live flag no longer exists" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "why did my negative control fire on everything" -> [clause-boundary-is-destroyed-by-the-list-conversion](docs/knowledge/clause-boundary-is-destroyed-by-the-list-conversion.md) · 2026-08-02
- "why did my new checker pass on fixtures and fail on real data" -> [run-a-new-tool-against-real-output](docs/knowledge/run-a-new-tool-against-real-output.md) · 2026-07-30
- "why did my new knob land in the other catalog group" -> [knob-name-suffix-enrolls-a-preset](docs/knowledge/knob-name-suffix-enrolls-a-preset.md) · 2026-08-01
- "why did my per-test timing script report one row" -> [a-test-name-can-encode-the-wrong-variable](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md) · 2026-08-12
- "why did my workflow never run" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "why did only some rows of my table render as a table" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "why did removing a file turn a green check red" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "why did sealing the closed trees turn --authority red" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "why did setting every emit probability to 1.0 reduce diversity" -> [probability-is-priority-under-mutual-exclusion](docs/knowledge/probability-is-priority-under-mutual-exclusion.md) · 2026-07-30
- "why did the census say the file was fine when I had to page through it" -> [a-capacity-ceiling-is-rarely-one-number](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md) · 2026-08-08
- "why did the control sweep miss a control" -> [a-tracked-universe-derivation-is-blind-to-an-untracked-member](docs/decisions/0074-a-tracked-universe-derivation-is-blind-to-an-untracked-member.md) · 2026-08-15
- "why did the coverage-steering survey miss the hierarchy rolls" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "why did the end of my table row disappear when rendered" -> [gfm-table-unescaped-pipe-drops-content](docs/knowledge/gfm-table-unescaped-pipe-drops-content.md) · 2026-07-31
- "why did the first population count of prose intervals have three defects" -> [a-proximity-predicate-is-not-an-endpoint-binding](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) · 2026-08-16
- "why did the prose census not catch a bad paragraph break" -> [paragraph-split-can-cut-a-sentence-in-half](docs/knowledge/paragraph-split-can-cut-a-sentence-in-half.md) · 2026-08-02
- "why did this checklist item decay when that one did not" -> [practice-survives-as-a-by-product-not-by-a-gate](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md) · 2026-08-02
- "why do larger semantic cones fall back to structural proof" -> [semantic-proof-budget](docs/knowledge/semantic-proof-budget.md) · 2026-06-05
- "why do semantically equal modules stay separate" -> [hierarchy-identity-boundary](docs/knowledge/hierarchy-identity-boundary.md) · 2026-06-05
- "why do some unobserved practices stay at 100 percent" -> [practice-survives-as-a-by-product-not-by-a-gate](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md) · 2026-08-02
- "why do static case muxes lower to assign" -> [iverilog-compile-matrix-axis](docs/knowledge/iverilog-compile-matrix-axis.md) · 2026-06-05
- "why do the CHANGES-ENTRY-PLACEMENT controls run in a throwaway git repo" -> [test-seam-bypassing-the-extraction-under-test](docs/knowledge/test-seam-bypassing-the-extraction-under-test.md) · 2026-08-01
- "why do the harness bootstrap pointers and SESSION_BOOTSTRAP.md name different files" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "why does --introspect report no FSM metric on a single-module run" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "why does --profile structured-emission-max emit only combinational functions" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "why does --steer hierarchy do nothing" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "why does --steer hierarchy_sibling_route_prob not change anvil output" -> [one-steering-aware-knob-roll-primitive](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md) · 2026-07-30
- "why does .githooks/commit-msg accept an id docs/TASK_TREE.md forbids" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "why does ANVIL always emit a default arm" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "why does ANVIL not add a new downstream tool column as the first signoff increment" -> [signoff-automation-first-increment](docs/decisions/0006-signoff-automation-first-increment.md) · 2026-06-15
- "why does ANVIL not emit interfaces or modports first" -> [structured-emission-first-surface-combinational-function](docs/decisions/0012-structured-emission-first-surface-combinational-function.md) · 2026-06-16
- "why does ANVIL ship the masked-AND form instead of sel ==? pattern" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "why does EVIDENCE-CITATIONS fail on an unclassified token" -> [doctrine-check-must-classify-not-guess](docs/knowledge/doctrine-check-must-classify-not-guess.md) · 2026-07-30
- "why does MEMORY.md keep running out of headroom if it is overwrite-only" -> [a-pointer-file-is-bounded-by-its-section-set](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md) · 2026-08-14
- "why does MEMORY.md name only one work unit" -> [resume-pointer-holds-one-work-unit-not-a-roster](docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md) · 2026-08-07
- "why does MEMORY.md no longer record latest_commit" -> [the-resume-pointer-is-updated-when-resumable-state-changes](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md) · 2026-08-08
- "why does a Landed as line say this commit" -> [changes-entry-placement-authoring-path-check](docs/decisions/0045-changes-entry-placement-authoring-path-check.md) · 2026-08-01
- "why does a book link work on GitHub but 404 in the rendered book" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "why does a card cite a file that does not exist" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "why does a cited /tmp/anvil path not exist" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "why does a commit subject like FOO.0 resolve against nothing" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "why does a date-keyed ordering check on CHANGES.md cry wolf" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "why does a default-off knob record zero attempts instead of zero fires" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "why does a doctrine check not see my new file" -> [gated-workflow-shell-gotchas](docs/knowledge/gated-workflow-shell-gotchas.md) · 2026-07-30
- "why does a doctrine check only read tracked files" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "why does a live knob name show up as unique content" -> [an-exact-token-residue-cannot-see-its-own-prefix](docs/knowledge/an-exact-token-residue-cannot-see-its-own-prefix.md) · 2026-08-11
- "why does a long table row render only partway" -> [gfm-table-unescaped-pipe-drops-content](docs/knowledge/gfm-table-unescaped-pipe-drops-content.md) · 2026-07-31
- "why does a one-row status edit produce a 37 KB git diff" -> [task-tree-index-is-a-mixed-surface](docs/decisions/0042-task-tree-index-is-a-mixed-surface.md) · 2026-07-31
- "why does a sealed member constrain other trees' mechanical sweeps" -> [a-shared-host-is-not-a-shared-leaf](docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md) · 2026-08-13
- "why does a sealed part report a quantum of zero" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "why does a sealed tree keep node statuses that are no longer live claims" -> [a-rollover-adopts-the-open-work-it-cannot-rewrite](docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) · 2026-08-13
- "why does aggregate_array_prob not raise the array-packed count" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "why does an additive split leave the per-part debt baseline unchanged" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "why does an audit need a total partition" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "why does an untracked CHANGES.md fail the placement check" -> [test-seam-bypassing-the-extraction-under-test](docs/knowledge/test-seam-bypassing-the-extraction-under-test.md) · 2026-08-01
- "why does anvil not add a doctrine check that finds shadow enumerations" -> [shadow-enumeration-classification](docs/decisions/0033-shadow-enumeration-classification.md) · 2026-07-30
- "why does archiving a superseded decision record not reduce anything" -> [an-operation-that-has-never-had-a-subject-is-not-a-bound](docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) · 2026-08-14
- "why does covers_set grep the whole file and why is that wrong" -> [enumeration-parity-declared-sites-and-list-scoped-coverage](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) · 2026-07-31
- "why does docs/TASK_TREE_INDEX.md exist" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "why does exact D equals own Q prove flop equality" -> [reset-defined-self-hold-flop-identity](docs/knowledge/reset-defined-self-hold-flop-identity.md) · 2026-06-05
- "why does fsm_prob=1.0 with memory_prob=1.0 build no FSM" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "why does live_doc_inventory --authority fail on a registration commit" -> [a-registration-commit-cannot-name-a-resolvable-id](docs/knowledge/a-registration-commit-cannot-name-a-resolvable-id.md) · 2026-08-13
- "why does my change-scoped check pass vacuously in CI" -> [a-change-scoped-gate-must-name-its-comparison-basis](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md) · 2026-08-14
- "why does my citation still land in UNEXPLAINED" -> [citation-pointer-repair-versus-claim-rewrite](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) · 2026-08-08
- "why does my commit subject FOO.0 resolve against no task-tree node" -> [a-registration-commit-cannot-name-a-resolvable-id](docs/knowledge/a-registration-commit-cannot-name-a-resolvable-id.md) · 2026-08-13
- "why does my github actions workflow show zero jobs" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "why does my markdown table row render with visible pipes" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "why does my table parser report prose as unparsed rows" -> [an-anti-vacuity-floor-must-be-scoped-to-its-construct](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md) · 2026-08-12
- "why does no doctrine check catch a stale role field" -> [a-delegated-bound-expires-when-its-owner-closes](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md) · 2026-08-12
- "why does no doctrine check whether CI is green" -> [the-un-bypassable-layer-is-unobserved-by-construction](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md) · 2026-08-12
- "why does node_reach stop at the register boundary" -> [semantic-introspection-node-reach](docs/knowledge/semantic-introspection-node-reach.md) · 2026-06-24
- "why does prove_clauses_unchanged.py fire when I move a paragraph" -> [clause-boundary-is-destroyed-by-the-list-conversion](docs/knowledge/clause-boundary-is-destroyed-by-the-list-conversion.md) · 2026-08-02
- "why does reach_path stop at the register boundary" -> [semantic-introspection-reach-path](docs/knowledge/semantic-introspection-reach-path.md) · 2026-06-24
- "why does sed exit 0 when the pattern did not match" -> [negative-control-carrier-is-the-mutation](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) · 2026-08-01
- "why does semantic module dedup require matching port ids" -> [bounded-semantic-module-identity](docs/knowledge/bounded-semantic-module-identity.md) · 2026-06-05
- "why does setting every emit_prob to 1.0 emit only one surface" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "why does splitting one huge line make a surface look worse" -> [an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking](docs/knowledge/an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking.md) · 2026-08-12
- "why does structured-emission-max emit only one surface" -> [probability-is-priority-under-mutual-exclusion](docs/knowledge/probability-is-priority-under-mutual-exclusion.md) · 2026-07-30
- "why does the book link check ignore anchors" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "why does the case-mux-if gate bias case_mux_prob and zero comb_mux_prob" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "why does the case-qualifier gate skip Icarus for unique" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "why does the casez-mux-if gate bias casez_mux_prob and zero both comb_mux_prob and case_mux_prob" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "why does the mux-if gate force comb_mux_encoding_prob" -> [mux-if-emit](docs/knowledge/mux-if-emit.md) · 2026-06-22
- "why does the semantic proof stop at 12 bits" -> [semantic-proof-budget](docs/knowledge/semantic-proof-budget.md) · 2026-06-05
- "why does the soft union up-opt record yosys and icarus as no-ops" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "why does the union soft matrix scenario run Verilator-only" -> [sv-version-soft-union-upopt](docs/knowledge/sv-version-soft-union-upopt.md) · 2026-06-16
- "why does the untracked-producer census still flag a promoted file" -> [a-tracked-universe-derivation-is-blind-to-an-untracked-member](docs/decisions/0074-a-tracked-universe-derivation-is-blind-to-an-untracked-member.md) · 2026-08-15
- "why does verilator -Wall report DECLFILENAME on generated RTL" -> [verilator-declfilename-on-fixed-filename-dumps](docs/knowledge/verilator-declfilename-on-fixed-filename-dumps.md) · 2026-07-30
- "why doesn't ANVIL merge duplicate memories" -> [memory-identity-boundary](docs/knowledge/memory-identity-boundary.md) · 2026-06-05
- "why doesn't ANVIL need a stateful simulator-style session API" -> [agent-introspection-mcp-lane](docs/decisions/0004-agent-introspection-mcp-lane.md) · 2026-06-14
- "why don't identical truth-table shapes always share NodeIds" -> [endpoint-identity-boundary](docs/knowledge/endpoint-identity-boundary.md) · 2026-06-05
- "why generate before task or interface" -> [structured-emission-second-surface-generate-loop](docs/decisions/0013-structured-emission-second-surface-generate-loop.md) · 2026-06-16
- "why is .cache/local-references not tracked" -> [reference-cache-stays-untracked-public-repo](docs/decisions/0043-reference-cache-stays-untracked-public-repo.md) · 2026-08-01
- "why is 0.1 % residue still an over-count" -> [an-exact-token-residue-cannot-see-its-own-prefix](docs/knowledge/an-exact-token-residue-cannot-see-its-own-prefix.md) · 2026-08-11
- "why is ANVIL's README so long" -> [readme-landing-page-restoration](docs/decisions/0036-readme-landing-page-restoration.md) · 2026-07-30
- "why is ANVIL_SANDBOX_ROOT set" -> [ssd-volume-exclusivity](docs/decisions/0031-ssd-volume-exclusivity.md) · 2026-07-29
- "why is KnobId::all generated from a macro table" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "why is Slice excluded from function emission" -> [combinational-function-emit](docs/knowledge/combinational-function-emit.md) · 2026-06-16
- "why is a check weakest in the document that documents its ids" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "why is a commit-hash-keyed ordering check on CHANGES.md vacuous" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "why is a control allowed to be red for weeks without anyone noticing" -> [a-constructed-fixture-protects-the-input-not-the-premise](docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md) · 2026-08-15
- "why is a count floor blind to a new id" -> [extractor-charset-narrower-than-source](docs/knowledge/extractor-charset-narrower-than-source.md) · 2026-08-01
- "why is a count floor not enough for a census" -> [a-clean-residual-only-covers-its-own-universe](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md) · 2026-08-08
- "why is a dangling evidence citation not gated" -> [km-evidence-citations-measured-and-the-blind-universe](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) · 2026-08-08
- "why is a date-keyed CHANGES.md ordering check a bad idea" -> [changes-entry-placement-authoring-path-check](docs/decisions/0045-changes-entry-placement-authoring-path-check.md) · 2026-08-01
- "why is a directive not recorded in the resume pointer" -> [owner-standing-directives-recorded-in-layer-c](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) · 2026-07-31
- "why is a grandfathered list pinned by count and SHA" -> [doctrine-check-must-classify-not-guess](docs/knowledge/doctrine-check-must-classify-not-guess.md) · 2026-07-30
- "why is a hash-keyed CHANGES.md ordering check vacuous" -> [changes-entry-placement-authoring-path-check](docs/decisions/0045-changes-entry-placement-authoring-path-check.md) · 2026-08-01
- "why is a headline metric improving while the thing it measures gets worse" -> [a-delegated-bound-expires-when-its-owner-closes](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md) · 2026-08-12
- "why is a line cap alone not enough" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "why is a markdown link to ../../USER_GUIDE.md forbidden in the book" -> [book-never-links-outside-book-src](docs/decisions/0046-book-never-links-outside-book-src.md) · 2026-08-01
- "why is a missing row less serious than a wrong exemption" -> [exemption-list-asserts-absence](docs/knowledge/exemption-list-asserts-absence.md) · 2026-08-01
- "why is a one-directional coverage check a silent exemption" -> [never-parse-a-formatter-for-a-semantic-set](docs/knowledge/never-parse-a-formatter-for-a-semantic-set.md) · 2026-07-31
- "why is a proximity window not enough to fix covers_set" -> [enumeration-parity-declared-sites-and-list-scoped-coverage](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) · 2026-07-31
- "why is a proximity window not enough to scope a doc check" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "why is a rollover the wrong repair for docs/TASK_TREE.md" -> [a-standard-and-a-view-under-one-cap](docs/decisions/0069-a-standard-and-a-view-under-one-cap.md) · 2026-08-14
- "why is a section whitelist better than a smaller byte cap" -> [a-pointer-file-is-bounded-by-its-section-set](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md) · 2026-08-14
- "why is an interior gate only absorbed when used once" -> [multi-gate-cone-function-emit](docs/knowledge/multi-gate-cone-function-emit.md) · 2026-06-17
- "why is an inventory of inbound links not enough before a seal" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "why is docs/TASK_TREE.md not classified by decision 0040" -> [task-tree-index-is-a-mixed-surface](docs/decisions/0042-task-tree-index-is-a-mixed-surface.md) · 2026-07-31
- "why is docs/tasks/ not bounded by a file count" -> [an-aggregate-that-is-the-work-done-cannot-be-capped](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) · 2026-08-13
- "why is docs/tasks/ not rarely-read evidence" -> [a-resolution-table-cannot-be-archived-by-removal](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md) · 2026-08-13
- "why is emission a separate steering category from motifs" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "why is fsms_merged zero when my module has an FSM" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "why is grepping the whole file for every id a weak check" -> [coverage-check-vacuity](docs/knowledge/coverage-check-vacuity.md) · 2026-07-31
- "why is half of the doctrine registry table not a table" -> [gfm-table-ends-at-the-first-non-row-line](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md) · 2026-08-12
- "why is instance_provenance design-only" -> [semantic-introspection-instance-provenance](docs/knowledge/semantic-introspection-instance-provenance.md) · 2026-06-24
- "why is my declared commit tally wrong the moment it lands" -> [a-fixpoint-converges-for-content-not-for-history](docs/knowledge/a-fixpoint-converges-for-content-not-for-history.md) · 2026-08-12
- "why is my flag count one too high" -> [cli-flag-audit-must-be-command-scoped](docs/knowledge/cli-flag-audit-must-be-command-scoped.md) · 2026-08-01
- "why is my link to ../../USER_GUIDE.md dead in the book" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "why is my workflow listed by filename instead of its name in the actions API" -> [plain-yaml-scalar-cannot-hold-colon-space](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md) · 2026-08-12
- "why is raising a live-document cap legitimate here but not at 0036" -> [a-pointer-file-is-bounded-by-its-section-set](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md) · 2026-08-14
- "why is reach_results a separate vec from results" -> [semantic-introspection-input-reach](docs/knowledge/semantic-introspection-input-reach.md) · 2026-06-16
- "why is relocating a CHANGES.md entry forbidden even though the bytes are unchanged" -> [changes-md-position-repair-by-pointer](docs/decisions/0038-changes-md-position-repair-by-pointer.md) · 2026-07-31
- "why is reporting finds without reporting candidates not enough" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "why is reset_value a string not a number" -> [semantic-introspection-flop-reset-provenance](docs/knowledge/semantic-introspection-flop-reset-provenance.md) · 2026-06-16
- "why is searching for the shape of a known bug not enough" -> [defect-class-audit-rules](docs/knowledge/defect-class-audit-rules.md) · 2026-07-30
- "why is soft_union a separate scenario in the emit-interaction gate" -> [emit-surface-interaction-gate](docs/decisions/0032-emit-surface-interaction-gate.md) · 2026-07-30
- "why is structured-emission-max derived from the knob catalog" -> [knob-name-suffix-enrolls-a-preset](docs/knowledge/knob-name-suffix-enrolls-a-preset.md) · 2026-08-01
- "why is the Changelog exempt when the Last updated field is not" -> [a-one-value-field-is-not-a-completion-journal](docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md) · 2026-08-13
- "why is the ENUMERATION-PARITY site list not itself a shadow enumeration" -> [enumeration-parity-declared-sites-and-list-scoped-coverage](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md) · 2026-07-31
- "why is the README routing hint missing CHANGES.md and DEVELOPMENT_NOTES.md" -> [overflow-destination-classification-and-the-unmeasured-axis](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) · 2026-07-31
- "why is the biggest file not the most urgent one" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "why is the book built host-agnostic and does an absolute URL contradict that" -> [book-links-to-the-file-it-stopped-duplicating](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md) · 2026-08-02
- "why is the case-mux-if gate metric-keyed instead of text-keyed" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "why is the casez-mux-if gate metric-keyed instead of text-keyed" -> [casez-mux-if-emit](docs/knowledge/casez-mux-if-emit.md) · 2026-06-23
- "why is the depth-5 hierarchy test slower than the depth-7 one" -> [a-test-name-can-encode-the-wrong-variable](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md) · 2026-08-12
- "why is the fact id part of the shard key" -> [a-bounded-shard-set-must-be-allowed-to-grow](docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md) · 2026-08-16
- "why is the first ANVIL up-opt a 2023 construct and not a 2017 construct" -> [sv-version-first-upopt-soft-packed-union](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md) · 2026-06-16
- "why is the grandfathered evidence list frozen" -> [durable-closure-evidence-citations](docs/decisions/0030-durable-closure-evidence-citations.md) · 2026-07-29
- "why is the instance_input_bindings module variant non-degenerate" -> [semantic-introspection-instance-input-bindings](docs/knowledge/semantic-introspection-instance-input-bindings.md) · 2026-06-24
- "why is the link in my table's last column missing from the book" -> [gfm-table-unescaped-pipe-drops-content](docs/knowledge/gfm-table-unescaped-pipe-drops-content.md) · 2026-07-31
- "why is the mux-arm-duplication scenario a single-module DUT not a wrapper design" -> [signoff-knob-sweep-gate](docs/knowledge/signoff-knob-sweep-gate.md) · 2026-06-15
- "why is the node id domain duplicated outside docs/tasks" -> [a-projection-that-must-outlive-its-source](docs/decisions/0059-a-projection-that-must-outlive-its-source.md) · 2026-08-13
- "why is the past-versus-present test not mechanizable as a gate" -> [sweep-exemption-past-vs-present-and-recorded-recall](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) · 2026-07-31
- "why is the rollover trigger measured in transactions rather than bytes" -> [a-part-is-rolled-over-when-it-cannot-absorb-one-more-update](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) · 2026-08-13
- "why is the seal write O(1) in the sealed part" -> [a-rollover-adopts-the-open-work-it-cannot-rewrite](docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) · 2026-08-13
- "why is the session bootstrap read tiered" -> [bootstrap-read-is-scoped-to-the-work](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md) · 2026-08-07
- "why is the widest line in docs/tasks/ not an Acceptance line" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13
- "why is there no __cv passthrough for the CaseMux priority chain" -> [case-mux-if-emit](docs/knowledge/case-mux-if-emit.md) · 2026-06-23
- "why is there no check that a negative control asserted its mutation" -> [negative-control-carrier-is-the-mutation](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) · 2026-08-01
- "why is there no design_metrics section in my introspection document" -> [flat-lane-motif-metrics](docs/knowledge/flat-lane-motif-metrics.md) · 2026-08-15
- "why is there no gate that next_action is up to date" -> [ungated-practice-treatments-and-the-prose-gate-limit](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) · 2026-08-08
- "why is there no twelfth doctrine for claim verification" -> [a-provenance-tag-is-a-self-tick](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) · 2026-08-15
- "why is there still an old schema version in the repo after a bump" -> [introspection-schema-bump-classification](docs/knowledge/introspection-schema-bump-classification.md) · 2026-08-01
- "why is there still no twelfth doctrine after the claim-verification adoption" -> [a-proximity-predicate-is-not-an-endpoint-binding](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) · 2026-08-16
- "why is unique casez safe in ANVIL" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "why is unique_case_prob not in the emission steering category" -> [case-qualifiers-unique-priority](docs/knowledge/case-qualifiers-unique-priority.md) · 2026-08-01
- "why multi-output task after the cone function" -> [structured-emission-sixth-surface-multi-output-task](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md) · 2026-06-22
- "why must the grouped gates be fan-in-independent" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "why must the grouped gates share a non-constant operand" -> [multi-output-task-emit](docs/knowledge/multi-output-task-emit.md) · 2026-06-22
- "why not add a formal or techmapping acceptance column first" -> [signoff-automation-first-increment](docs/decisions/0006-signoff-automation-first-increment.md) · 2026-06-15
- "why not reset memories to make them mergeable" -> [memory-identity-boundary](docs/knowledge/memory-identity-boundary.md) · 2026-06-05
- "why not use bounded model checking for flop equivalence" -> [identity-deepening-first-extension](docs/decisions/0007-identity-deepening-first-extension.md) · 2026-06-15
- "why not use mdbook include to pull a repo file into the book" -> [book-links-to-the-file-it-stopped-duplicating](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md) · 2026-08-02
- "why not use mdbook include to pull in a repo-root file" -> [book-never-links-outside-book-src](docs/decisions/0046-book-never-links-outside-book-src.md) · 2026-08-01
- "why not use reachable-product-state exploration for module equivalence" -> [identity-deepening-whole-module-sequential-equivalence](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md) · 2026-06-15
- "why procedural if/else after the multi-output task" -> [structured-emission-seventh-surface-procedural-if-else](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md) · 2026-06-22
- "why task after function and generate" -> [structured-emission-third-surface-combinational-task](docs/decisions/0014-structured-emission-third-surface-combinational-task.md) · 2026-06-16
- "why was CAPABILITY-BREADTH-EXPANSION.1 not reframed to synthesizable breadth" -> [capability-breadth-unique-priority-case-qualifiers](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md) · 2026-08-01
- "why was Mealy FSM picked before the next SV up-opt" -> [mealy-fsm-outputs](docs/decisions/0024-mealy-fsm-outputs.md) · 2026-06-22
- "why was a generated CLI reference rejected" -> [readme-landing-page-restoration](docs/decisions/0036-readme-landing-page-restoration.md) · 2026-07-30
- "why was my commit message file emptied after a rejected commit" -> [gated-workflow-shell-gotchas](docs/knowledge/gated-workflow-shell-gotchas.md) · 2026-07-30
- "why was my file truncated when it is under the size limit" -> [a-capacity-ceiling-is-rarely-one-number](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md) · 2026-08-08
- "why was my recorded baseline wrong by a few lines" -> [baseline-from-git-show-not-the-worktree](docs/knowledge/baseline-from-git-show-not-the-worktree.md) · 2026-07-30
- "why was the KnobId index() guard deleted" -> [steering-width-motif-and-emission-knobs](docs/decisions/0035-steering-width-motif-and-emission-knobs.md) · 2026-07-30
- "why was the corruption archaeology count wrong" -> [a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve](docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md) · 2026-08-15
- "why was the docs/tasks per-part target not re-derived from the evidence contract" -> [a-target-no-admissible-derivation-can-reach](docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md) · 2026-08-14
- "why was the mixed-surface category left with no detector" -> [task-tree-index-is-a-mixed-surface](docs/decisions/0042-task-tree-index-is-a-mixed-surface.md) · 2026-07-31
- "why would a source-level link check miss a dead book link" -> [mdbook-md-to-html-rewrite-trap](docs/knowledge/mdbook-md-to-html-rewrite-trap.md) · 2026-08-01
- "why write a containment rule against the contract instead of the offending syntax" -> [a-one-value-field-is-not-a-completion-journal](docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md) · 2026-08-13
- "will naming my knob X put it in a preset" -> [knob-name-suffix-enrolls-a-preset](docs/knowledge/knob-name-suffix-enrolls-a-preset.md) · 2026-08-01
- "will splitting a task tree in two make the file smaller" -> [an-additive-operation-cannot-repay-the-baseline-it-is-additive-to](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) · 2026-08-13

## Facts (by id)

### a-bounded-shard-set-must-be-allowed-to-grow
_A bounded shard set must be allowed to GROW — a fixed partition cannot bound a shard, a recursive one can, and the root is just its top node_

- **answers:** how should KNOWLEDGE_MAP.md be sharded | what bounds a knowledge-map shard | why can no fixed partition bound a generated index | what is the split operation when a shard outgrows its bound | how does a reader navigate a sharded knowledge map | what is scripts/km_shard_boundary_probe.py | is the knowledge map root view O(1) in the fact count | why is the fact id part of the shard key | does sharding stop a generated projection from growing
- **date:** 2026-08-16 · **status:** accepted
- **evidence:** `scripts/km_shard_boundary_probe.py (the tracked producer, 17 rung-R1 --self-test rows); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md (the owning tree, leaves -2.5b and -2.5b1); docs/live-doc-registry.json (the `knowledge-map` surface — `root_view` and `shards` both `unmet`, owner `.21`); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the `generated_projection` row: reproducible generation, freshness proof, bounded root view AND shards, no unique facts); knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md §5 and §7 (the two sentences this ruling makes false); docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md (the one-call-readability derivation this REUSES rather than mints); docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md and LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.19 (why a bound may not be minted from today's member count); docs/decisions/0036-readme-landing-page-restoration.md §(c) (a cap is not fitted to current size)`
- **reverify:** `python3 scripts/km_shard_boundary_probe.py --self-test   # expect 17/17, S0 first. The load-bearing pairs are S4/S4b (the fact id makes the discriminator TOTAL — drop it and the SAME rows are UNSPLITTABLE), F4/F4b and F5/F5b (two oracles the GENERATOR wrote — the header's key count and its source-directory list — each proved live rather than inert). Then python3 scripts/km_shard_boundary_probe.py — expect 0 nodes over the bound and 0 unsplittable. THE COUNTS DRIFT BY CONSTRUCTION: every fact card added moves the row count, the bucket bytes and the file count, so do NOT pin 1627, 281,689, 45 or 230. READ THE STABLE CLAIMS: the letter partition's worst bucket stays far above the word partition's; the discriminator is total only WITH the fact id; and `over_bound` and `unsplittable` are both 0 at every bound. Sweep to prove the design is live at more than one value: for b in 16384 32768 65536 131072; do python3 scripts/km_shard_boundary_probe.py --bound $b --json; done   # expect the file count to fall monotonically as the bound rises, and over/stuck to stay 0 at every value. This record is FALSIFIED if any bound at or above the widest single row yields a node that cannot be split.`
- **source:** [`docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md`](docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md)

### a-capacity-ceiling-is-rarely-one-number
_A capacity limit is rarely one number, and the ceiling that **announces itself** is rarely the one that **binds** — modelling only the loud one under-reported unreadable task trees by 8x_

- **answers:** what is the file size limit for reading a document | why was my file truncated when it is under the size limit | how big can a document be before a tool refuses to open it | my file is under 256KB but I still could not read it in one call | what does a partial view mean when reading a file | how do I measure whether a document can actually be read | why did the census say the file was fine when I had to page through it | is a byte limit enough to model a read path | how do I set a size target for a document a session must read in full | token cap versus byte cap when reading files
- **date:** 2026-08-08 · **status:** current
- **evidence:** `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.3` (both ceilings observed while executing the leaf that measures them); scripts/live_doc_inventory.py (the `--census` mode, its two declared ceilings and the one-sample calibration stated in the source); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the doctrine's checklist step 4 — measure *read path*, not only size); SESSION_BOOTSTRAP.md (the tier contract that makes a read mandatory, and so decides which ceiling breach is a failure)`
- **reverify:** `python3 scripts/live_doc_inventory.py --census --truncate-limit 262144 | grep -A3 'READ-PATH BREACHES'; python3 scripts/live_doc_inventory.py --census | grep -A3 'READ-PATH BREACHES'   # the SAME tree measured against the loud ceiling alone, then against both: docs/tasks/ goes from 2 members unreadable to 16`
- **source:** [`docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md`](docs/knowledge/a-capacity-ceiling-is-rarely-one-number.md)

### a-change-scoped-gate-must-name-its-comparison-basis
_A gate that asserts a property of a CHANGE must name its comparison basis — and *the worktree against HEAD*, the obvious choice, is identically empty at the one enforcement layer that cannot be bypassed_

- **answers:** how do I gate a property of a change rather than a property of the tree | should a pre-commit check read the worktree, the index, or git diff --cached | why does my change-scoped check pass vacuously in CI | is a task tree's Last updated field's growth gated, or still only prose | may I append a Previously link to a task tree's Last updated field | how do I write a one-sided size assertion without firing on compliance | what does a task file's Last updated field cost across the collection
- **date:** 2026-08-14 · **status:** accepted
- **evidence:** `scripts/part_change_gate.py (the harness, the assertion, the 18-row rung-R1 control, and `--replay` / `--census`); scripts/check_memory_architecture.sh (the host — a fourth assertion, not a twelfth doctrine); docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md §(b)/(c) (the binding this leaf executes, and the harness `UNGATED-PRACTICE-AUDIT.10` attaches to); docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md §(a)/(d)/(f) (the contract, the additive operation, and the gap named as `.16b3d`); docs/TASK_TREE.md *Required Task File Sections* (the amended Metadata clause this gate mechanizes); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (rung R1); TOOLBOX.md §6 (exit-code discrimination, and the saturated-instrument trap); DOCTRINE_ENFORCEMENT.md §9 (the *delete the subject* probe, and the E4 blindness this basis ruling routes around)`
- **reverify:** `python3 scripts/part_change_gate.py --self-test   # expect 18 rows / 0 failed, with S0 asserting the REAL repository silent BEFORE any row runs, S4 firing on `+`/`;` accretion that contains no `Previously` at all, S5 firing on a SECOND field line, S6 SILENT on a shrink, and F2/F3 the two anti-vacuity floors at exit 2. Then: python3 scripts/part_change_gate.py --census   # expect 91 parts / 92 field lines / 72,716 B / median 77 B, the two frozen chains still 33,890 B and 21,782 B (a SMALLER number is a retro-edit and a failure, per 0063 §(d)), and DIFFERENTIAL-SIMULATION reported as MULTI-LINE. Then: python3 scripts/part_change_gate.py --replay   # expect 248 of 314 AT-RISK rewrites (79.0 %) over 44 parts and 66 shrinks over 27, with the LAST growth event at 90def07 -- the commit immediately BEFORE 16b3ab5, which landed the prose rule. READ THE RATE, NOT THE COUNT: the denominator was added by the 2026-08-14 AMENDMENT below, after its absence let this record's own Consequences section read an EMPTY window as a clean one. The growth figures are HISTORY and cannot move; the shrink count can only rise if someone retro-edits, which 0038/0031 forbid. Then, the leg that carries the amendment: python3 scripts/part_change_gate.py --replay --since 16b3ab5   # expect 2 field edits, BOTH date-only, 0 at-risk, and the instrument REFUSING the reading with `EXPOSURE TO THE PREDICATE IS ZERO`. If that ever reports a nonzero at-risk count, the window has finally been exercised and the amendment's "E1 has not been tested" can be revisited on evidence. Finally: bash scripts/check_doctrines.sh   # expect 11 registered doctrines and NO twelfth -- a twelfth carrying this subject falsifies 0065 rather than implementing it.`
- **source:** [`docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md`](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md)

### a-clean-residual-only-covers-its-own-universe
_A residual of **0** proves an extractor covered **its** universe — never that the universe was the right one; two instruments have now reported a clean zero while missing real members_

- **answers:** my inventory says residual 0, is it complete | how can a census be complete and still miss files | what does a zero residual actually prove | why did my extractor miss a file that obviously exists | is glob *.md a safe universe for live documents | how do I choose the universe for a census | my denominator was measured over the wrong set | how do I prove an inventory is complete | why is a count floor not enough for a census | does .cursorrules count as a live document
- **date:** 2026-08-08 · **status:** current
- **evidence:** `docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md §(a) (instance 1 — a denominator of 80 taken over `docs/knowledge` alone where the governed set is 133 across two directories, and the record's own `reverify:` leg reproduced the error faithfully); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.2` (instance 2 — `residual 0` over tracked `*.md` while two tracked bootstrap pointers carry no extension); scripts/live_doc_inventory.py (the repaired universe, derived from `scripts/check_memory_architecture.sh`'s own `BOOTSTRAP_FILES` array rather than hand-listed); scripts/measure_km_evidence.py (instance 1's instrument); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the doctrine whose checklist says *inventory every live document*, not every `*.md`)`
- **reverify:** `python3 scripts/live_doc_inventory.py | tail -3   # 289 tracked live docs = 287 *.md + 2 extension-less bootstrap pointers, residual 0. Now run the PRE-REPAIR extractor and read its residual: git show <the commit before this card>:scripts/live_doc_inventory.py > scripts/.baseline.py && python3 scripts/.baseline.py | tail -3 && rm scripts/.baseline.py   # 287 *.md, 33 surfaces, residual 0 — A CLEAN ZERO WITH TWO LIVE DOCUMENTS MISSING. COPY IT INTO scripts/, NOT INTO .cache/scratch/: that script resolves its repository root from its own __file__, so run from a scratch directory it reports 0 surfaces / 0 bytes and the control passes vacuously. That happened on the first attempt at this very probe.`
- **source:** [`docs/knowledge/a-clean-residual-only-covers-its-own-universe.md`](docs/knowledge/a-clean-residual-only-covers-its-own-universe.md)

### a-constructed-fixture-protects-the-input-not-the-premise
_A constructed fixture protects the INPUT, not the PREMISE — every control that went RED was pinned to a live fact about the repository, and a control is the one artifact here with no watcher_

- **answers:** why did four negative controls go red at once | what does rung R1 actually protect a control from | how do I write a control row that will not go stale | what is scripts/sweep_controls.py | how do I fire every control in this repository | should a control assert a measured value or an invariant | what watches the negative controls | why is a control allowed to be red for weeks without anyone noticing
- **date:** 2026-08-15 · **status:** accepted
- **evidence:** `scripts/sweep_controls.py (the instrument, 19 rung-R1 --self-test rows); docs/tasks/CLAIM-VERIFICATION-ADOPTION.md (the owning tree, leaf .1c); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (the rung table this record refines); docs/decisions/0071-a-provenance-tag-is-a-self-tick.md (the 0-of-27 reach measurement this record explains the cost of); docs/decisions/0033-shadow-enumeration-classification.md (a pinned literal that mirrors a derivable set); docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md (the unobserved-layer shape, one level down); docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md (the seal that moved two of the four premises); TOOLBOX.md §6`
- **reverify:** `python3 scripts/sweep_controls.py --self-test   # expect 19/19, and read S0 FIRST — it asserts the live derivation clears every floor before any other row runs (TOOLBOX.md §7's saturated-instrument trap). Rows S2 (delete the subject), S3 (class precedence, so the three counts still sum) and F6 (the recursion guard) are the load-bearing ones. Then python3 scripts/sweep_controls.py — expect every executable GREEN and all five finding classes empty. DO NOT PIN THE EXECUTABLE COUNT: the universe is derived from git ls-files and grows with every control added (27 when this leaf was picked, 31 when it ran). What this record claims is not a number but a SHAPE, and it is falsified the day a control goes RED for a reason that is a defect in its subject rather than a moved premise — that would mean the class below is not the dominant one. Cross-check the reach claim with: grep -rn -- '--self-test' scripts/check_doctrines.sh $(grep -oE 'scripts/check_[a-z_]+\\.sh' scripts/check_doctrines.sh | sort -u)   # expect no match: no control mode runs at E3 or E4`
- **source:** [`docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md`](docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md)

### a-delegated-bound-expires-when-its-owner-closes
_A declaration that delegates its bound to another work unit — *"bounded by the transition owned by `.10`"* — becomes false the moment that unit closes without delivering it, and no gate re-reads it_

- **answers:** why did a registry role claim a bound that never happened | how do I record that another task owns a surface's limit | a task tree closed but the thing it promised did not land | why does no doctrine check catch a stale role field | can a check verify a promise about a future commit | docs/tasks/ aggregate is not bounded by anything | did .10's seal shrink the task-tree collection | why is a headline metric improving while the thing it measures gets worse | surface granularity hid a member-level regression | how should a registry name a bounding operation
- **date:** 2026-08-12 · **status:** current
- **evidence:** `docs/live-doc-registry.json (the `task-trees` record's `role`, which still reads *"bounded by the CLOSED-TREE ARCHIVE TRANSITION owned by .10"*); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.10` Closure (which repeats the claim at the moment of closing) and `.4b2`'s split (which measured it false, and registered `.16`); LIVE_DOCUMENT_SIZE_CONTAINMENT.md *Registry and mechanical enforcement* (the minimum fail list has no clause for a bound whose operation never ran); DOCTRINE_ENFORCEMENT.md §9 (a deterministic check reads the tree, and a promise about a future commit is not in it)`
- **reverify:** `git ls-files --with-tree=8928e05 docs/tasks/ | wc -l; git ls-files docs/tasks/ | wc -l; git log --oneline --diff-filter=D -- docs/tasks/   # 89, 89, and EMPTY: .10b's seal removed 70 rows from docs/TASK_TREE.md and zero files from the collection that index names. Then: python3 -c \"import json;d=json.load(open('docs/live-doc-registry.json'));print([s['role'][:80] for s in d['surfaces'] if s['path']=='docs/tasks/'])\"`
- **source:** [`docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md`](docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md)

### a-fixpoint-converges-for-content-not-for-history
_A "measure, write, re-measure" fixpoint converges for a size and never for a commit count_

- **answers:** why is my declared commit tally wrong the moment it lands | can I pin a number that counts commits | the check went red in the commit that recorded it green | live-doc-authority: FAIL: declares governed_commits N, git measures N+1
- **date:** 2026-08-12 · **status:** current
- **evidence:** `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md (.20); TOOLBOX.md §10; docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md`
- **reverify:** `python3 scripts/live_doc_inventory.py --authority; git log --format=%h 2d01e8e..HEAD -- TOOLBOX.md | wc -l`
- **source:** [`docs/knowledge/a-fixpoint-converges-for-content-not-for-history.md`](docs/knowledge/a-fixpoint-converges-for-content-not-for-history.md)

### a-one-value-field-is-not-a-completion-journal
_A field whose contract holds ONE value is not a completion journal — stop the accretion by writing the rule against the CONTRACT, never against the syntax the worst instance happens to use_

- **answers:** what does the Last updated field in a task tree hold | may I append a Previously entry to a task tree's Last updated field | how do I stop a one-value field from growing into a journal | how do I prove content is duplicate before changing the rule that produces it | why write a containment rule against the contract instead of the offending syntax | is a residue word that survives the widest corpus really unrecoverable | why is the Changelog exempt when the Last updated field is not | what is the exact-token bias in a recoverability residue figure
- **date:** 2026-08-13 · **status:** accepted
- **evidence:** `scripts/last_updated_field_recoverability_probe.py (the five-layer residue measurement and its anatomy); scripts/task_part_pressure_probe.py (the ANATOMY leg — `## metadata` 161,776 B / 3.9 %, and the widest content line attributed to its section); docs/TASK_TREE.md (*Required Task File Sections* — the amended Metadata clause); docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md §(d) (which already attributed the 33,890 B line to a `- Last updated:` field); docs/decisions/0038-changes-md-position-repair-by-pointer.md and docs/decisions/0031-ssd-volume-exclusivity.md (a landed layer-B record is not retro-edited); docs/decisions/0042-task-tree-index-is-a-mixed-surface.md (the same defect one layer up, in the index row's frontier cell); MEMORY_ARCHITECTURE.md §12 (re-narrating git history into prose docs); COMMIT.md step 2 and docs/decisions/0053-changes-md-retirement.md (the evidence surface this field was restating)`
- **reverify:** `python3 scripts/last_updated_field_recoverability_probe.py   # expect a MONOTONE five-layer sweep 100.0 % -> ~22.6 % -> ~5.1 % -> ~4.2 % -> 0.0 %, and an ANATOMY of 0 identifier / 0 numeric at the tracked corpus. READ THE PROSE COUNT WITH ITS OBSERVER EFFECT, which is stated here in advance per 0055/0056 rather than left to falsify this record on its first re-run: the LICENSING reading, taken before this commit's own prose entered the tree, was 654 / 147 / 123 / ONE prose survivor -- the bare plural `magnitudes`, which occurs in exactly two places repo-wide and fails to be covered by the second ONLY because words() matches [a-z0-9_]+ so `pinned_magnitudes` in scripts/pinned_git_tally_census.py tokenizes WHOLE. Re-derive that with `python3 -c \"import sys; sys.path.insert(0,'scripts'); from changes_recoverability_probe import words; print(sorted(w for w in words(open('scripts/pinned_git_tally_census.py').read()) if 'magnitude' in w))\"`, which prints magnitude, magnitude_floor and pinned_magnitudes. POST-COMMIT THE SURVIVOR READS 0, because documenting it wrote the bare plural into the corpus -- the residue tracked the write-up, not the field, which is why the STABLE claims are the layer ORDERING, the zero identifier/numeric anatomy, and the `evidence` row near 22.6 %, never the last cell's exact integer. The sweep endpoints are the rung-R1 control (0047): `--corpus none` MUST report 100 % and a floor fails the run at exit 2 if it does not, so a probe stuck at either end is measuring nothing. Then: python3 scripts/task_part_pressure_probe.py   # expect `## metadata` FLAT rather than smaller across following slices, and the widest content line still 33,890 B at SEMANTIC-INTROSPECTION-EXPANSION:9 — a SHRINKING number here means something was deleted and is a failure of .16b3b, not a success.`
- **source:** [`docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md`](docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md)

### a-part-is-rolled-over-when-it-cannot-absorb-one-more-update
_A part rolls over when fewer than one ordinary update fits below its frozen ceiling — the trigger is TRANSACTIONS, the operation is seal-and-continue, and the tree status is `sealed`_

- **answers:** when should a task tree be split into two trees | what triggers a rollover on a per-part size limit | why is the rollover trigger measured in transactions rather than bytes | what status does a task tree take when it is closed to new writes | how do I close a file to writes without retiring the strategy in it | how does a sealed task tree keep its work-unit ids resolvable | where does the predecessor/successor link between two task trees live | how do I name the successor of a sealed task tree | can a rollover move open work out of a sealed file | how is a sealed file proved immutable | why does a sealed part report a quantum of zero | is a per-part rollover trigger the same thing as a milestone
- **date:** 2026-08-13 · **status:** accepted
- **evidence:** `scripts/task_part_pressure_probe.py (the ROLLOVER leg — trigger verdict per part, seal state, post-seal touch count); scripts/control_task_part_pressure_probe.py (rows U1-U9: the trigger swept to both endpoints, the declaration's four floors, the seal declaration deleted outright, and a fabricated post-seal write); docs/live-doc-registry.json (`docs/tasks/` → `limits.per_part.rollover`, and `navigation.index_entries` 89 → 90); docs/TASK_TREE.md (`Status Vocabulary`'s ninth term and the live window's terminal set); docs/tasks/TEMPLATE.md (the two Metadata fields a rollover writes); scripts/gen_task_index.py + scripts/check_enumeration_parity.sh (the continuation column, in the identity tuple both pairs hold at exact parity); docs/tasks/STRUCTURED-EMISSION-EXPANSION.md (sealed) and docs/tasks/STRUCTURED-EMISSION-EXPANSION-2.md (its successor); docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md (this operation FREEZES and never repays); docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md (why the sealed file stays a live member); docs/decisions/0038-changes-md-position-repair-by-pointer.md and docs/decisions/0031-ssd-volume-exclusivity.md (landed layer-B records are not retro-edited); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the rollover milestone's own words, and the atomic transition protocol's step 5)`
- **reverify:** `python3 scripts/task_part_pressure_probe.py   # expect the ROLLOVER leg: 0 part(s) past the trigger, and docs/tasks/STRUCTURED-EMISSION-EXPANSION.md reported `sealed` with quantum 0 / post-seal touches 0. BEFORE this record it read 1 part at 0.9 transactions. The BASELINE MUST BE UNCHANGED and that is the point rather than a caveat: worst part 571,398 B and 39 parts over target, both byte-for-byte what .5b pinned, because 0061 (a) established that an additive operation can only FREEZE. THE OBSERVER EFFECT IS STATED IN ADVANCE per 0055/0056 and TOOLBOX.md §10: this record's own leaf extends docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md, one of the parts measured, so the aggregate and that part's bytes grow with every later commit — a re-run printing larger figures there is growth, not drift. The STABLE claims are: 0 parts past the trigger, the sealed part's quantum 0, the worst-part baseline unchanged, and 90 members where there were 89. Then: python3 scripts/control_task_part_pressure_probe.py   # expect 29/29 — and read rows U1-U9, not B-H: the floors only prove the probe can fail, while U1/U2 sweep the trigger to both endpoints (none triggered / every part with a forward quantum triggered), U8 DELETES THE SUBJECT — neuter the seal declaration and the frozen part is rollover-required again, so the reported zero is known to track the artefact — and U9 fabricates the post-seal write the leg reports 0 of. Then the parity leg the link rests on: bash scripts/check_enumeration_parity.sh   # the identity tuple now carries the continuation, so a seal that writes the link in only one direction FAILS. Then: python3 scripts/control_task_index.py   # 26/26, the continuation legs being M1 (both directions resolve, every other member reports none) and L6 (a link written in one direction only FAILS the pair).`
- **source:** [`docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md`](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md)

### a-pointer-file-is-bounded-by-its-section-set
_An overwrite-only file has no growth law — so a recurring "size problem" in one is proof that most of it is not overwrite-only; bound it by a CLOSED SECTION SET and a PER-FIELD budget, and size the file cap for one-call readability rather than economy_

- **answers:** why does MEMORY.md keep running out of headroom if it is overwrite-only | how do I stop a resume pointer from needing to be trimmed every session | what should a layer-A size cap actually be derived from | why is a section whitelist better than a smaller byte cap | how big may MEMORY.md be | what do I do when MEMORY.md exceeds its cap | where do standing directives, gotchas and lane invariants belong | why is raising a live-document cap legitimate here but not at 0036
- **date:** 2026-08-14 · **status:** accepted
- **evidence:** `MEMORY.md (the restructured pointer); scripts/check_memory_architecture.sh (assertions 5 and 6 plus the re-derived caps, with the superseded rationale kept in place rather than rewritten); scripts/control_memory_sections.sh (10 rung-R1 rows); docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md §(c) and §(i) (the derivation this supersedes and the vestigial-axis position it keeps); docs/decisions/0042-task-tree-index-is-a-mixed-surface.md (separation, never a cap — the same repair one file over); docs/decisions/0033-shadow-enumeration-classification.md (repair by deletion, applied to four self-declared pointer sections); docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md §(b) (why this is a fifth assertion inside MEMORY-ARCH and not a twelfth doctrine); TOOLBOX.md §10 (the two read ceilings, and that the token one binds)`
- **reverify:** `bash scripts/control_memory_sections.sh   # expect 10/10, and read S0 FIRST — it asserts the real repository silent before any row runs (§7's saturated-instrument trap). Then bash scripts/check_memory_architecture.sh (expect 0, with a per-field line for each of the four fields). THE FIELD SIZES DRIFT BY CONSTRUCTION — every leaf that lands rewrites active_work_unit and next_action — so do not pin them. READ THE STABLE CLAIMS: the file declares exactly TWO sections; every field is at or below 384 B; and the file is far below its cap. This record is FALSIFIED the day a fifth section is needed that cannot be routed to layer B or C — that would mean layer A's contract really did expand, which is the only thing that licenses changing these numbers.`
- **source:** [`docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md`](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md)

### a-projection-that-must-outlive-its-source
_A duplicate list that must **outlive** the set it mirrors is the one shadow you may not repair by deletion — generate it, gate it, and let the gate be the doctrine that already owns the subject_

- **answers:** when may I keep a list that duplicates an authoritative set | decision 0033 says delete the copy, when does that not apply | how do I make a generated index trustworthy | does generated mean fresh | should a new gate be a new doctrine or a pair in an existing one | how do I give a collection a complete front door | what proves that a front door is complete | why does docs/TASK_TREE_INDEX.md exist | how do I check the front-door completeness clause mechanically | what are the three proofs of collection completeness | why is the node id domain duplicated outside docs/tasks | how did the seal's authority cost go from 222 to 0 | what is a resolution domain and where should it live | how do I prove a zero in a measurement is real
- **date:** 2026-08-13 · **status:** accepted
- **evidence:** `scripts/gen_task_index.py (the generator and its `--check`); docs/TASK_TREE_INDEX.md (the artefact); scripts/check_enumeration_parity.sh pairs 8 and 9 (the gate); scripts/live_doc_inventory.py `front_door_completeness()` and `task_leaf_ids()`; scripts/control_task_index.py (24 rows) and scripts/control_task_collection_seal_probe.py (19 rows, L4 the discriminating one); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.16b1`; LIVE_DOCUMENT_SIZE_CONTAINMENT.md *Core invariant* (the front-door completeness clause); docs/decisions/0033-shadow-enumeration-classification.md (rule (a) and rung R1); docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md`
- **reverify:** `python3 scripts/task_collection_seal_probe.py --seal-set terminal   # the AUTHORITY leg is 0 of 479 where 0058 measured 222; then prove the zero is caused by the artefact rather than by a dead leg: python3 scripts/control_task_collection_seal_probe.py   # row L4 starves the index of the terminal trees' ids and the 222 comes straight back. python3 scripts/control_task_index.py   # 24 rows: the floors, the clause's eight failure modes, and rows L1-L5 mutating the real tracked index and restoring it under a SHA-256 proof.`
- **source:** [`docs/decisions/0059-a-projection-that-must-outlive-its-source.md`](docs/decisions/0059-a-projection-that-must-outlive-its-source.md)

### a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve
_A promoted producer falsified the claim it was promoted to preserve — the count was wrong, the pointer and the conclusion held, and the correction is additive_

- **answers:** what happens when re-running a published claim disagrees with it | how do I correct a landed number without rewriting it | how many tracked scripts write scratch off the repository volume | what is scripts/offvolume_scratch_census.py | did the two seeded leg-3 breaches get promoted or re-labelled | why was the corruption archaeology count wrong | what is a number taken from a different surface than the one being reported
- **date:** 2026-08-15 · **status:** accepted
- **evidence:** `scripts/offvolume_scratch_census.py (the promoted producer, 15 rung-R1 --self-test rows); docs/tasks/CLAIM-VERIFICATION-ADOPTION.md (the owning tree, leaf .1d); docs/tasks/UNGATED-PRACTICE-AUDIT.md (leaf .11, whose VERIFY WITH demanded a re-runnable floored census); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md (leaf -2.31, the corrected claim); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (pointer repair vs claim rewrite — the rule this applies); docs/decisions/0071-a-provenance-tag-is-a-self-tick.md §(d) (a number from a different surface, named); docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md (the sibling finding, same day); docs/decisions/0031-ssd-volume-exclusivity.md; TOOLBOX.md §9`
- **reverify:** `python3 scripts/offvolume_scratch_census.py --self-test   # expect 15/15, S0 first. Then python3 scripts/offvolume_scratch_census.py — expect 5 off-volume calls at 4 SITES and 2 on-volume, with 3 calls at 2 sites inside registered checks. THE SITE COUNT IS THE FIGURE `UNGATED-PRACTICE-AUDIT.11` PUBLISHED; do not compare it to the call count. It falls to 0 when .11 lands its repairs, which is success and not a broken instrument — the floor that fires then is F4 on the ON-VOLUME class, and that class only grows. The archaeology leg re-derives with: git show 0d44612:docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md | grep -c '## Current Frontier'   # expect 5, NOT the 2 that -2.31 published; git rev-parse --short 7322157^ must print 0d44612, which is the leg that DID hold. The map-size leg: git show 604250b:KNOWLEDGE_MAP.md | wc -c   # expect exactly 568414. This record is falsified if a re-run reproduces -2.31's 2 under any predicate that also names lines 18 and 308.`
- **source:** [`docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md`](docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md)

### a-provenance-tag-is-a-self-tick
_A provenance TAG is a self-tick — where a leg has a structural oracle, MEASURE it instead; and a gate that catches the rare form of a defect while staying blind to the common one is not worth minting_

- **answers:** did ANVIL adopt the claim-verification standard | what does checked mean in this repository | should I write a claim tag next to a published number | which of the three claim-verification legs does ANVIL already own | how many published claims in docs/tasks name a producer a reader can re-run | why is there no twelfth doctrine for claim verification | what is scripts/claim_leg_census.py | which portable architecture number is claim verification in ANVIL | is the claim-verification standard itself in this repository
- **date:** 2026-08-15 · **status:** accepted
- **evidence:** `scripts/claim_leg_census.py (the instrument, 18 rung-R1 --self-test rows); docs/tasks/CLAIM-VERIFICATION-ADOPTION.md (the owning tree, leaf .1a); docs/decisions/0052-live-document-size-containment-adoption.md (the FIFTH portable architecture — the ordinal this record corrects); docs/decisions/0033-shadow-enumeration-classification.md (the shadow test, and why an external standard is not one); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (the RETIRED class, which the census's first cut got wrong); docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md §(c) (a prose predicate that passes the case it was built for measures nothing — why leg 3 is structural here); DOCTRINE_ENFORCEMENT.md §6.1 (a box is EARNED, not ticked) and §9 (the vacuity acceptance test); TOOLBOX.md §11`
- **reverify:** `python3 scripts/claim_leg_census.py --self-test   # expect 18/18, and read S0 FIRST — it asserts the real repository clears every floor before any row runs (TOOLBOX.md §7's saturated-instrument trap). Rows S3/S3b/S3c are the load-bearing trio: never-existing ⇒ breach, retired-but-recoverable ⇒ NOT a breach, and the SAME field flipping between them when only the history is swept — a leg returning a constant passes none of the three. Then python3 scripts/claim_leg_census.py. THE PERCENTAGES DRIFT BY CONSTRUCTION — every leaf that lands writes another Verification field — so do not pin them. READ THE STABLE CLAIMS: legs 1 and 2 are UPPER BOUNDS and say so in their own output; leg 3 is structural; and the `none` bucket is far larger than the `untracked` one, which is the whole basis for declining the twelfth doctrine. This record is FALSIFIED the day the `none` bucket falls below the `untracked` one — a narrow gate would then catch the common form rather than the rare one, and the decline would have to be re-argued. Cross-check the ordinal with: grep -rn 'portable architecture' docs/decisions/0052*.md DOCTRINE_ENFORCEMENT.md`
- **source:** [`docs/decisions/0071-a-provenance-tag-is-a-self-tick.md`](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md)

### a-proximity-predicate-is-not-an-endpoint-binding
_A proximity predicate is not an endpoint binding — one sentence, published twice, gets two opposite verdicts; the interval class is DECLINED on its own population's number, and the residue is published where a reader meets it_

- **answers:** is there a gate on claims published in decision-record prose | why is there still no twelfth doctrine after the claim-verification adoption | how many interval claims are published in ANVIL's decision records | what is scripts/prose_interval_census.py | can a lexical predicate tell whether a duration names its endpoints | what fraction of the claim-verification violations does an interval gate catch | should claim_leg_census.py be widened to docs/decisions | what is unenforced about CLAIM_VERIFICATION.md in this repository | why did the first population count of prose intervals have three defects
- **date:** 2026-08-16 · **status:** accepted
- **evidence:** `scripts/prose_interval_census.py (the tracked floored producer, 24 rung-R1 --self-test rows); docs/tasks/CLAIM-PROSE-UNMEASURED.md (the owning tree, leaves .0 and .1); docs/decisions/0071-a-provenance-tag-is-a-self-tick.md §(c) (the blindness-ratio test this record applies to a second population, and §(d)'s a-number-from-another-surface); docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md (the seeded defect, its additive correction, and the sentence that named this population unmeasured); docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md (the correct interval the discriminator must stay silent on); docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md §(c) (what a prose predicate is worth here); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (rung R1); DOCTRINE_ENFORCEMENT.md §9 (a gate that cries wolf gets deleted, and the vacuity acceptance test); CLAIM_VERIFICATION.md §3-§4`
- **reverify:** `python3 scripts/prose_interval_census.py --self-test   # expect 24/24, and read S0 FIRST (TOOLBOX.md §7's saturated-instrument trap). The load-bearing rows are S1/S1b/S1c — `.0`'s own pattern rebound in-process, proving BOTH halves of the extractor correction live — S9 (paragraph silent / sentence FIRES on the same correct claim) and S10/S10b (list items must not merge). Then python3 scripts/prose_interval_census.py — expect 18 claims across 8 records, 15 sourced / 3 unsourced, and the three firings all in 0073. THE POPULATION DRIFTS BY CONSTRUCTION: every new decision record may add intervals, so do NOT pin 18. READ THE STABLE CLAIMS instead: the same sentence at 0073:137 and 0073:183 must still receive OPPOSITE verdicts — that is the whole argument and it needs no hand-classification. This record is FALSIFIED the day a predicate silences 0073:183 and fires on 0073:101 while binding an endpoint to its interval rather than to its paragraph. Cross-check the scope ruling with: python3 scripts/prose_interval_census.py --scope sentence   # expect 0057 among the firings, i.e. cry-wolf on a correct claim.`
- **source:** [`docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md`](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md)

### a-registration-commit-cannot-name-a-resolvable-id
_A tree-**registration** commit can only name `<TREE>.0`, and the ID Rules guarantee that id resolves against nothing_

- **answers:** why does my commit subject FOO.0 resolve against no task-tree node | what work-unit id do I use when registering a NEW task tree | why does live_doc_inventory --authority fail on a registration commit | what is the pinned grandfathered authority residue and may I add to it | can a task file declare zero nodes | does .githooks/commit-msg prove a work-unit id exists | why did a commit subject starting with MEMORY.md pass the commit hook
- **date:** 2026-08-13 · **status:** current
- **evidence:** `.githooks/commit-msg (the shape pattern `^[A-Z][A-Z0-9-]+(\\.[0-9A-Za-z]+)+`); docs/TASK_TREE.md `ID Rules` (\"Child IDs append dot-separated POSITIVE integers\"); docs/live-doc-registry.json `class_limits.maintained_reference.authority_grandfathered` (17 commits, pinned by count + SHA-256); scripts/live_doc_inventory.py `era_unresolvable()`; docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md §(e); docs/tasks/WORK-UNIT-ID-DOMAIN-GAP.md`
- **reverify:** `python3 scripts/live_doc_inventory.py --authority   # green, and its summary line reports the 17 PINNED historical commits beside a residue of 0. To see the set itself and prove it is derived rather than asserted, delete `authority_grandfathered` from docs/live-doc-registry.json and re-run: 13 live residue events return, named by commit.`
- **source:** [`docs/knowledge/a-registration-commit-cannot-name-a-resolvable-id.md`](docs/knowledge/a-registration-commit-cannot-name-a-resolvable-id.md)

### a-resolution-table-cannot-be-archived-by-removal
_A collection whose members are permanently **resolved against** by a live gate cannot be bounded by removing them — and that same coupling is exactly what qualifies it for `maintained_reference`, the class that needs no fixed aggregate_

- **answers:** can I archive closed task trees out of docs/tasks/ | what breaks if a task file leaves the repository | why did sealing the closed trees turn --authority red | how do I decide between sealing a collection and splitting its parts | is an archive transition safe for docs/decisions or docs/knowledge | what should I measure before proposing an archive transition | why is docs/tasks/ not rarely-read evidence | when does a collection belong in maintained_reference instead of partitioned_canonical | does docs/TASK_TREE.md index every task tree | the difference between a reader of a collection and a resolver against it | why did removing a file turn a green check red | can I count links to decide whether an archive is safe | why is an inventory of inbound links not enough before a seal | which collections in this repo are resolution tables
- **date:** 2026-08-13 · **status:** accepted
- **evidence:** `scripts/task_collection_seal_probe.py (the four departure-cost legs and their floors) and scripts/control_task_collection_seal_probe.py (15 rows, rung R1); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.16b`'s Split field and Verification Log entry (the figures); scripts/live_doc_inventory.py `task_leaf_ids()` and `authority_residue()` (the resolution the seal would break) with `DERIVED_AUTHORITY_FIELDS`' fail-closed residue leg from `.20`; LIVE_DOCUMENT_SIZE_CONTAINMENT.md *Core invariant* (the front-door completeness clause), *Lifecycle classes* (`maintained_reference`) and *Registry and mechanical enforcement* (the minimum fail list); MEMORY_ARCHITECTURE.md §8 (the work-unit id as the join key); docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md`
- **reverify:** `python3 scripts/task_collection_seal_probe.py --seal-set terminal   # the AUTHORITY leg is the load-bearing figure: governed-era commit-touch events that stop resolving once the terminal trees leave. Then prove it is the REAL gate and not a re-implementation of it: python3 scripts/control_task_collection_seal_probe.py   # rows H-M sweep the selection and hold terminal + open == all on every leg, so no leg can be reporting a constant.`
- **source:** [`docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md`](docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)

### a-rollover-adopts-the-open-work-it-cannot-rewrite
_A rollover ADOPTS the open work it cannot afford to rewrite — the seal is O(1) in the part it closes and O(n) in the successor, because the part being sealed is by definition the one with no room_

- **answers:** may a task tree be sealed while it still has open nodes | what happens to open leaves when the tree that owns them is rolled over | what does a minimal seal actually cost in the part it seals | is the 1,735 B of the first rollover a structural minimum | where does the record of re-homed work live, the sealed file or the successor | why does a sealed tree keep node statuses that are no longer live claims | how do I dispose of a live document part that is out of headroom | why is the seal write O(1) in the sealed part
- **date:** 2026-08-13 · **status:** accepted
- **evidence:** `scripts/rollover_minimal_cost_probe.py (the mandatory-write cost derived from the two modules that read it, plus the open-node census and a seven-row rung-R1 control); scripts/task_part_pressure_probe.py (SEAL_TOKEN, and the HEADROOM leg reading this part at 0.0 transactions / 374 B); scripts/gen_task_index.py (CONTINUATION_FIELDS — the bidirectional link inside the ENUMERATION-PARITY identity tuple); scripts/frontier_integrity.py (the node parse this probe matches, and the check that does NOT object to a frozen frontier); docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md §(a)/(c)/(d)/(f) (the rule this record extends); docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md §(b) (the evidence floor that makes the growth unavoidable); docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md (why a sealed file stays a live member); docs/decisions/0038-changes-md-position-repair-by-pointer.md and docs/decisions/0031-ssd-volume-exclusivity.md (a landed layer-B record is not retro-edited); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (the additive-amendment form used on the corrected count); COMMIT.md step 2 (why an open leaf cannot survive its file being closed to writes)`
- **reverify:** `python3 scripts/rollover_minimal_cost_probe.py --self-test   # expect 7 rows / 0 failed. R4 sweeps the inclusive boundary and R5 reproduces the LIVE 1,735 B vs 374 B reading that opened the question, so a probe reporting everything as fitting FAILS rather than reassures. Then: python3 scripts/rollover_minimal_cost_probe.py --part LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION   # BEFORE the seal this reads MINIMAL SEAL 57 B against 374 B of headroom, FITS, and 28 of 67 nodes open (20 leaves, 8 containers). AFTER the seal the status line already reads `sealed`, so the status delta stays 0 and the successor line is already present -- the figure to re-derive then is the 57 B from `git show <seal-commit>~1:docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md`, not from the worktree. THE STABLE CLAIMS ARE THE RATIO AND THE ORDERING -- mandatory write ~30x below the precedent's 1,735 B, and open leaves strictly fewer than open nodes -- never the last byte of the headroom, which every later commit to a SIBLING part leaves untouched but which the seal itself consumes by 57 B exactly.`
- **source:** [`docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md`](docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md)

### a-shared-host-is-not-a-shared-leaf
_Two ungated thresholds settle in the same HOST but not the same LEAF — a shared mechanism is what `feedback_full_factorization` asks for, and merging the leaves would stall a specified implementation behind an unsettled design question_

- **answers:** should the Last-updated growth gate and the rollover-trigger gate be built together | when do two defects of the same shape belong in one leaf | how do I satisfy full-factorization without merging work items | where does a task-collection change predicate belong | why does a sealed member constrain other trees' mechanical sweeps
- **date:** 2026-08-13 · **status:** accepted
- **evidence:** `docs/tasks/UNGATED-PRACTICE-AUDIT.md `.10` (the gate question, and its own "settled together or explicitly not"); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md `-2.3` (the specified implementation adopted from `.16b3d`); docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md §(f) (the gap `-2.3` was registered for); docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md (the seal this ruling follows); scripts/frontier_integrity.py and scripts/check_memory_architecture.sh (the `.26` precedent — a task-tree structural assertion hosted inside MEMORY-ARCH rather than minting a twelfth doctrine); LIVE_DOCUMENT_SIZE_CONTAINMENT.md ("ordinary appends stop unless the same change performs the declared rollover" — the exemption both legs need)`
- **reverify:** `grep -n 'settled together or explicitly not' docs/tasks/UNGATED-PRACTICE-AUDIT.md   # the question this record answers, in the leaf that asked it. Then: bash scripts/check_doctrines.sh   # expect 11 registered doctrines and NO twelfth — this record's whole operative content is that neither leg mints one. A twelfth id appearing in that registry with either leg's subject FALSIFIES this record rather than implementing it.`
- **source:** [`docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md`](docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md)

### a-standard-and-a-view-under-one-cap
_A normative standard and a per-member view sharing one byte cap is a MIXED surface — so registering a task tree is priced against prose about ID rules, and the repair is separation, never a cap, a rollover, or a raised ceiling_

- **answers:** why can no new task tree be registered in docs/TASK_TREE.md | what do I do when a live document is out of headroom and its ceiling may not be raised | is docs/TASK_TREE.md still a mixed surface after 0042 was executed | why is a rollover the wrong repair for docs/TASK_TREE.md | why can the Active Task Trees frontier not move into docs/TASK_TREE_INDEX.md | how much of the task-tree index row is already held elsewhere | who owns docs/TASK_TREE.md's headroom debt | how do I tell a cap that is too small from a cap measuring the wrong thing
- **date:** 2026-08-14 · **status:** accepted
- **evidence:** `docs/decisions/0042-task-tree-index-is-a-mixed-surface.md (the first mixture in this file and the separation-not-a-cap rule this record applies a second time); docs/decisions/0033-shadow-enumeration-classification.md rule (a) (the three-test shadow classification applied to four of the row's five cells); docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md (the rollover this record declines and why); docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md (ask what the operation does to the figure it is pinned on); scripts/gen_task_index.py header point (2) (`NEVER a frontier restatement`, the generator's own rule that rejects the merge alternative); docs/live-doc-registry.json -> docs/TASK_TREE.md (the 20,480 B inclusive ceiling and its rollover state); docs/tasks/CAPABILITY-BREADTH-EXPANSION.md `.5b` (the slice that consumed 169 of the last 244 B and measured the composition)`
- **reverify:** `python3 - <<'PY'\nimport pathlib\ns = pathlib.Path('docs/TASK_TREE.md').read_text(); lines = s.splitlines(keepends=True)\nhdr = [i for i,l in enumerate(lines) if l.startswith('## ')]\nstart = next(i for i in hdr if lines[i].startswith('## Active Task Trees')); end = next(i for i in hdr if i > start)\nsec = ''.join(lines[start:end]); rows = [l for l in lines[start:end] if l.startswith('| `')]\nper = {}\nfor l in rows:\n    cells = [c.strip() for c in l.strip().strip('|').split('|')]\n    for n,c in zip(['tree','status','lane','frontier','file'], cells): per[n] = per.get(n,0)+len(c.encode())\nprint('total', len(s.encode()), 'section', len(sec.encode()), 'rows', len(rows))\nprint('standard', len(s.encode())-len(sec.encode()), 'duplicated cells', sum(v for k,v in per.items() if k!='frontier'), 'frontier', per['frontier'])\nPY\n# Expect, at the commit this record landed: total 20,417 B; the Active Task Trees section 7,703 B (37.7 %) over 20 rows; the WORKFLOW STANDARD 12,714 B (62.3 %); 2,581 B of row bytes duplicated in the generated index against 2,783 B of frontier. THE TOTAL AND THE ROW COUNT DRIFT BY CONSTRUCTION — every landed leaf rewrites a frontier cell and every opened or closed tree moves a row, and this record's own executing leaf is meant to move them a long way. READ THE STABLE CLAIM instead, which no ordinary commit can move: the standard is the MAJORITY of the file and is invariant of how many trees are open, while the section that grows with the open-tree count is the minority — so the cap binds the wrong quantity. This record is FALSIFIED if the standard ever stops being invariant of the tree count, i.e. if a rule section is found that must grow per tree.`
- **source:** [`docs/decisions/0069-a-standard-and-a-view-under-one-cap.md`](docs/decisions/0069-a-standard-and-a-view-under-one-cap.md)

### a-target-no-admissible-derivation-can-reach
_A per-part target whose contract-protected floor already exceeds it is UNREACHABLE, not in debt — and re-deriving the number is insufficient rather than merely unchosen, because the whole admissible derivation space is bounded below the floor_

- **answers:** why was the docs/tasks per-part target not re-derived from the evidence contract | what is the difference between an unreachable limit and a transition debt | how big can a per-part target legitimately get | why can a task file over its per-part target never come back under it | how do I declare an unreachable limit without storing the set it applies to | what did the docs/tasks per-part multiplicand re-measure change
- **date:** 2026-08-14 · **status:** accepted
- **evidence:** `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.16b3c` (the acceptance this settles, in the sealed predecessor); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md `-2.2` (the adopted leaf that executed it); docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md §(b) (the finding inherited); docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md §(a) (the only bounding operation this collection has, and its additivity); docs/decisions/0053-changes-md-retirement.md (what made the task leaf the sole live-doc evidence surface); docs/live-doc-registry.json `docs/tasks/` → `limits.per_part.unreachable_for_floored_parts` (the declaration); scripts/live_doc_inventory.py `unreachable_declaration()` (the leg that re-derives it); scripts/control_partition_declarations.sh rows V1–V7 (the control, including the §9 delete-the-subject row); scripts/task_part_pressure_probe.py (the EVIDENCE FLOOR leg the presence predicate reuses)`
- **reverify:** `python3 scripts/live_doc_inventory.py --partitions   # expect exit 0 with docs/tasks/ at a 23,552 B target. Then: bash scripts/control_partition_declarations.sh   # expect 30/30, and read row V6 — it deletes the declaration outright and MUST fire, which is what stops this record's leg from passing vacuously. The load-bearing arithmetic is one line: health_target.lines x health_target.max_line_bytes is the ceiling of the whole derivation space, and this record is FALSIFIED the day a part's evidence leg fits under it.`
- **source:** [`docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md`](docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md)

### a-test-name-can-encode-the-wrong-variable
_`recursive_hierarchy_…_at_depth_5` costs **2.31×** `…_at_depth_7` — the family's cost is `branching^(depth−1)`, and branching drops 4 → 2 at depth 6, so optimising "the deep ones" targets the cheap half_

- **answers:** why is the depth-5 hierarchy test slower than the depth-7 one | which tests make tests/pipeline.rs slow | how do I find the expensive tests in a cargo test target | is anvil's test suite dominated by one test or uniformly slow | how long does tests/pipeline.rs take locally | can I use --report-time on stable rust | how much does running tests in parallel distort a timing measurement | what knob controls how big a generated hierarchy design is | how many modules does a depth-5 branching-4 design have | why did my per-test timing script report one row
- **date:** 2026-08-12 · **status:** current
- **evidence:** `docs/tasks/CI-GATE-HEALTH.md (`.5a`'s baseline, per-test sweep, serial re-run and the `--introspect` verification of the module counts); scripts/measure_test_cost.sh`
- **reverify:** `scripts/measure_test_cost.sh pipeline 8   # expect recursive_hierarchy_* to dominate. Then, WITHOUT timing: ./target/release/anvil --seed 42 --min-hierarchy-depth 5 --max-hierarchy-depth 5 --min-child-instances-per-module 4 --max-child-instances-per-module 4 --introspect   # num_internal_module_occurrences = 341, against 127 for the depth-7/branching-2 config`
- **source:** [`docs/knowledge/a-test-name-can-encode-the-wrong-variable.md`](docs/knowledge/a-test-name-can-encode-the-wrong-variable.md)

### a-tracked-universe-derivation-is-blind-to-an-untracked-member
_A tracked-universe derivation is blind to an untracked member — a registered doctrine had no tracked control, and the sweep of "every control this repository tracks" could not have said so_

- **answers:** does BOOK-LINK-TARGETS have a control | why did the control sweep miss a control | what happens to a recorded reason that expires | how do I promote a scratch producer without changing its measurement | what is scripts/control_book_link_targets.sh | what are scripts/book_link_scan.py and book_link_source.py | why does the untracked-producer census still flag a promoted file
- **date:** 2026-08-15 · **status:** accepted
- **evidence:** `scripts/control_book_link_targets.sh, scripts/book_link_scan.py, scripts/book_link_source.py (the three promotions); scripts/untracked_producer_census.py (the sweep that located them, .1b); scripts/sweep_controls.py (the sweep that could not see them, .1c); docs/tasks/CLAIM-VERIFICATION-ADOPTION.md (leaf .1f); docs/tasks/BOOK-LINK-INTEGRITY.md (the closed tree whose stated reason expired); docs/tasks/BOOK-PARAGRAPH-BLOBS.md leaf .4 (the promotion that already happened); docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md (the sweep this corrects additively); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md; docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md; TOOLBOX.md §6 and §7`
- **reverify:** `bash scripts/control_book_link_targets.sh   # expect 10 rows, 0 failed, and the tree clean after (its trap restores the victim chapter). Then mdbook build book && python3 scripts/book_link_scan.py && python3 scripts/book_link_source.py — expect 0 dead in every class. DO NOT PIN THE DENOMINATORS: 1,146 rendered and 72 authored here against 1,136 and 71 at BOOK-LINK-INTEGRITY.1, the same quantity in a larger book. What is pinned is the ZERO. Then python3 scripts/sweep_controls.py — expect 33 executables, control 14, and every class empty; the 14 is derived and grows. And python3 scripts/untracked_producer_census.py — expect 5 cited, not 7, with the three repro.sh rows unchanged: two promotions cleared by basename collision and two rows REMAIN by design, which §(d) explains. This record is falsified if a control for a registered doctrine is ever found outside scripts/ again without the sweep reporting it — that would mean the class recurs rather than having been closed.`
- **source:** [`docs/decisions/0074-a-tracked-universe-derivation-is-blind-to-an-untracked-member.md`](docs/decisions/0074-a-tracked-universe-derivation-is-blind-to-an-untracked-member.md)

### acceptance-divergence
_How to detect cross-tool acceptance divergence — the `tool_matrix --divergence` column, the `anvil hunt --divergence` axis, and the MCP `divergence` tool_

- **answers:** how do I detect when one tool accepts and another rejects ANVIL output | how do I run an acceptance-divergence check | how do I turn on the tool_matrix divergence column | how do I run anvil hunt with divergence detection | how do I find verilator-vs-yosys acceptance disagreements | what is a DivergenceReport and what fields does it have | how is acceptance divergence different from --diff-sim | how do I detect tool-version-vs-version disagreement | is the divergence version axis exposed over MCP or the CLI | how do I confirm the divergence detector works end to end | what does saw_acceptance_divergence mean
- **date:** 2026-06-17 · **status:** current
- **evidence:** `src/divergence/mod.rs (`divergence::run` / `classify_report` / `classify_version_mismatch` + `DivergenceReport`/`ToolDecision`/`Divergence`/`DivergenceOptions`); src/downstream/mod.rs (`tool_verdict` accept/warn/reject + `validate`/`validate_tool_specs`/`ToolSpec`/`ToolInvocation.version`/`tool_version`); src/bin/tool_matrix.rs (the `--divergence` column + `unit_divergence` + `saw_acceptance_divergence`); src/hunt/mod.rs (`HuntRequest.divergence` → `acceptance_divergence` finding); src/mcp/mod.rs (the controlled `divergence` tool `run_divergence`); src/main.rs (`anvil hunt --divergence`); tests/divergence_e2e.rs (the real-tool e2e gate); book/src/synthesizability.md ("Acceptance divergence across tools"); book/src/agent-mcp.md (the `divergence` tool); docs/decisions/0019-acceptance-divergence-hunting.md`
- **reverify:** `'cargo test --test divergence_e2e -- --ignored   (tool-gated: with Verilator [+ optionally Yosys] on $PATH, asserts an all-agree real-tool sweep records diverged=false and a synthetic accept/reject pair classifies accept_reject; tool-less ⇒ the portable synthetic test still passes, the real-tool tests skip green)'`
- **source:** [`docs/knowledge/acceptance-divergence.md`](docs/knowledge/acceptance-divergence.md)

### acceptance-divergence-hunting
_ANVIL's acceptance-divergence finder is a shared, default-off detector — per-tool accept/warn/reject verdicts + a divergence classifier over the existing run_verilator/run_yosys/run_iverilog primitives — surfaced as a hunt detection axis, a tool_matrix column, and an MCP controlled tool, with tool-version-vs-version as a later increment_

- **answers:** how does ANVIL detect when one tool accepts and another rejects | does ANVIL have an acceptance divergence finder | what is acceptance divergence hunting | can ANVIL compare verilator and yosys accept reject verdicts | does ANVIL detect tool-version-vs-version divergence | what is a DivergenceReport | how does ANVIL classify a tool verdict accept warn reject | is acceptance divergence a hunt detection axis | does the divergence detector reuse run_verilator run_yosys run_iverilog | how is acceptance divergence surfaced over MCP | is there a tool_matrix divergence column | what counts as an acceptance divergence finding | how does ANVIL differ from --diff-sim for finding tool bugs | where does ANVIL retain a divergent artifact reproducer
- **date:** 2026-06-17 · **status:** accepted
- **evidence:** `docs/tasks/ACCEPTANCE-DIVERGENCE-HUNTING.md (the owning tree; this is its .1 design leaf); docs/decisions/0017-api-first-everything-mcp-accessible.md (the API-completeness gate this lane must satisfy); docs/decisions/0018-bug-hunt-orchestration-loop.md (the hunt engine this detector plugs into — its .1 names ACCEPTANCE-DIVERGENCE-HUNTING as the natural next detector); docs/decisions/0004-agent-introspection-mcp-lane.md (the controlled-tool sandbox/allow-list/RAM-guard/audit discipline + the no-shadow-simulator ceiling); docs/decisions/0011-semantic-introspection-derived-query-surface.md (the SCHEMA-DERIVED projection discipline the verdicts/report obey); src/downstream/mod.rs (the EXISTING primitives this composes — AcceptanceTool{Verilator,Yosys,Iverilog}+from_name+binary, YosysMode{WithoutAbc,WithAbc,Both}+yosys_mode_slug, ToolInvocation{tool,argv,success,exit_code,stdout_log,stderr_log,error}, run_verilator/run_yosys/run_iverilog_compile (+ _design variants), first_tool_warning folding a warning into success=false, generate_dut_artifact(cfg)->(kind,top,sv), introspect_dut_artifact, validate(seed,cfg,&ValidateOptions)->ValidateReport{run_id,lane,kind,top,sandbox,tools,ok,declined}, MinimizeOptions/MinimizeReport, ValidateOptions{tools,yosys_mode,mem_limits,sandbox_root,keep_sandbox}); src/hunt/mod.rs (the inline accept/warn/reject classifier in hunt::run to be extracted, the HuntRequest.diff_sim precedent for an optional detection axis, HuntFailure.detection string, the reproducer-bundle emitter write_bundle/HuntBundle); src/diff_sim/mod.rs (the DIFFERENTIAL-SIMULATION.3b.1 + BUG-HUNT-ORCHESTRATION.2a extract-then-reuse precedent — run_agreement + DiffSimReport — and the complementary semantic-agreement axis); src/bin/tool_matrix.rs (ModuleReport.verilator:Option<ToolInvocation>/yosys:Vec<ToolInvocation>/iverilog_compile/diff_sim:Option<DiffSimReport> column precedent + select_diff_sim_subset/classify_diff_sim_axis representative subset selector + the saw_* CoverageSummary facts); src/mcp/mod.rs (tools_list/tools_call dispatch, run_validate/run_minimize/run_hunt controlled-tool shims, the artifact cache + anvil://audit/log, the analyze named-query registry, -32602 on bad input); src/introspect/mod.rs (content_run_id FNV-1a addressing, SCHEMA_VERSION "1.11", IntrospectionDocument)`
- **source:** [`docs/decisions/0019-acceptance-divergence-hunting.md`](docs/decisions/0019-acceptance-divergence-hunting.md)

### agent-introspection-mcp-lane
_ANVIL exposes agent control + deep introspection as a default-off MCP adapter beside the generator core_

- **answers:** should ANVIL expose an MCP server for AI agents | what is ANVIL's agent / MCP interface architecture | is the ANVIL MCP server inside the generator core | why doesn't ANVIL need a stateful simulator-style session API | can an AI agent drive ANVIL to find downstream tool bugs | what RTL-simulator MCP advice applies to ANVIL | what is the ANVIL introspection API
- **date:** 2026-06-14 · **status:** current
- **evidence:** `docs/decisions/0004-agent-introspection-mcp-lane.md; docs/tasks/AGENT-INTROSPECTION-MCP.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/decisions/0004-agent-introspection-mcp-lane.md`](docs/decisions/0004-agent-introspection-mcp-lane.md)

### agent-introspection-schema
_ANVIL's agent-introspection schema is a versioned envelope derived from existing metrics/manifest/config_

- **answers:** what fields does the ANVIL introspection schema expose | where is the ANVIL introspection schema spec | is the ANVIL introspection schema versioned | what is anvil schema_version | does the ANVIL introspection adapter compute new truth | what is the ANVIL introspection envelope | how is the ANVIL introspection schema kept from drifting | what is invariant SCHEMA-DERIVED
- **date:** 2026-06-14 · **status:** current
- **evidence:** `docs/AGENT_INTROSPECTION_SCHEMA.md; src/metrics.rs; src/config.rs; src/bin/tool_matrix.rs; docs/decisions/0004-agent-introspection-mcp-lane.md`
- **source:** [`docs/knowledge/agent-introspection-schema.md`](docs/knowledge/agent-introspection-schema.md)

### agent-mcp-expansion-surface
_Broaden the read-mostly agent/MCP surface by projecting recorded facts, routing non-DUT lanes, and adding an optional HTTP transport_

- **answers:** how does an ANVIL agent ask what coverage is not yet exercised | how are downstream coverage gaps surfaced over MCP | does the coverage_gaps MCP tool recompute coverage | where does the coverage_gaps MCP tool get its data | can the ANVIL MCP server generate microdesign or frontend artifacts | how do non-DUT lanes reach the MCP interface | does anvil-mcp support an HTTP transport | is the anvil-mcp HTTP transport on by default | what invariants constrain the AGENT-MCP-EXPANSION lane
- **date:** 2026-06-15 · **status:** current
- **evidence:** `docs/decisions/0005-agent-mcp-expansion-surface.md; docs/tasks/AGENT-MCP-EXPANSION.md; src/mcp/mod.rs; src/bin/tool_matrix.rs; src/umbrella/mod.rs`
- **source:** [`docs/decisions/0005-agent-mcp-expansion-surface.md`](docs/decisions/0005-agent-mcp-expansion-surface.md)

### an-additive-operation-cannot-repay-the-baseline-it-is-additive-to
_A remediation that may not delete cannot repay a size baseline — it can only freeze it; measure the evidence FLOOR and the headroom in TRANSACTIONS before naming an owner_

- **answers:** will splitting a task tree in two make the file smaller | why does an additive split leave the per-part debt baseline unchanged | how do I bound a part I am not allowed to delete anything from | what is the floor under a per-part size target | can a per-part target be unreachable by construction | how do I order size remediation work across many parts | which part of a collection will breach its ceiling first | why is the biggest file not the most urgent one | what does headroom measured in transactions mean | a debt record names a remediation owner but no operation can repay it, now what | how much of docs/tasks/ is protected evidence | why is the widest line in docs/tasks/ not an Acceptance line | how do I amend a claim in the live-doc registry
- **date:** 2026-08-13 · **status:** accepted
- **evidence:** `scripts/task_part_pressure_probe.py (the three legs — anatomy, evidence floor, headroom); scripts/control_task_part_pressure_probe.py (20 rows, 0 failed; the identity and sweep rows are the load-bearing ones); docs/live-doc-registry.json (`docs/tasks/` → `limits.per_part`, its frozen `ceiling_basis`, and the `2026-08-13` amendment to `multiplicand_derivation`); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md (`.16b3`'s Split field and Verification Log entry); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (rule 5 — prove the duplicate before a byte moves; the ratchet runs down only); COMMIT.md step 2 + DOCTRINE_ENFORCEMENT.md §6 (the evidence leg that may not be trimmed); docs/decisions/0053-changes-md-retirement.md (which made the task leaf the sole live-doc evidence surface); docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md (why the member cannot depart); docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md (the aggregate half, settled one leaf earlier); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (the dated-amendment shape used on the registry claim); docs/decisions/0038-changes-md-position-repair-by-pointer.md and docs/decisions/0031-ssd-volume-exclusivity.md (landed layer-B records are not retro-edited)`
- **reverify:** `python3 scripts/task_part_pressure_probe.py   # expect: 89 parts / 4,006,393 B; evidence floor 1,185,432 B = 29.6 % of the aggregate; 14 of 89 parts whose EVIDENCE ALONE exceeds the 22,528 B whole-file target; widest content line 33,890 B at SEMANTIC-INTROSPECTION-EXPANSION:9 in `## metadata`, NOT in an `Acceptance:` field; headroom ranked by TRANSACTIONS with STRUCTURED-EMISSION-EXPANSION at 0.9 and LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION at 4.9. THE OBSERVER EFFECT IS STATED IN ADVANCE, per 0055/0056's precedent and TOOLBOX.md §10's fixpoint note: this record's own leaf extends docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md, which is one of the parts being measured, so the AGGREGATE and that part's BYTES grow with every later commit and a re-run printing larger figures is growth, not drift. The STABLE claims are the ORDERING (headroom ranks the active tree above three larger ones), the fact that 14 parts are floored above target, and that the widest line is a Metadata field. Then: python3 scripts/control_task_part_pressure_probe.py   # 20/20 — and read rows M-T, not B-H: the floors only prove the probe can fail, while M-Q are partition identities three independent products must satisfy and R-T are parameter sweeps a leg returning a constant cannot pass.`
- **source:** [`docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md`](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md)

### an-aggregate-that-is-the-work-done-cannot-be-capped
_When a collection's aggregate IS the work performed, cap it and you cap the project — classify it `maintained_reference` and change only the aggregate half_

- **answers:** how do I bound a collection whose size grows with the amount of work done | when should a collection be maintained_reference instead of partitioned_canonical | why is docs/tasks/ not bounded by a file count | can I archive closed task trees to shrink docs/tasks/ | what does the archive_terminal class require of its candidates | what happens to per-part limits when a surface changes lifecycle class | how do I reclassify a surface without silently deleting its checks | why did --partitions start selecting maintained_reference records | what is exact per-change authority and what makes it real | why does a commit subject like FOO.0 resolve against nothing | what is the pinned grandfathered authority residue | how do I hold a historical fact that cannot be repaired | why does .githooks/commit-msg accept an id docs/TASK_TREE.md forbids | how do I choose between an archive transition, a reclassification and an exemption
- **date:** 2026-08-13 · **status:** accepted
- **evidence:** `docs/live-doc-registry.json (the `docs/tasks/` record's `reclassification` block, and `class_limits.maintained_reference.authority_grandfathered`); scripts/live_doc_inventory.py `partitions_report()` / `authority_report()` / `debt_dimension()` / `era_unresolvable()` / `index_shape()`; scripts/task_collection_seal_probe.py --seal-set terminal (the departure cost); scripts/control_partition_declarations.sh (23 rows, K2-K5 and R the new ones); scripts/control_authority_declarations.sh (23 rows, G2-G9 the new ones); scripts/control_task_collection_seal_probe.py row L4; docs/tasks/WORK-UNIT-ID-DOMAIN-GAP.md; LIVE_DOCUMENT_SIZE_CONTAINMENT.md *Core invariant* and *Derive pressure limits from the retained surface*; docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md; docs/decisions/0059-a-projection-that-must-outlive-its-source.md`
- **reverify:** `python3 scripts/live_doc_inventory.py --partitions && python3 scripts/live_doc_inventory.py --authority && python3 scripts/live_doc_inventory.py --debt   # all three green, docs/tasks/ reported by --authority (hops 1, depth 2, 89 entries, residue 0, 13 pinned, per-part `derived`) and its .5b per-part debt still measured by --debt at baseline 571398 / drift 0. Then prove the reclassification did not delete a mechanism: bash scripts/control_partition_declarations.sh   # 23 rows, R starves BOTH selected classes so the count floor can still fire.`
- **source:** [`docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md`](docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md)

### an-anti-vacuity-floor-must-be-scoped-to-its-construct
_An anti-vacuity floor scoped to the **section** rather than to the **construct** starts crying wolf the moment the protocol writes required prose into that section — and the obvious repair trades the cry-wolf for a **miss**_

- **answers:** my probe suddenly exits 1 on correct input | why does my table parser report prose as unparsed rows | how do I scope an anti-vacuity floor | my extractor treats a whole markdown section as one table | how do I narrow a floor without losing its coverage | a gate started failing after I added an explanatory note | why did adding a note under a heading break the parser | should I edit the document to satisfy the checker | where does a markdown table actually end for an extractor | how do I prove a parser repair changed no measurement
- **date:** 2026-08-12 · **status:** current
- **evidence:** `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.10b` (the commit that wrote the note — a required step-5 product of the doctrine's atomic-partition protocol) and `.10c1` (the repair); scripts/task_tree_index_recoverability_probe.py `parse_rows` (the three regions — before / inside / after); scripts/control_task_tree_index_probe.py (14 constructed-fixture rows, each declaring the repaired AND the pinned-baseline behaviour; the pin is `.10c1a`'s repair — see the card body); LIVE_DOCUMENT_SIZE_CONTAINMENT.md "Atomic partition, rollover, and archive protocol" step 5 (*update the bounded current view*), which is what made the collision inevitable rather than unlucky`
- **reverify:** `python3 scripts/control_task_tree_index_probe.py   # 14 rows, 0 failed. Row B is the cry-wolf (baseline FIRES on prose above the table, repaired silent); row E is the miss the cheap repair would have left (baseline SILENTLY absorbs an orphan row as a real data row); rows M and N are the invariance legs — parse_rows' full per-row product is byte-identical across the repair at two revisions, so the floor moved and no measured figure did.`
- **source:** [`docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md`](docs/knowledge/an-anti-vacuity-floor-must-be-scoped-to-its-construct.md)

### an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking
_A **per-axis** monotonic-baseline clause fires on a genuine improvement, because a reduction that collapses a surface's **density** shrinks bytes and *grows* lines — and the right response is to move the document, never the clause_

- **answers:** why did --debt fail after I made the file smaller | my atomic content reduction raised the line count | can a debt baseline increase on one axis and fall on another | what does a per-axis monotonicity check miss | should I reflow a document to satisfy a size clause | why does splitting one huge line make a surface look worse | how do I land a size repair without raising a pinned baseline | is a line count a safe axis to pin a baseline on
- **date:** 2026-08-12 · **status:** current
- **evidence:** `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.10c2` (the measured instance — 152,682 → 20,059 B while lines went 343 → 352) and `.10b` (the pin the clause compares against); scripts/live_doc_inventory.py `--debt` (the clause, applied per axis over `baseline`); LIVE_DOCUMENT_SIZE_CONTAINMENT.md "Derive pressure limits from the retained surface" (*"Its baseline cannot increase across revisions, but an atomic content reduction may lower it"* — written of the baseline as a whole, implemented per axis); docs/live-doc-registry.json `task-tree-index` `transaction_quantum.derivation`, which already declared this surface's line axis meaningless before the clause fired on it`
- **reverify:** `python3 scripts/live_doc_inventory.py --debt   # exit 0, docs/TASK_TREE.md drift 0. Then re-read the registry's transition_debt.baseline: 343 lines / 20,059 bytes. The pre-repair pin was 343 / 152,682 — the byte axis fell 86.9 % while the line axis had to be held at its old value by construction, which is the whole content of this card.`
- **source:** [`docs/knowledge/an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking.md`](docs/knowledge/an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking.md)

### an-exact-token-residue-cannot-see-its-own-prefix
_A word-residue probe matches **whole tokens**, so a name that is a **prefix** of a longer name in the corpus reports as existing nowhere — every residue figure is an **upper bound**, and the survivors must be hand-checked before one is called unique_

- **answers:** my residue probe says this identifier exists nowhere else, is that true | why does a live knob name show up as unique content | is a low residue percentage safe to delete on | how do I check a word-residue measurement before acting on it | why is 0.1 % residue still an over-count | what does an exact-token word set miss | how should I read the anatomy of a duplicate proof
- **date:** 2026-08-11 · **status:** current
- **evidence:** `scripts/task_tree_index_recoverability_probe.py (the probe, and its `anatomy()` bucketing); scripts/changes_recoverability_probe.py (the sibling that shares the `words()` normalizer, so the property is shared too); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.10a` (the instance — `width_parameterization` reported as present nowhere while `width_parameterization_prob` sits in six live documents); LIVE_DOCUMENT_SIZE_CONTAINMENT.md ("choose the storage topology from the information role", rule 5 — the clause whose operation depends on this measurement)`
- **reverify:** `python3 -c \"import sys; sys.path.insert(0,'scripts'); from changes_recoverability_probe import words; t=open('CODEBASE_ANALYSIS.md',encoding='utf-8').read(); print([w for w in words(t) if 'width_param' in w])\"   # prints ['width_parameterization_prob'] and NOT 'width_parameterization' — the corpus holds the longer token only, so the shorter one subtracts to residue. Then: git grep -c width_parameterization -- CODEBASE_ANALYSIS.md   # the substring is plainly there.`
- **source:** [`docs/knowledge/an-exact-token-residue-cannot-see-its-own-prefix.md`](docs/knowledge/an-exact-token-residue-cannot-see-its-own-prefix.md)

### an-operation-that-has-never-had-a-subject-is-not-a-bound
_An operation named as a collection's member bound is a bound only if it has a subject that can move — so test the named candidate before ranking the alternatives, and split on the divergence the test finds rather than on the size of the leaf_

- **answers:** why can docs/decisions, docs/knowledge and docs/evidence not have a file-count limit | how do I tell whether an archive transition would actually bound a collection | when is an unmet limit's named operation not worth building | what is the difference between an empty retirement class and an unrepresentable one | how do I decide whether to split a task leaf into per-subject children | why does archiving a superseded decision record not reduce anything | what blocks archiving an evidence digest
- **date:** 2026-08-14 · **status:** accepted
- **evidence:** `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.19` (the acceptance this settles, in the sealed predecessor); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md `-2.4` (the adopted leaf that executed it) and `-2.4a`/`-2.4b`/`-2.4c` (the split); docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md §(a) and §(c) (the precondition test and the checker-mode-migration trap); docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md §(a) (bound the candidate before ranking the alternatives); scripts/collection_bound_operation_probe.py (the three legs and its control — 13 rows as written, 15 since the 2026-08-14 amendment); scripts/check_evidence_citations.sh `GRANDFATHERED_COUNT` (the pinned bucket that blocks the third collection's removal); docs/live-doc-registry.json → the `limits.file_count.status` records the probe selects on (three `unmet` as written; four `unmet`-or-`inapplicable` since the amendment)`
- **reverify:** `python3 scripts/collection_bound_operation_probe.py   # READ THE 2026-08-14 AMENDMENT BELOW FIRST: `-2.4a` widened the universe from 3 to 4, so expect FOUR collections selected FROM THE REGISTRY — docs/tasks/ joins on the same predicate once its ruling is represented as `inapplicable`. Expect SUBJECT 72 of 91 / 0 of 68 / 0 of 92 / UNREPRESENTABLE, REMOVAL 0 for ALL FOUR over all history, PRECONDITION ~1078 refs from ~304 files, ~418 from ~135, ~495 from ~183 and 15 from 11. THE CITATION COUNTS DRIFT UPWARD BY CONSTRUCTION AND THE APPROXIMATION IS DELIBERATE (the observer effect 0055/0056 and TOOLBOX.md section 10 require stating in advance): every commit that discusses a member cites it, and this record's own amendment moved two of them by one the day it landed. READ THE STABLE CLAIMS, which are the ones this record rests on and which no ordinary commit can move: REMOVAL is 0 everywhere, docs/tasks/'s subject is NON-empty while docs/decisions/'s is 0, docs/evidence/'s is UNREPRESENTABLE, and every collection is cited from Tier-1 mandatory reads and registered doctrine checks. The reading this record was written from was 3 collections, SUBJECT 0 of 67 / 0 of 92 / UNREPRESENTABLE, PRECONDITION 414 from 135 and 493 from 181; those figures are HISTORY. This record is FALSIFIED the day any REMOVAL leg reads nonzero — that is the event that would make the named operation real. Then: python3 scripts/collection_bound_operation_probe.py --self-test   # expect 15/15 since the amendment (13/13 as first written), and read S7 FIRST: it holds two collections with OPPOSITE subject verdicts in one run — docs/tasks/ 72 retired, docs/decisions/ 0 — which a leg returning a constant passes neither half of, and which the synthetic S1/S2 sweep can only approximate. Then S1 and S2 together rather than either alone: S1 sweeps the live value and every card carrying a state must flip, S2 leaves it and none may. S8 holds the widened universe open, so executing a ruling can never again shrink this record's own falsifier.`
- **source:** [`docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md`](docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md)

### api-first-everything-mcp-accessible
_API-first mandate — every meaningful ANVIL feature must be MCP-accessible, controllable, steerable, and queryable; deep semantic introspection is first-class_

- **answers:** must every ANVIL feature be exposed over MCP | is ANVIL fully automatable via API | what is the API-first mandate | what is the API-completeness gate for a new lane | do new knobs have to be settable via the MCP/config API | do new actions have to be invocable via an MCP tool | does every queryable fact have to be exposed via introspect or analyze | is deep semantic introspection first-class in ANVIL | can a feature ship CLI-only without an API | what cross-cutting acceptance criterion do the usability lanes share | is the human CLI a shim over the same API
- **date:** 2026-06-17 · **status:** accepted
- **evidence:** `docs/decisions/0017-api-first-everything-mcp-accessible.md; docs/decisions/0004-agent-introspection-mcp-lane.md; docs/decisions/0005-agent-mcp-expansion-surface.md; docs/decisions/0011-semantic-introspection-derived-query-surface.md; docs/AGENT_INTROSPECTION_SCHEMA.md; src/mcp/mod.rs; src/introspect/mod.rs; book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md; docs/tasks/AGENT-MCP-EXPANSION.md`
- **source:** [`docs/decisions/0017-api-first-everything-mcp-accessible.md`](docs/decisions/0017-api-first-everything-mcp-accessible.md)

### api-reference
_Where ANVIL's agent/automation API is documented — the mdBook API Reference_

- **answers:** where is ANVIL's API documented | is there an API reference for anvil | how do I call the anvil-mcp tools | what tools does the anvil MCP server expose | what are the anvil-mcp JSON-RPC methods | what JSON-RPC error codes does anvil-mcp return | what is the difference between a protocol error and an isError tool result | what anvil:// resource URIs are there | what MCP prompts does anvil expose | what is the anvil introspection schema_version | what is the anvil-mcp protocolVersion | how do I read the anvil API contract
- **date:** 2026-06-17 · **status:** current
- **evidence:** `book/src/api-reference.md (Overview & Protocol — JSON-RPC envelope, transports, lifecycle methods, error model, versioning); book/src/api-tools.md (the callable tools with input schemas + examples); book/src/api-resources-prompts.md (resources + the workflow prompts); book/src/api-introspection.md (the --introspect document envelope + the analyze query result schemas + the schema_version contract); book/src/agent-mcp.md (the narrative tutorial that links the reference); src/mcp/mod.rs (the source of truth: tools_list / resources_list / prompts / dispatch / error codes); docs/AGENT_INTROSPECTION_SCHEMA.md (the field-by-field wire contract); docs/decisions/0017-api-first-everything-mcp-accessible.md`
- **reverify:** `'mdbook build book   (the API Reference pages build clean; their schemas are derived verbatim from src/mcp/mod.rs tools_list / resources_list / prompts and docs/AGENT_INTROSPECTION_SCHEMA.md)'`
- **source:** [`docs/knowledge/api-reference.md`](docs/knowledge/api-reference.md)

### baseline-from-git-show-not-the-worktree
_Baseline a metric from `git show HEAD:<file>`, never from the worktree you have already edited — and never run `git checkout -- <file>` during a sweep, which silently discards unrelated edits to that file_

- **answers:** how do I measure a file's size before my own changes | why was my recorded baseline wrong by a few lines | is it safe to git checkout a file during a negative-control sweep | how do I revert one experimental edit without losing others | why did a commit message claim something that was not in the diff
- **date:** 2026-07-30 · **status:** current
- **evidence:** `docs/tasks/README-POLICY-ADOPTION.md (the tree first registered `1773 lines / 122,920 B`, measured after a 2-line edit; true HEAD was `1771 / 122,767`); docs/tasks/EVIDENCE-BANK-DURABILITY.md (the discarded README citation)`
- **reverify:** `git show HEAD:README.md | wc -lc`
- **source:** [`docs/knowledge/baseline-from-git-show-not-the-worktree.md`](docs/knowledge/baseline-from-git-show-not-the-worktree.md)

### bisimulation-flop-merge
_Opt-in bounded bisimulation merges mutually-recursive flops (default-off)_

- **answers:** can ANVIL merge mutually-recursive registers | does ANVIL merge swapped-feedback flops | what does bisimulation_flop_merge do | how does ANVIL merge sequentially equivalent flops beyond exact self-hold | is the bisimulation flop merge on by default | what is merge_bisimilar_flops | why are resetless flops excluded from bisimulation merge | what metric counts bisimulation flop merges | how is the bisimulation flop merge proven sound and downstream-clean | what is the bisimulation flop merge bucket cap
- **date:** 2026-06-15 · **status:** current
- **evidence:** `src/ir/compact.rs (merge_bisimilar_flops, finalize_flop_merge, canonical_flop_endpoint); book/src/factorization.md; book/src/knobs.md; DEVELOPMENT_NOTES.md; docs/decisions/0007-identity-deepening-first-extension.md`
- **reverify:** `mkdir -p .cache/anvil-sandbox && ANVIL_DUMP_BISIM_SV=1 cargo test --lib merge_bisimilar_flops_merges_mutual_swap_registers -- --nocapture (the test prints the path it wrote, under .cache/anvil-sandbox/ per VOLUME-DATA-LOCALITY.2 — no longer /tmp), then lint that anvil-bisim-merged.sv with verilator --lint-only -Wall -Wno-DECLFILENAME + yosys (both modes) + iverilog -g2012. Verified 2026-07-29: all three clean. -Wno-DECLFILENAME is REQUIRED and is not a defect — the dump uses a fixed filename that cannot match the generated module name, so bare -Wall always reports DECLFILENAME and exits nonzero.`
- **source:** [`docs/knowledge/bisimulation-flop-merge.md`](docs/knowledge/bisimulation-flop-merge.md)

### book-links-to-the-file-it-stopped-duplicating
_When the book **stops duplicating** a repo file, it links to it with an **absolute GitHub URL** — a narrow supersession of `0046` candidate **B**, admitted only where the link is the *sole route* to content deliberately removed; `0046` form **A** still governs every incidental reference, and `{{#include}}` stays rejected_

- **answers:** may a book chapter link to a repo file with an absolute GitHub URL | how should the book reference content it used to duplicate | is decision 0046 still in force | why not use mdbook include to pull a repo file into the book | what happens to a relative ../../X.md link in an mdBook chapter | do book links work when browsing the rendered book locally | why is the book built host-agnostic and does an absolute URL contradict that | should a book link pin main or a commit SHA | what is the offline cost of linking the book to GitHub | when may an accepted decision record be superseded
- **date:** 2026-08-02 · **status:** accepted
- **evidence:** `docs/tasks/BOOK-PARAGRAPH-BLOBS.md (`.1`'s census and the CONFLICT block; `.3`'s scope); docs/decisions/0046-book-never-links-outside-book-src.md (candidates A–D and their measured failure modes); book/book.toml:14-15 (`git-repository-url = ""`, `edit-url-template = ""`); scripts/check_book_link_targets.sh:149 (absolute schemes are skipped, hence ungated)`
- **reverify:** `grep -c 'github.com/rdje/anvil/blob/main' book/src/*.md   # the admitted sites; each must be a sole-route link, not an incidental reference. Relative escapes must stay at zero: grep -rhoE '\\]\\((\\.\\./)+[^)]*\\.md' book/src/*.md | wc -l`
- **source:** [`docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md`](docs/decisions/0048-book-links-to-the-file-it-stopped-duplicating.md)

### book-never-links-outside-book-src
_A book chapter **names** a repo-root file in backticks; it never **links** to one — mdBook's `.md`→`.html` rewrite makes any such link dead in the rendered book, and the convention already held at **31 of 32** sites before it was written down_

- **answers:** how should a book chapter reference USER_GUIDE.md or another repo-root file | can I link from an mdBook chapter to a file outside book/src | why is a markdown link to ../../USER_GUIDE.md forbidden in the book | should the book link to GitHub with an absolute URL | should USER_GUIDE.md be included into the book as a chapter | how do I point at a section of a repo-root doc from the book | what is the checkable rule for book link integrity | why not use mdbook include to pull in a repo-root file
- **date:** 2026-08-01 · **status:** accepted
- **evidence:** `docs/tasks/BOOK-LINK-INTEGRITY.md (`.1`'s two-derivation measurement — the sole offender; `.2`'s convention census); book/book.toml (`git-repository-url = ""` — the book is deliberately built host-agnostic); book/src/recipes.md:653 (the sibling site in the same chapter already using the chosen form); docs/decisions/0033-shadow-enumeration-classification.md (the rule disqualifying candidate C)`
- **reverify:** `grep -rnE '\\]\\([^)]*\\.\\./[^)]*\\.md' book/src/*.md   -> expect 0 matches; the convention census is `grep -roE '(USER_GUIDE|README|ROADMAP|CHANGES|TOOLBOX|DEVELOPMENT_NOTES|CODEBASE_ANALYSIS|MEMORY|COMMIT)\\.md' book/src/*.md | wc -l``
- **source:** [`docs/decisions/0046-book-never-links-outside-book-src.md`](docs/decisions/0046-book-never-links-outside-book-src.md)

### bootstrap-read-is-scoped-to-the-work
_The session-bootstrap read is **scoped to the change in hand**, not to a corpus — a fixed tier invariant of the work (measured 114,689 B, 2.7 % of a context window, budgeted to 256 KiB), a subject tier derived per leaf, and a queried tier that is never loaded; `MEMORY_ARCHITECTURE.md` §5 owns the shape and `SESSION_BOOTSTRAP.md` only binds it to filenames_

- **answers:** what must a fresh session read before it starts working | do I have to read every live doc in full at session start | how much of the repo should I read before making a change | why is the session bootstrap read tiered | do I need to read CHANGES.md or DEVELOPMENT_NOTES.md at bootstrap | do I need to read the whole mdBook at session start | do I have to walk every rust file under src before changing code | is CODEBASE_ANALYSIS.md a substitute for reading the source | what is the working read budget for a session | why do the harness bootstrap pointers and SESSION_BOOTSTRAP.md name different files | how does SESSION_BOOTSTRAP.md relate to MEMORY_ARCHITECTURE.md section 5 | the bootstrap read is bigger than my context window, what do I do
- **date:** 2026-08-07 · **status:** accepted
- **evidence:** `docs/tasks/BOOTSTRAP-READ-CONTRACT.md (`.0`'s 12.7 MB / 3.0x measurement and the owner directive recorded verbatim; `.1`'s tier-by-tier loss measurements); MEMORY_ARCHITECTURE.md §5 (the read path this binds to filenames) and §3 (layer D is queried, not loaded); .claude/settings.json (the `PostCompact` hook that re-injects SESSION_BOOTSTRAP.md verbatim, making the fixed tier a per-compaction cost); docs/decisions/0042-task-tree-index-is-a-mixed-surface.md (416 of 508 leaves re-stated in the index); docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md (9 of 13 CODEBASE_ANALYSIS.md per-file claims stale); docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md (the B1/B2/A surface classification and the derived-not-fitted cap method)`
- **reverify:** `python3 -c \"import os,glob;b=os.path.getsize;W=4*1024*1024;F=['README.md','MEMORY.md','MEMORY_ARCHITECTURE.md','DOCTRINE_ENFORCEMENT.md','TOOLBOX.md','COMMIT.md','SESSION_BOOTSTRAP.md'];f=sum(map(b,F));L=['README.md','ROADMAP.md','MEMORY.md','CHANGES.md','DEVELOPMENT_NOTES.md','CODEBASE_ANALYSIS.md','USER_GUIDE.md','COMMIT.md','docs/TASK_TREE.md'];l=sum(map(b,L))+sum(map(b,glob.glob('book/src/*.md')));print('fixed tier',f,'B =',round(100*f/W,2),'pct of window,',round(100*f/262144,1),'pct of the 262144 B budget; replaced section-1 mandate',l,'B =',round(l/W,2),'x window')\"   # expect ~120,178 B / 45.8 pct of budget AT THIS COMMIT and rising slowly; the budget was derived from the 114,689 B measured one commit earlier, at 13c9cdf. The replaced mandate exceeds a whole window on its own.`
- **source:** [`docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md`](docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md)

### bounded-semantic-module-identity
_Bounded pure-combinational module semantic identity can merge_

- **answers:** can ANVIL merge semantically equivalent modules | what does hierarchy_semantic_module_dedup do | why does semantic module dedup require matching port ids | does ANVIL merge stateful modules by semantic equivalence
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/ir/dedup.rs; src/metrics.rs; book/src/hierarchy.md; book/src/knobs.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/bounded-semantic-module-identity.md`](docs/knowledge/bounded-semantic-module-identity.md)

### bug-hunt-cli
_How to run ANVIL's turnkey bug-hunt — the `anvil hunt` CLI + the MCP `hunt` tool_

- **answers:** how do I run anvil hunt from the command line | how do I fuzz a downstream tool with the anvil CLI | what does anvil hunt print | what flags does anvil hunt take | how do I get a reproducer bundle from anvil hunt | how do I make anvil hunt write reproducer bundles to a directory | how do I drive the bug-hunt loop without writing my own script | how do I run a downstream-tool bug hunt over MCP vs the CLI | what does a clean anvil hunt sweep look like | how do I confirm the anvil hunt loop works end to end
- **date:** 2026-06-17 · **status:** current
- **evidence:** `src/main.rs (the `hunt` subcommand — `Commands::Hunt(HuntCommand)`, `run_hunt_command`, `build_hunt_request`); src/mcp/mod.rs (the controlled `hunt` MCP tool — `run_hunt`, `cache_hunt_failures`); src/hunt/mod.rs (`hunt::run` — the shared loop both shim over); tests/hunt_e2e.rs (the real-tool e2e gate); USER_GUIDE.md ("`anvil hunt` (turnkey CLI bug-hunt)"); book/src/agent-mcp.md ("The bug-hunting loop, end to end" → "One command: the `hunt` loop"); docs/decisions/0018-bug-hunt-orchestration-loop.md`
- **reverify:** `'cargo test --test hunt_e2e -- --ignored   (tool-gated: with Verilator on $PATH, asserts a clean real-tool sweep + a byte-identical reproducer recipe; tool-less ⇒ skips green)'`
- **source:** [`docs/knowledge/bug-hunt-cli.md`](docs/knowledge/bug-hunt-cli.md)

### bug-hunt-orchestration-loop
_ANVIL's turnkey downstream bug-hunt loop is a thin, MCP-driveable orchestrator (fuzz → detect → minimize → reproducer bundle) composing the existing validate/minimize/diff-sim/introspect surfaces_

- **answers:** how do I run a turnkey downstream bug hunt with ANVIL | does ANVIL have a fuzz minimize reproducer loop | what is the anvil hunt command | is there an MCP hunt tool | what is the reproducer bundle format | how does the bug-hunt loop compose validate and minimize | can an agent drive the whole bug-hunt loop over MCP | what counts as a downstream-tool bug finding in ANVIL | does the hunt detect warnings and rejects and cross-sim mismatches | where do hunt reproducer bundles get written | is the anvil hunt CLI a shim over the MCP hunt tool | how is the bug-hunt loop sandboxed and reproducible
- **date:** 2026-06-17 · **status:** accepted
- **evidence:** `docs/tasks/BUG-HUNT-ORCHESTRATION.md (the owning tree; this is its .1 design leaf); docs/decisions/0017-api-first-everything-mcp-accessible.md (the API-completeness gate this loop must satisfy); docs/decisions/0004-agent-introspection-mcp-lane.md (the MCP lane + SCHEMA-DERIVED / no-shadow-simulator ceiling + the sandbox/allow-list/RAM-guard/audit discipline the controlled tools already enforce); docs/decisions/0011-semantic-introspection-derived-query-surface.md (the derived-query surface the hunt results project through); src/downstream/mod.rs (the EXISTING library functions this composes — validate(seed,cfg,&ValidateOptions)->ValidateReport, minimize(seed,cfg,&MinimizeOptions)->MinimizeReport, ToolInvocation, AcceptanceTool allow-list, first_tool_warning folding warning into success=false); src/diff_sim/mod.rs (the cross-sim primitives baked_input_vectors/emit_testbench/is_sequential — the run+compare currently lives in src/bin/tool_matrix.rs and is extracted-then-reused, the DIFFERENTIAL-SIMULATION.3b.1 precedent); src/mcp/mod.rs (the dispatcher + run_validate/run_minimize + the anvil://audit/log surface the hunt tool extends); src/introspect/mod.rs (content_run_id FNV-1a content addressing + IntrospectionDocument the bundle carries); book/src/agent-mcp.md ("The bug-hunting loop, end to end" — the manual loop this lane makes turnkey)`
- **source:** [`docs/decisions/0018-bug-hunt-orchestration-loop.md`](docs/decisions/0018-bug-hunt-orchestration-loop.md)

### capability-breadth-unique-priority-case-qualifiers
_The next CAPABILITY-BREADTH-EXPANSION construct is a default-off `unique` / `priority` **case-qualifier** projection of `CaseMux` and `CasezMux` — registered as a THIRD strand `.3` beside the deferred `.1` up-opt strand, not as a reframing of it_

- **answers:** can ANVIL emit a unique case or a priority case | what does unique_case_prob do | what does priority_case_prob do | is a unique case qualifier valid by construction in ANVIL | are ANVIL's emitted case and casez blocks full and parallel | does every anvil case block have a default arm | can two casez arms overlap in anvil output | why is unique casez safe in ANVIL | what is the third CAPABILITY-BREADTH-EXPANSION strand | why was CAPABILITY-BREADTH-EXPANSION.1 not reframed to synthesizable breadth | is the version-distinctive up-opt seam exhausted | does iverilog support unique case | what does vvp.tgt sorry Case unique/unique0 qualities are ignored mean | how do I prove a full/parallel case claim over a real corpus | which qualifier is safe on a casez
- **date:** 2026-08-01 · **status:** accepted
- **evidence:** `>`
- **reverify:** `sed -n '797,806p' src/emit/sv.rs   # the `default:` arm is written unconditionally for every non-projected CaseMux/CasezMux => FULL; then: grep -n 'wildcard_bits = 1' -A 6 src/gen/cone/motifs.rs and grep -rn 'build_casez_patterns' src/ --include='*.rs'   # the SOLE casez pattern source, giving arm i the care-value i with one don't-care LSB => PARALLEL. These two reads re-establish the by-construction claim from tracked source alone. The corpus/runtime numbers below came from a scratch checker under .cache/ (untracked by design, 0031/0043); its DURABLE replacement is the in-crate #[test] required by `.4`'s acceptance, not a tracked shell script.`
- **source:** [`docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md`](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md)

### case-mux-if-emit
_How ANVIL emits a procedural `if`/`else if` priority chain — the `case_mux_if_emit_prob` projection of a dynamic-selector `CaseMux`_

- **answers:** how do I make ANVIL emit a procedural if/else if priority chain | how do I turn on case_mux_if_emit_prob | how do I get ANVIL to emit an always_comb if else if chain instead of a case | how do I render a CaseMux as an if/else if priority chain instead of a parallel case | can ANVIL emit an N-way mux as an if else if chain | which gates become a procedural if/else if priority chain | how is the if/else if priority chain different from the case render or the 2:1 mux if/else | what is the eighth structured emission surface | what is num_emitted_case_mux_if_chains | what does tool_matrix --case-mux-if-gate prove | how is the case-mux-if emit surface proven downstream-clean | where is if/else if priority-chain emission implemented | does if/else if priority-chain emission change the emitted RTL behaviour | why is the case-mux-if gate metric-keyed instead of text-keyed | why does the case-mux-if gate bias case_mux_prob and zero comb_mux_prob | why is there no __cv passthrough for the CaseMux priority chain
- **date:** 2026-06-23 · **status:** current
- **evidence:** `src/ir/case_mux_if_emit.rs (annotate_case_mux_if_gates — the dynamic-selector GateOp::CaseMux candidate predicate excluding constant selectors + CasezMux + all seven sibling marks, run last; gate_qualifies; collect-then-roll one gen_bool per candidate); src/config.rs (case_mux_if_emit_prob + the --case-mux-if-emit-prob CLI flag); src/main.rs (the flag overlay); src/gen/mod.rs (generate_module + generate_design rolls, run after mux_if); src/ir/types.rs (Module.case_mux_if_gates: BTreeSet<NodeId>); src/emit/sv.rs (the structured-case always_comb loop — the GateOp::CaseMux arm branches case…endcase → if…else if over the same operand refs + W'h0 default, no __cv passthrough); src/metrics.rs (num_emitted_case_mux_if_chains = m.case_mux_if_gates.len()); src/introspect/mod.rs (SCHEMA_VERSION 1.16); src/bin/tool_matrix.rs (--case-mux-if-gate, ScenarioSet::CaseMuxIfSweep, case_mux_if_focus_config, ModuleReport.emitted_case_mux_if = num_emitted_case_mux_if_chains > 0 [metric-keyed], saw_case_mux_if_emit); book/src/structured-emission.md; docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md; anvil-case-mux-if-gate-r1/tool_matrix_report.json (12/12 modules emit a chain / 83 chains)`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && cargo run --quiet -- --seed 1 --dump-config > .cache/anvil-sandbox/c.json && python3 -c "import json;c=json.load(open(\".cache/anvil-sandbox/c.json\"));c.update({\"case_mux_if_emit_prob\":1.0,\"flop_prob\":0.0,\"constant_prob\":0.0,\"comb_mux_prob\":0.0,\"case_mux_prob\":1.0,\"casez_mux_prob\":0.0,\"min_inputs\":3,\"max_inputs\":3,\"min_outputs\":1,\"max_outputs\":1,\"min_width\":4,\"max_width\":4,\"max_depth\":1,\"min_mux_arms\":2,\"max_mux_arms\":2});json.dump(c,open(\".cache/anvil-sandbox/cmi.json\",\"w\"))" && cargo run --quiet -- --seed 1 --config .cache/anvil-sandbox/cmi.json | tee .cache/anvil-sandbox/cmi.sv | grep -c "else if (" && iverilog -g2012 -o .cache/anvil-sandbox/cmi.vvp .cache/anvil-sandbox/cmi.sv && echo CLEAN'`
- **source:** [`docs/knowledge/case-mux-if-emit.md`](docs/knowledge/case-mux-if-emit.md)

### case-qualifiers-unique-priority
_How ANVIL emits `unique` / `priority` case qualifiers — a decoration, not a tenth emit-projection_

- **answers:** how do I make ANVIL emit a unique case statement | how do I make ANVIL emit a priority case statement | how do I turn on unique_case_prob | how do I turn on priority_case_prob | which knob adds the unique keyword to a case statement | is the case qualifier one of the structured emission surfaces | why is unique_case_prob not in the emission steering category | what is num_emitted_unique_cases | what is num_emitted_priority_cases | what does the case-qualifier-gate prove | why does the case-qualifier gate skip Icarus for unique | what does vvp.tgt sorry: Case unique/unique0 qualities are ignored mean | is it safe for ANVIL to emit a unique case | how does ANVIL know the case statement is full and parallel | why does ANVIL always emit a default arm
- **date:** 2026-08-01 · **status:** current
- **evidence:** `src/ir/case_qualifier.rs (CaseQualifier + gate_qualifies + annotate_case_qualifiers + the FULL/PARALLEL property test and its firing negative controls); src/ir/types.rs (Module.case_qualifiers); src/emit/sv.rs (the qualifier prefix on the two UNPROJECTED case/casez branches); src/config.rs (unique_case_prob / priority_case_prob + the "case_qualifier" knob_group arm); src/ir/knob_id.rs (the `qualifiers` steering category); src/metrics.rs (num_emitted_unique_cases / num_emitted_priority_cases); src/bin/tool_matrix.rs (ScenarioSet::CaseQualifierSweep, --case-qualifier-gate, scenario_emits_unique_case_qualifier); docs/evidence/anvil-case-qualifier-gate-r1.md; docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md; book/src/structured-emission.md "A different kind of thing: case qualifiers`
- **reverify:** `'cargo run --quiet --release -- --seed 7 --flop-prob 0.0 --comb-mux-prob 0.0 --case-mux-prob 0.5 --casez-mux-prob 0.5 --unique-case-prob 1.0 | grep -c "unique case\|unique casez"'`
- **source:** [`docs/knowledge/case-qualifiers-unique-priority.md`](docs/knowledge/case-qualifiers-unique-priority.md)

### casez-mux-if-emit
_How ANVIL emits a procedural masked `if`/`else if` priority chain — the `casez_mux_if_emit_prob` projection of a dynamic-selector `CasezMux`_

- **answers:** how do I make ANVIL emit a masked if/else if priority chain | how do I turn on casez_mux_if_emit_prob | how do I get ANVIL to emit an always_comb masked if else if chain instead of a casez | how do I render a CasezMux as a masked if/else if priority chain instead of a parallel casez | can ANVIL emit a wildcard casez as an if else if chain with a mask | which gates become a masked procedural if/else if priority chain | how is the masked if/else if chain different from the casez render or the bare-equality case-mux chain | what is the ninth structured emission surface | what is num_emitted_casez_mux_if_chains | what does tool_matrix --casez-mux-if-gate prove | how is the casez-mux-if emit surface proven downstream-clean | where is masked if/else if priority-chain emission implemented | does masked if/else if priority-chain emission change the emitted RTL behaviour | why is the casez-mux-if gate metric-keyed instead of text-keyed | why does the casez-mux-if gate bias casez_mux_prob and zero both comb_mux_prob and case_mux_prob | why does ANVIL ship the masked-AND form instead of sel ==? pattern | what is the care_mask / value_masked idiom in the casez chain
- **date:** 2026-06-23 · **status:** current
- **evidence:** `src/ir/casez_mux_if_emit.rs (annotate_casez_mux_if_gates — the dynamic-selector GateOp::CasezMux candidate predicate excluding constant selectors + CaseMux + all eight sibling marks, run last; gate_qualifies = non-Constant selector + operands.len() >= 4; collect-then-roll one gen_bool per candidate; skips param_env modules); src/config.rs (casez_mux_if_emit_prob + the --casez-mux-if-emit-prob CLI flag, validated 0.0..=1.0); src/main.rs (the flag overlay); src/gen/mod.rs (generate_module + generate_design rolls, run after case_mux_if); src/ir/types.rs (Module.casez_mux_if_gates: BTreeSet<NodeId>); src/emit/sv.rs (the structured-case always_comb loop — the GateOp::CasezMux arm branches casez…endcase → masked if…else if, per arm care_mask = ~wildcard_mask & sel_mask + value_masked = pattern & care_mask via the existing constant_value/bitmask helpers, (sel & SW'h{care}) == SW'h{val}, no __cv passthrough); src/metrics.rs (num_emitted_casez_mux_if_chains = m.casez_mux_if_gates.len()); src/introspect/mod.rs (SCHEMA_VERSION 1.17); src/bin/tool_matrix.rs (--casez-mux-if-gate, ScenarioSet::CasezMuxIfSweep, casez_mux_if_focus_config, ModuleReport.emitted_casez_mux_if = num_emitted_casez_mux_if_chains > 0 [metric-keyed], saw_casez_mux_if_emit); book/src/structured-emission.md; docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md; anvil-casez-mux-if-gate-r1/tool_matrix_report.json (12/12 modules emit a chain / 108 chains)`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && cargo run --quiet -- --seed 1 --dump-config > .cache/anvil-sandbox/cz.json && python3 -c "import json;c=json.load(open(\".cache/anvil-sandbox/cz.json\"));c.update({\"casez_mux_if_emit_prob\":1.0,\"flop_prob\":0.0,\"constant_prob\":0.0,\"comb_mux_prob\":0.0,\"case_mux_prob\":0.0,\"casez_mux_prob\":1.0,\"min_inputs\":3,\"max_inputs\":3,\"min_outputs\":1,\"max_outputs\":1,\"min_width\":4,\"max_width\":4,\"max_depth\":1,\"min_mux_arms\":2,\"max_mux_arms\":2});json.dump(c,open(\".cache/anvil-sandbox/czi.json\",\"w\"))" && cargo run --quiet -- --seed 1 --config .cache/anvil-sandbox/czi.json | tee .cache/anvil-sandbox/czi.sv | grep -c "else if ((" && iverilog -g2012 -o .cache/anvil-sandbox/czi.vvp .cache/anvil-sandbox/czi.sv && echo CLEAN'`
- **source:** [`docs/knowledge/casez-mux-if-emit.md`](docs/knowledge/casez-mux-if-emit.md)

### changes-entry-placement-authoring-path-check
_Entry placement DOES warrant a mechanism, and it must key on the AUTHORING PATH — "if the staged CHANGES.md diff adds a `## ` heading, the file's first heading must be one of the added lines" — measured 3 fires / 0 false alarms over 766 commits, and it found a third misplaced entry nobody knew about_

- **answers:** should CHANGES.md entry placement be gated | how do I check that a CHANGES.md entry was added at the top | why is a date-keyed CHANGES.md ordering check a bad idea | why is a hash-keyed CHANGES.md ordering check vacuous | what is the authoring-path check for CHANGES.md | how many CHANGES.md entries are misplaced | should the 181 'this commit' provenance lines be backfilled | why does a Landed as line say this commit | why can the newest CHANGES.md entry never carry its own hash | how do I count CHANGES.md provenance lines correctly
- **date:** 2026-08-01 · **status:** accepted
- **evidence:** `>`
- **reverify:** `git --no-pager log --format=%h --follow -- CHANGES.md | while read c; do a=$(git --no-pager show $c -U0 -- CHANGES.md | grep -E '^\\+## ' | sed 's/^\\+//'); [ -z \"$a\" ] && continue; f=$(git --no-pager show $c:CHANGES.md | grep -m1 -E '^## '); printf '%s\\n' \"$a\" | grep -qxF \"$f\" || echo \"FIRE $c\"; done   # expect exactly 3: f9cf50a, 715019b, abf7090`
- **source:** [`docs/decisions/0045-changes-entry-placement-authoring-path-check.md`](docs/decisions/0045-changes-entry-placement-authoring-path-check.md)

### changes-md-position-repair-by-pointer
_A misplaced-but-landed `CHANGES.md` entry is repaired by APPENDING a dated pointer stub at the position it should have occupied — never by moving it, because position is itself a record and moving it erases the evidence of the very mistake being repaired_

- **answers:** can a landed CHANGES.md entry be moved to its correct position | does 0031's append-only rule cover entry POSITION or only entry CONTENT | how do I fix an entry that was appended to the bottom of a newest-first file | why is relocating a CHANGES.md entry forbidden even though the bytes are unchanged | what is a pointer stub in CHANGES.md and where does it go | may I re-publish a CHANGES.md entry at the top instead of moving it | how many ordering defects does CHANGES.md actually have | why does a date-keyed ordering check on CHANGES.md cry wolf | why is a commit-hash-keyed ordering check on CHANGES.md vacuous | what is the authoritative ordering oracle for CHANGES.md | which CHANGES.md entries lack a Landed as provenance line
- **date:** 2026-07-31 · **status:** current
- **evidence:** `CHANGES.md (44,083 lines / 646 entry headings, measured at c758c6c; the file was retired at 0053 and is retrievable via docs/archive/changes-md.md — the measurement stands, its subject moved); docs/tasks/CHANGES-ENTRY-PLACEMENT.md (.1 audit, .2 re-measurement); docs/decisions/0031-ssd-volume-exclusivity.md (the append-only limit); docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md (the delete-the-subject acceptance test); scripts/check_diagnosis_evidence.sh:43 (the check that cannot see position — retired at 0053 with the live-doc it asserted; read it at git show 614ad7e:scripts/check_diagnosis_evidence.sh)`
- **reverify:** `grep -nE '^## [0-9]{4}-[0-9]{2}-[0-9]{2}' CHANGES.md | sed -E 's/^([0-9]+):## ([0-9-]+).*/\\1 \\2/' | awk 'NR>1 && $2>prev {print \"date-order violation at line \"$1} {prev=$2}'  → 3 hits, of which only the one at the file's bottom is real (the other two are mis-dated headings; check them against git commit order, which reports 0 violations across the 388 hash-bearing entries)`
- **source:** [`docs/decisions/0038-changes-md-position-repair-by-pointer.md`](docs/decisions/0038-changes-md-position-repair-by-pointer.md)

### ci-github-action
_ANVIL ships a drop-in composite GitHub Action that runs `anvil hunt` in your CI_

- **answers:** how do I add the ANVIL GitHub Action to my workflow | what is the anvil action.yml uses snippet | what inputs does the ANVIL GitHub Action take | how do I pin the ANVIL Action to a release | does the ANVIL Action fail my CI on a finding | where does the ANVIL Action upload reproducer bundles | how do I use a locally-built anvil with the Action (anvil-bin) | how does the ANVIL Action find its release binary
- **date:** 2026-06-21 · **status:** current
- **evidence:** `'action.yml (root composite action) + scripts/anvil_hunt_action.sh (entrypoint) + .github/workflows/action-selftest.yml. Reverify: bash -n scripts/anvil_hunt_action.sh && grep -q "using: composite" action.yml && grep -q "summary.\\?\\[.\\?.n_failures" scripts/anvil_hunt_action.sh && echo OK  (the entrypoint parses HuntReport.summary.n_failures; the composite action wires the hunt step + artifact upload + fail-on-finding).'`
- **source:** [`docs/knowledge/ci-github-action.md`](docs/knowledge/ci-github-action.md)

### ci-packaging-prebuilt-binaries-and-github-action
_Drop-in CI packaging — a hand-rolled tag-triggered release workflow (prebuilt anvil/anvil-mcp binaries) + a composite GitHub Action that wraps `anvil hunt`/`divergence` through the same CLI-shim-over-API surface (decision 0017)_

- **answers:** how do I run ANVIL in CI | is there an ANVIL GitHub Action | how do I fuzz my SystemVerilog tool with ANVIL in CI | are there prebuilt ANVIL release binaries | how do I get ANVIL release binaries | what is the ANVIL CI packaging plan | does ANVIL ship a GitHub Action to fuzz my parser or elaborator | how do I continuously fuzz my downstream tool against ANVIL | what release mechanism does ANVIL use | does the ANVIL Action vendor the downstream tools
- **date:** 2026-06-18 · **status:** accepted
- **evidence:** `docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md; docs/decisions/0017-api-first-everything-mcp-accessible.md; docs/decisions/0018-bug-hunt-orchestration-loop.md; docs/decisions/0019-acceptance-divergence-hunting.md; docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md; docs/tasks/CI-PACKAGING-DISTRIBUTION.md; src/hunt/mod.rs; src/main.rs (the `anvil hunt` subcommand)`
- **source:** [`docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md`](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md)

### citation-pointer-repair-versus-claim-rewrite
_A landed record's retrieval POINTER may be repaired in place; its CLAIM may not — and the repaired pointer is earned by a locator that RESOLVES, never by the word "retired_

- **answers:** may I edit a landed decision record's evidence field | can I fix a citation that points at a file that was deleted | does supersede-never-rewrite forbid repairing a broken pointer | a card cites a file that no longer exists, what do I do | should I write an archive descriptor for a retired script | how do I make a citation self-describing | what is the RETIRED class in measure_km_evidence.py | why does my citation still land in UNEXPLAINED | can I say retired in an evidence field and have a check believe me | a retirement broke citations in other files, who repairs them | is editing front matter the same as rewriting history
- **date:** 2026-08-08 · **status:** accepted
- **evidence:** `docs/tasks/UNGATED-PRACTICE-AUDIT.md (`.8`, the leaf that ruled and executed; `.5`'s census that found the class); docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md §(b) (the twelve instances, and the resolution gate it declined); MEMORY_ARCHITECTURE.md §3 + §10 (*append once, dedupe, supersede — never silently rewrite*); docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md (non-license 1 — *landed decision records stay raw*); docs/decisions/0030-durable-closure-evidence-citations.md (the in-repo PRECEDENT: this record's own `evidence:` and `reverify:` were amended in place at its `2026-07-30` amendment, and the field says so — `git show 45cb334 -- docs/decisions/0030-durable-closure-evidence-citations.md`); docs/archive/changes-md.md (the retention contract the seven `CHANGES.md` citations now point at); docs/decisions/0053-changes-md-retirement.md (the retirement that broke them); scripts/measure_km_evidence.py (the census, and the `RETIRED` class this record defines); scripts/control_km_evidence.sh (rows F/G/H/I, which prove the class is earned rather than asserted); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (rung R1 — the constructed fixture, and *remove the need before watching harder*)`
- **reverify:** `python3 scripts/measure_km_evidence.py   # expect, WITH THIS RECORD LANDED: fact set 135, 754 literal paths, 24 unresolved = 11 BANK + 8 ARCHIVED + 5 RETIRED + 0 UNEXPLAINED, ARCHIVED self-describing 8 of 8. THE OBSERVER EFFECT IS STATED IN ADVANCE RATHER THAN LEFT FOR THE NEXT READER, per 0055's own precedent: the repaired tree measured 743 paths / 23 unresolved / 7 ARCHIVED / 7-of-7 BEFORE this record existed, and this record is itself a fact card whose evidence: cites CHANGES.md in the course of describing the repair — so it adds 1 card, its own citations, and ONE MORE ARCHIVED instance, which is self-describing because the same field names docs/archive/changes-md.md. That is §(d)'s finding landing on §(d)'s own record, and the classification is CORRECT rather than merely tolerated. The STABLE claims are RETIRED 5, UNEXPLAINED 0, and self-describing N of N; a re-run printing a larger DENOMINATOR is growth, not drift. Then: bash scripts/control_km_evidence.sh   # 9/9 — and read rows G and H, not F: F alone is also satisfied by a classifier that returns RETIRED for every unresolved path, while G (a real-shaped locator that does not resolve) and H (the bare word, no locator) are what prove the class cannot be self-authorized. Then the precedent this record rests on, re-derived rather than believed: git show 45cb334 -- docs/decisions/0030-durable-closure-evidence-citations.md   # a landed ADR's evidence: gained two paths and its reverify: was REPLACED, with the replacement naming its own amendment inside the field.`
- **source:** [`docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md`](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)

### clause-boundary-is-destroyed-by-the-list-conversion
_A proof whose unit is the **clause** cries wolf on a run-on → list conversion, because the conversion deletes the separators that *define* a clause boundary — the stable unit is the word_

- **answers:** my clause-multiset proof reports clauses removed on an edit I know is correct | how do I prove a lift moved text without losing any of it | why does prove_clauses_unchanged.py fire when I move a paragraph | what unit should a move-tolerant text proof compare | the proof says N clauses removed and 1 added but nothing was lost | how do I prove a GFM table cell was lifted into a list correctly | why did my negative control fire on everything
- **date:** 2026-08-02 · **status:** current
- **evidence:** `docs/tasks/BOOK-PARAGRAPH-BLOBS.md (`.3c` Findings — the cried-wolf output and the rebuild on words); scripts/prove_clauses_unchanged.py (`words()` and its docstring)`
- **reverify:** `scripts/prove_clauses_unchanged.py --allow-move --ref HEAD book/src/api-introspection.md  # OK, 1648 words, multiset identical`
- **source:** [`docs/knowledge/clause-boundary-is-destroyed-by-the-list-conversion.md`](docs/knowledge/clause-boundary-is-destroyed-by-the-list-conversion.md)

### cli-flag-audit-must-be-command-scoped
_A flag audit over a multi-command CLI must be command-scoped — pooling one document's flag rows against one command's `--help` reports live flags as deleted and prose as flags, and `--help` quotes OTHER commands' flags in its own text_

- **answers:** the docs list a flag that anvil --help does not have | is --divergence a stale row in USER_GUIDE | why did my flag audit say a live flag no longer exists | how do I count the CLI flags of a clap app | why is my flag count one too high | can I grep -- --x out of --help to get the flag set | anvil hunt flags vs anvil flags | should USER_GUIDE's knob table list --seed and --out | what does the CLI flag table in USER_GUIDE contain | how do I know if a new flag needs a USER_GUIDE row | what is the authority for the knob set | why does an audit need a total partition | two audits of the same doc section disagree on the count | what region should a shadow-enumeration audit measure | does a cross-reference in prose count as a list entry | should USER_GUIDE document tool_matrix's options
- **date:** 2026-08-01 · **status:** current
- **evidence:** `docs/tasks/USER-GUIDE-CLI-TABLE-SHADOW.md (the `.1` measurement; `.2`'s Correction block re-measuring it at `f2d282e` — 107 not 108, 0 stale rows not 2; and the region-scope pairs `.2`/`.4` = 11 vs 14 and `.4`/`.5` = 22 vs 21); src/main.rs (`Cli` and `HuntCommand` — two `#[derive(Parser)]` structs, two disjoint namespaces); src/bin/tool_matrix.rs (a third registry, with no `Overrides` projection at all); src/config.rs (`Overrides` — the derivable knob authority); USER_GUIDE.md "Knobs" (the contract paragraph `.2` wrote) and "Tool matrix sweeps" → "Options" (the one `.5` wrote)`
- **reverify:** `./target/release/anvil --help | grep -c -- '--diff-sim'   # 1 — yet `anvil --diff-sim` is an error: the match is inside the `hunt` subcommand's one-line description in the `Commands:` block. Then: ./target/release/anvil hunt --help | grep -c -- '--divergence' # 1 — the flag USER-GUIDE-CLI-TABLE-SHADOW.1 recorded as 'no longer exists'. The command-scoped extraction is in that tree's Correction block; re-run it by scoping to each command's own `Options:` section.`
- **source:** [`docs/knowledge/cli-flag-audit-must-be-command-scoped.md`](docs/knowledge/cli-flag-audit-must-be-command-scoped.md)

### combinational-function-emit
_How ANVIL emits a combinational `function automatic` — the `function_emit_prob` single-gate emit-projection_

- **answers:** how do I make ANVIL emit a combinational function | how do I turn on function_emit_prob | how do I get ANVIL to print a function automatic | which gates qualify for function emission | why is Slice excluded from function emission | are case casez or for-fold gates function-emitted | how does ANVIL render an emitted function automatic | how does ANVIL handle duplicate operands in an emitted function | is ANVIL function emission combinational only | what is num_emitted_combinational_functions | what does tool_matrix --function-emit-gate prove | how is the combinational function emit surface proven downstream-clean | where is combinational function emission implemented | does function emission change the emitted RTL behaviour
- **date:** 2026-06-16 · **status:** current
- **evidence:** `src/ir/function_emit.rs (annotate_function_emit_gates); src/config.rs (function_emit_prob); src/gen/mod.rs (generate_module + generate_design rolls, after the soft_union pass); src/emit/sv.rs (function_emit_gate, render_gate_function_decl, render_gate_function_body, render_gate_function_call); src/metrics.rs (num_emitted_combinational_functions); src/bin/tool_matrix.rs (--function-emit-gate, ScenarioSet::FunctionEmitSweep, ModuleReport.emitted_combinational_function, saw_combinational_function_emit); book/src/structured-emission.md; docs/decisions/0012-structured-emission-first-surface-combinational-function.md; anvil-function-emit-gate-r1/tool_matrix_report.json`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && cargo run --quiet -- --seed 1 --dump-config > .cache/anvil-sandbox/c.json && python3 -c "import json;c=json.load(open(\".cache/anvil-sandbox/c.json\"));c.update({\"function_emit_prob\":1.0,\"flop_prob\":0.0,\"constant_prob\":0.0,\"gate_struct_weight\":0,\"min_width\":4,\"max_width\":4,\"min_inputs\":3,\"max_inputs\":4});json.dump(c,open(\".cache/anvil-sandbox/fe.json\",\"w\"))" && cargo run --quiet -- --seed 11 --config .cache/anvil-sandbox/fe.json | tee .cache/anvil-sandbox/fe.sv | grep -c "function automatic" && verilator --lint-only .cache/anvil-sandbox/fe.sv && echo CLEAN'`
- **source:** [`docs/knowledge/combinational-function-emit.md`](docs/knowledge/combinational-function-emit.md)

### combinational-semantic-endpoint-fold
_Bounded semantic gate proofs can fold to existing endpoints_

- **answers:** can ANVIL fold a gate to an input under egraph | does a and b or not b simplify to a | what happens to helper endpoints that cancel out | can semantic gate merge target non-gate nodes
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/ir/compact.rs; book/src/factorization.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/combinational-semantic-endpoint-fold.md`](docs/knowledge/combinational-semantic-endpoint-fold.md)

### combinational-task-emit
_How ANVIL emits a combinational `task automatic` — the `task_emit_prob` gate emit-projection_

- **answers:** how do I make ANVIL emit a task automatic | how do I turn on task_emit_prob | how do I get ANVIL to print a task or always_comb task call | which gates qualify for task emission | how does ANVIL render an emitted combinational task | what is the output-var passthrough form in an emitted task | is ANVIL task emission combinational only | what is num_emitted_combinational_tasks | what does tool_matrix --task-emit-gate prove | how is the combinational task emit surface proven downstream-clean | where is task emission implemented | does task emission change the emitted RTL behaviour | how is task emission different from function emission
- **date:** 2026-06-16 · **status:** current
- **evidence:** `src/ir/task_emit.rs (annotate_task_emit_gates); src/config.rs (task_emit_prob); src/gen/mod.rs (generate_module + generate_design rolls, after the generate_loop pass); src/emit/sv.rs (task_emit_gate, render_gate_task_decl, render_gate_task_call reusing render_gate_function_body, the task section + assign-loop passthrough); src/metrics.rs (num_emitted_combinational_tasks); src/bin/tool_matrix.rs (--task-emit-gate, ScenarioSet::TaskEmitSweep, ModuleReport.emitted_combinational_task, saw_combinational_task_emit); book/src/structured-emission.md; docs/decisions/0014-structured-emission-third-surface-combinational-task.md; anvil-task-emit-gate-r1/tool_matrix_report.json`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && cargo run --quiet -- --seed 1 --dump-config > .cache/anvil-sandbox/c.json && python3 -c "import json;c=json.load(open(\".cache/anvil-sandbox/c.json\"));c.update({\"task_emit_prob\":1.0,\"flop_prob\":0.0,\"constant_prob\":0.0,\"gate_struct_weight\":0,\"min_width\":4,\"max_width\":4,\"min_inputs\":2,\"max_inputs\":3,\"min_outputs\":1,\"max_outputs\":1,\"max_depth\":2});json.dump(c,open(\".cache/anvil-sandbox/te.json\",\"w\"))" && cargo run --quiet -- --seed 1 --config .cache/anvil-sandbox/te.json | tee .cache/anvil-sandbox/te.sv | grep -c "task automatic" && verilator --lint-only .cache/anvil-sandbox/te.sv && echo CLEAN'`
- **source:** [`docs/knowledge/combinational-task-emit.md`](docs/knowledge/combinational-task-emit.md)

### coverage-check-vacuity
_A "does the doc name every id" check can pass VACUOUSLY — test it by deleting the subject and re-running, and scope the match to a marked region rather than to the whole file_

- **answers:** how do I know a doctrine check actually checks anything | how do I test whether a coverage check is vacuous | why did ENUMERATION-PARITY pass while a doc was missing an entry | why is grepping the whole file for every id a weak check | which ENUMERATION-PARITY pairs protect nothing | does the downstream adapter allow-list pair check anything | what is the acceptance test for a new coverage-shaped check | why is a proximity window not enough to scope a doc check | how should an enumeration be marked so a check can read it | why is a check weakest in the document that documents its ids | the fence is there and the check is still vacuous | coverage or exact parity for an enumeration pair | cross-references in a fenced list break my coverage check | when can an ENUMERATION-PARITY pair use exact parity
- **date:** 2026-07-31 · **status:** current
- **evidence:** `docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md; scripts/check_enumeration_parity.sh:205-223 (`covers_set`); DOCTRINE_ENFORCEMENT.md §9; docs/tasks/LIVE-DOC-REGISTRY-SHADOWS.md`
- **reverify:** `bash scripts/check_enumeration_parity.sh`
- **source:** [`docs/knowledge/coverage-check-vacuity.md`](docs/knowledge/coverage-check-vacuity.md)

### coverage-steered-generation
_Construction-time coverage steering — a deterministic per-category probability-prior multiplier at the roll_knob site (rules-first, never generate-then-filter), an outer measure→derive→re-steer feedback loop, with an API-settable target + API-queryable achieved coverage (decision 0017)_

- **answers:** can ANVIL bias generation toward under-exercised constructs | does ANVIL have coverage-steered or coverage-feedback generation | how does ANVIL steer generation without generate-then-filter | is coverage steering rules-first or post-hoc filtering | how do I make ANVIL emit more of a specific construct | can I set a coverage target over the ANVIL API | how do I query ANVIL's achieved construct coverage | does coverage steering stay reproducible and byte-stable | what is the ANVIL steering-config | how do I use the anvil --steer flag | what is the anvil coverage MCP tool | what is the coverage_readout in anvil --introspect | how do I derive an anvil steering config from coverage
- **date:** 2026-06-21 · **status:** accepted
- **evidence:** `docs/decisions/0023-coverage-steered-generation.md; docs/decisions/0017-api-first-everything-mcp-accessible.md; docs/decisions/0011-semantic-introspection-derived-query-surface.md; src/gen/cone.rs (the roll_knob site); src/ir/types.rs (KnobId + knob_rolls telemetry); src/metrics.rs (knob_roll_attempts/knob_roll_fires + gate/operand/depth histograms); docs/tasks/COVERAGE-STEERED-GENERATION.md`
- **source:** [`docs/decisions/0023-coverage-steered-generation.md`](docs/decisions/0023-coverage-steered-generation.md)

### defect-class-audit-rules
_Auditing a defect class — never write *"currently correct"* without measuring it; rank by what one omission **corrupts**, not by list length; and search from the **authoritative set**, never from the shape of the instance you found first_

- **answers:** how do I audit a defect class properly | how should I rank which duplicated list to fix first | why is searching for the shape of a known bug not enough | how severe is a forgotten merge_coverage line | why can omitting a gate flag produce a gate that cannot fail | is a long hand-maintained list more dangerous than a short one | how do I check whether all X really funnel through one place
- **date:** 2026-07-30 · **status:** current
- **evidence:** `docs/decisions/0033-shadow-enumeration-classification.md (the classification rule and the severity ordering); docs/decisions/0034-one-steering-aware-knob-roll-primitive.md (the second-funnel measurement); docs/tasks/SHADOW-ENUMERATION-SWEEP.md`
- **source:** [`docs/knowledge/defect-class-audit-rules.md`](docs/knowledge/defect-class-audit-rules.md)

### deleting-a-live-doc-safely
_Before deleting from a live doc — grep the **doctrine checks** and `src/` for the file first, prove loss-freedom by sweeping **every** token in the deleted range rather than a phrase list, and remember a line cap and a byte cap are not redundant_

- **answers:** how do I delete a section from a live document without losing information | how do I prove a documentation deletion lost nothing | why did a docs-only deletion fail a doctrine check | can a source comment depend on a documentation file | why check both a line cap and a byte cap | what does the residue of a good deletion sweep look like
- **date:** 2026-07-30 · **status:** current
- **evidence:** `docs/decisions/0036-readme-landing-page-restoration.md (the 1141-line deletion and its 879-token sweep); docs/tasks/README-POLICY-ADOPTION.md; scripts/check_enumeration_parity.sh (the declared-site requirement that a deletion can breach)`
- **reverify:** `bash scripts/check_doctrines.sh`
- **source:** [`docs/knowledge/deleting-a-live-doc-safely.md`](docs/knowledge/deleting-a-live-doc-safely.md)

### doctrine-check-must-classify-not-guess
_A doctrine check must **classify** and fail closed on an unknown, never guess — a heuristic either misses a real breach or cries wolf on prose, and **a gate that cries wolf gets deleted, taking its real coverage with it**_

- **answers:** should a doctrine check use a heuristic or an explicit classification | why does EVIDENCE-CITATIONS fail on an unclassified token | why is a grandfathered list pinned by count and SHA | what happens to a gate that produces false positives | how do I stop a grandfather list from becoming an escape hatch
- **date:** 2026-07-30 · **status:** current
- **evidence:** `DOCTRINE_ENFORCEMENT.md §10 (`EVIDENCE-CITATIONS` — three buckets, fail-closed); docs/decisions/0030-durable-closure-evidence-citations.md; scripts/check_evidence_citations.sh`
- **reverify:** `bash scripts/check_evidence_citations.sh`
- **source:** [`docs/knowledge/doctrine-check-must-classify-not-guess.md`](docs/knowledge/doctrine-check-must-classify-not-guess.md)

### doctrine-enforcement
_ANVIL's doctrines are mechanically enforced by scripts/check_doctrines.sh (the registry+driver)_

- **answers:** how are ANVIL's doctrines enforced | what is scripts/check_doctrines.sh | where is the doctrine registry and driver | how do I add a new enforced doctrine | what doctrines does the driver check | is task-tree ownership of code mechanically gated | what runs in the pre-commit hook and CI | what is TOOLBOX.md | where are ANVIL's own diagnostic tools listed | how do I run the doctrine checks | what is CODE-CHANGE-EVIDENCE / TASK-TREE-OWNERSHIP | what is the fourth portable architecture
- **date:** 2026-06-22 · **status:** current
- **evidence:** `DOCTRINE_ENFORCEMENT.md; scripts/check_doctrines.sh; scripts/check_diagnosis_evidence.sh (retired at 0053 with the live-doc it asserted; read it at git show 614ad7e:scripts/check_diagnosis_evidence.sh); scripts/check_task_tree_ownership.sh; scripts/check_memory_architecture.sh; scripts/check_no_boot_volume_refs.sh; scripts/check_evidence_citations.sh; scripts/check_enumeration_parity.sh; knowledge-map/scripts/check_knowledge_map.sh; TOOLBOX.md; .githooks/pre-commit; .github/workflows/ci.yml; docs/decisions/0026-doctrine-enforcement-adoption.md; docs/decisions/0033-shadow-enumeration-classification.md; docs/tasks/DOCTRINE-ENFORCEMENT-ADOPTION.md`
- **reverify:** `bash scripts/check_doctrines.sh`
- **source:** [`docs/knowledge/doctrine-enforcement.md`](docs/knowledge/doctrine-enforcement.md)

### doctrine-enforcement-adoption
_ANVIL adopts the portable doctrine-enforcement architecture — every doctrine paired with a deterministic check, run from one registry+driver, gated by the git hook (E3) and CI (E4)_

- **answers:** how are ANVIL's doctrines mechanically enforced | what is the doctrine-enforcement architecture | where is the doctrine registry and driver | what does scripts/check_doctrines.sh do | how do I add a new enforced doctrine to ANVIL | what doctrines does ANVIL mechanically check | is task-tree ownership of code changes mechanically enforced | what is TOOLBOX.md for | what are ANVIL's own diagnostic tools | which checks run in the pre-commit hook and CI | what is the fourth portable architecture | how is CODE-CHANGE-EVIDENCE enforced
- **date:** 2026-06-22 · **status:** accepted
- **evidence:** `DOCTRINE_ENFORCEMENT.md (the adopted standard); scripts/check_doctrines.sh (the registry+driver); scripts/check_diagnosis_evidence.sh (the first of the two scope-aware checks this record adopted — retired at 0053 with the live-doc it asserted, that co-staging having been its last assertion; read it at git show 614ad7e:scripts/check_diagnosis_evidence.sh) + scripts/check_task_tree_ownership.sh (the second, which now stands alone); scripts/check_memory_architecture.sh + knowledge-map/scripts/check_knowledge_map.sh (the pre-existing structural checks now registered); TOOLBOX.md (ANVIL's own diagnostic toolbox + the acceptance-checklist template); .githooks/pre-commit + .github/workflows/ci.yml (E3 + E4 run the driver); docs/tasks/DOCTRINE-ENFORCEMENT-ADOPTION.md (the owning tree); MEMORY_ARCHITECTURE.md §9 (the E1→E4 model this generalizes)`
- **source:** [`docs/decisions/0026-doctrine-enforcement-adoption.md`](docs/decisions/0026-doctrine-enforcement-adoption.md)

### domain-aware-flop-identity
_Flop identity includes the clock/reset domain_

- **answers:** can equivalent flops merge across clock domains | does flop merge key on Module::flop_domain | why are cross-domain duplicate flops kept distinct | what happens to flop_domains when flops are merged or compacted
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/ir/compact.rs; book/src/factorization.md; book/src/sequential.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/domain-aware-flop-identity.md`](docs/knowledge/domain-aware-flop-identity.md)

### downstream-adapter-interface
_ANVIL's downstream reach becomes pluggable through a closed, compile-time Adapter registry over the one run_tool runner + the one tool_verdict classifier — new tools (sv2v first, slang second) plug in as opt-in acceptance columns selectable and queryable over the same API, with the allow-list/sandbox/RAM-guard discipline preserved_

- **answers:** how does ANVIL add a new downstream tool | can I plug a new SystemVerilog tool into ANVIL as an acceptance column | what is the downstream adapter interface | how do I add slang or sv2v or surelog to ANVIL | is there an adapter trait or registry for downstream tools | how does ANVIL generalize run_verilator run_yosys run_iverilog | which new downstream tool does ANVIL integrate first | are new downstream adapters selectable and queryable over MCP | does adding a tool break the allow-list or sandbox discipline | how does ANVIL discover which downstream tools are installed | can an agent supply an arbitrary downstream tool binary | what is the adapter catalog query
- **date:** 2026-06-17 · **status:** accepted
- **evidence:** `docs/tasks/DOWNSTREAM-ADAPTER-EXPANSION.md (the owning tree; this is its .1 design leaf, pre-splitting .2); docs/decisions/0017-api-first-everything-mcp-accessible.md (the API-completeness gate this lane must satisfy — selectable/invocable/queryable/documented); docs/decisions/0004-agent-introspection-mcp-lane.md (the controlled-tool fixed-allow-list + sandbox + RAM-guard + audit discipline + the no-shadow-simulator ceiling); docs/decisions/0019-acceptance-divergence-hunting.md (the multi-tool divergence detector that every new column multiplies for free; the .2f library-only caller-supplied-binary trust-boundary finding this reaffirms); docs/decisions/0011-semantic-introspection-derived-query-surface.md (the SCHEMA-DERIVED projection discipline the adapter catalog/verdicts obey); src/downstream/mod.rs (the EXISTING surface this generalizes — AcceptanceTool{Verilator,Yosys,Iverilog}+from_name+binary, run_verilator/run_yosys/run_iverilog_compile (+ _design variants), run_tool the one sandboxed runner, first_tool_warning the per-tool warning predicate, tool_verdict the one accept/warn/reject classifier, ToolInvocation{tool,argv,success,exit_code,stdout_log,stderr_log,error,version}, ToolSpec{kind,binary,label} the caller-supplied-binary version axis, ValidateOptions{tools,yosys_mode,mem_limits,sandbox_root,keep_sandbox}, validate/validate_tool_specs, prepare_dut_sandbox/DutSandbox); src/bin/tool_matrix.rs (the per-tool ModuleReport/DesignReport column model + the saw_* coverage facts + tools_present() friendly-no-op precedent); src/mcp/mod.rs (the validate/divergence/hunt controlled-tool dispatch + tools arg via AcceptanceTool::from_name + the artifact cache + anvil://audit/log); src/divergence/mod.rs (divergence::run — every added column becomes a new comparable verdict for free); tests/sv_version_downstream.rs + tests/hunt_e2e.rs + tests/divergence_e2e.rs (the #[ignore] tool-gated real-tool gate precedent for absent tools)`
- **source:** [`docs/decisions/0020-downstream-adapter-interface.md`](docs/decisions/0020-downstream-adapter-interface.md)

### durable-closure-evidence-citations
_Closure evidence is cited through committed digests; bare /tmp paths are historical breadcrumbs_

- **answers:** how is a closure claim re-verified when its banked artifact is gone | what must an ANVIL closure claim cite | are /tmp evidence paths durable | where do ANVIL evidence digests live | what is a historical evidence breadcrumb | do banked tool_matrix reports survive reboot | why does a cited /tmp/anvil path not exist | what goes in docs/evidence | how do I bank a new evidence digest | can I add a bank to the grandfathered list | what is the EVIDENCE-CITATIONS doctrine | why is the grandfathered evidence list frozen | where should a tool_matrix bank be written
- **date:** 2026-07-29 · **status:** current
- **evidence:** `docs/tasks/EVIDENCE-BANK-DURABILITY.md; docs/evidence/README.md; docs/evidence/INVENTORY.md; CHANGES.md (retired at 0053; retrievable via docs/archive/changes-md.md)`
- **reverify:** `bash scripts/check_evidence_citations.sh   (every cited bank is digest-backed under docs/evidence/ or classified in its frozen inventory; the 2026-07-30 amendment replaced this ADR's original /tmp-path grep, which VOLUME-DATA-LOCALITY.5 rendered moot by stripping every /tmp/ prefix)`
- **source:** [`docs/decisions/0030-durable-closure-evidence-citations.md`](docs/decisions/0030-durable-closure-evidence-citations.md)

### emit-surface-interaction-gate
_The nine emit-projections are gated **in combination** by an intermediate-probability interaction sweep; `structured-emission-max` means maximal surface *diversity*, not every knob at `1.0`_

- **answers:** are ANVIL's nine structured-emission surfaces proven downstream-clean together | what does the emit-surface interaction gate prove | why does setting every emit_prob to 1.0 emit only one surface | why does --profile structured-emission-max emit only combinational functions | how many structured-emission surfaces can one ANVIL module carry at once | how is emit-surface co-occurrence proven without a new identifier token | is the emit-projection mutual-exclusion invariant tested end to end | does cone_function absorption interact safely with the other emit surfaces | why is soft_union a separate scenario in the emit-interaction gate | what probability should structured-emission-max set | does anvil count memory and fsm ports when deciding cone absorption
- **date:** 2026-07-30 · **status:** accepted
- **evidence:** `src/gen/mod.rs:93-190 (the fixed nine-pass projection chain, both call sites); src/ir/{soft_union,function_emit,generate_loop,task_emit,multi_output_task_emit,cone_function_emit,mux_if_emit,case_mux_if_emit,casez_mux_if_emit}.rs (the nine exclusion predicates audited pass-by-pass in Context §2); src/ir/cone_function_emit.rs:103-157 (`compute_use_counts` + `should_absorb` — the absorption soundness rule and its uncounted-consumer gap); src/gen/module.rs:125,248 (`build_memory_leaf` / `build_fsm_block` build gate-free modules — why that gap is unreachable today); src/bin/tool_matrix.rs:364-471 (the nine per-module `emitted_*` booleans the co-occurrence fact projects); measured probes re-runnable from the commands in Context §3-§5`
- **source:** [`docs/decisions/0032-emit-surface-interaction-gate.md`](docs/decisions/0032-emit-surface-interaction-gate.md)

### endpoint-identity-boundary
_Semantic gate merging preserves canonical leaf endpoints_

- **answers:** can same-shape cones over different inputs merge | does semantic gate merge ignore endpoint identity | what does endpoint-preserving identity mean | why don't identical truth-table shapes always share NodeIds
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/ir/compact.rs; book/src/factorization.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/endpoint-identity-boundary.md`](docs/knowledge/endpoint-identity-boundary.md)

### enumeration-parity-declared-sites-and-list-scoped-coverage
_`ENUMERATION-PARITY`'s declared-site list stays hand-written and is **authoritative** (a derived selector over- and under-matches *simultaneously*, and at every usable threshold it demands a rewrite of append-only history) — while `covers_set` is **measured vacuous at 3 of its 10 sites** and must be scoped to the enumeration, not the file_

- **answers:** can ENUMERATION-PARITY's declared documentation sites be derived instead of hand-listed | why is the ENUMERATION-PARITY site list not itself a shadow enumeration | why does covers_set grep the whole file and why is that wrong | which ENUMERATION-PARITY sites pass vacuously | does the adapter allow-list pair actually check anything | how do I tell whether a coverage check is vacuous | why is a proximity window not enough to fix covers_set | how should a docs-side enumeration be marked for checking | what happens if a derived site list includes CHANGES.md | why can a doctrine check never require append-only history to stay current
- **date:** 2026-07-31 · **status:** accepted
- **evidence:** `scripts/check_enumeration_parity.sh:205-223 (`covers_set`), :243-262 (pair 1b), :276-289 (pair 3), :291-331 (pair 4); book/src/knobs.md:1595-1596, book/src/algorithm.md:375-377, USER_GUIDE.md:402-403 + :438, docs/AGENT_INTROSPECTION_SCHEMA.md:644, book/src/agent-mcp.md:186 + :1078-1079, book/src/api-introspection.md:111, book/src/api-tools.md:248, book/src/architecture.md:482-501, docs/knowledge/doctrine-enforcement.md:33-48, README.md:130-132, CODEBASE_ANALYSIS.md:2349 + :2669-2676; CHANGES.md:8400 (retired at 0053; retrievable via docs/archive/changes-md.md) and DEVELOPMENT_NOTES.md:3999 (the append-only historical six-name lists); docs/decisions/0031-ssd-volume-exclusivity.md (history stays raw); docs/decisions/0033-shadow-enumeration-classification.md (the three-question rule and the repair ladder). All counts measured `2026-07-31` at `abf7090`.`
- **reverify:** `bash scripts/check_enumeration_parity.sh`
- **source:** [`docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md`](docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md)

### exemption-list-asserts-absence
_Audit the **exemption** half of a shadow list, not just the positive half — an omission under-reports, but a false exemption *asserts an absence the reader acts on*, and it is derivable as the complement of the set it exempts from_

- **answers:** which half of a hand-maintained list should I audit first | how bad is a stale not-yet-supported list | is a not-yet-exposed-via-CLI list a shadow enumeration | the docs say this knob has no CLI flag but it does | why is a missing row less serious than a wrong exemption | how do I derive the set of config fields with no CLI flag | a docs section contradicts itself — repair it or delete it | when is refreshing a duplicated list the wrong repair | why did USER-GUIDE-CLI-TABLE-SHADOW.4 delete the book section instead of fixing it | how many anvil knobs are config-file-only | my count disagrees with the number recorded in the task tree | how do I derive an authoritative flag set without trusting --help
- **date:** 2026-08-01 · **status:** current
- **evidence:** `docs/tasks/USER-GUIDE-CLI-TABLE-SHADOW.md (`.4` — the measurement, the R1 decision, and the reproduction of the registered `11`); book/src/knobs.md (the repaired §*CLI coverage*, and the `### Opt-in capability knobs` heading that replaced the false one); src/config.rs (`Config` — the serde projection that makes the exemption set derivable); src/main.rs (the `Cli` struct — the set it is the complement of; NOT `cli_overrides`, which omits `seed` and would add a false fourth member); docs/decisions/0033-shadow-enumeration-classification.md §3 (the same asymmetry measured inside `merge_coverage`)`
- **reverify:** `./target/release/anvil --dump-config | python3 -c \"import json,sys,re,subprocess; cfg=json.load(sys.stdin); leaves=[]; walk=lambda d:[(walk(v) if isinstance(v,dict) else leaves.append(k)) for k,v in d.items()]; walk(cfg); cli=subprocess.run(['sed','-n','/^struct Cli {$/,/^}$/p','src/main.rs'],capture_output=True,text=True).stdout; fields={m for m in re.findall(r'^    ([a-z0-9_]+):', cli, re.M)}; print(sorted(set(leaves)-fields))\"   # must print exactly ['library_prob', 'max_nodes_per_module', 'use_async_reset'] — the THREE knobs with no CLI flag. book/src/knobs.md claimed TWELVE until 2026-08-01, nine of them false. NOTE THE AUTHORITY: the `Cli` STRUCT, not `cli_overrides`. Deriving from `cli_overrides` prints a fourth member, `seed` — which has a flag (`--seed`) and is simply applied outside the `Overrides` projection. That near-miss is this card's own lesson landing on its own reverify line: the complement of the WRONG set is a false exemption.`
- **source:** [`docs/knowledge/exemption-list-asserts-absence.md`](docs/knowledge/exemption-list-asserts-absence.md)

### extractor-charset-narrower-than-source
_A parity check also passes vacuously from the OTHER side — when the extractor's character class is narrower than its source, an id is never read, so it is never missing; and a count floor cannot see an id that is born invisible_

- **answers:** my new steering category passed every doc parity check and it should not have | ENUMERATION-PARITY says ok but the docs do not name my new id | why did adding a knob category not fail the enumeration gate | can a doctrine check pass because it never read the value | what charset should an extractor capture | does the count floor catch a missing id | why is a count floor blind to a new id | shrink-coupled vs growth-coupled guard | is renaming my id to fit the regex a valid fix | can an id contain an underscore or a hyphen in check_enumeration_parity | how do I stop an extractor from silently skipping an item | what is total_or_fail | is widening a regex enough to fix a vacuous check
- **date:** 2026-08-01 · **status:** current
- **evidence:** `docs/tasks/PARITY-EXTRACTOR-CHARSET-GAP.md (the measurement — a `case_qualifier` steering category reported `ok` at all 7 fenced sites, 0 FAILs, and 7 FAILs after the widening); scripts/check_enumeration_parity.sh (`extract_steering_categories`, `extract_adapter_ids`, and the recorded charset lesson beside the arm-shape one); DEVELOPMENT_NOTES.md `2026-08-01` `PARITY-EXTRACTOR-CHARSET-GAP.1` and `.2` (the latter records the two rungs `.1` skipped and the four controls)`
- **reverify:** `grep -n 'total_or_fail' scripts/check_enumeration_parity.sh   # the standing guard: an extractor must account for every item it walks. To RE-EARN the claim rather than read it, reproduce the historic bug: narrow the category capture back to \"([a-z]+)\" AND rename a knob_ids! category to contain an underscore, then run bash scripts/check_enumeration_parity.sh — it must FAIL with 'walked N item(s) but produced N-2 — it SILENTLY SKIPPED 2' (before PARITY-EXTRACTOR-CHARSET-GAP it printed ok at all seven sites). Restore both files afterwards; verify with git diff --stat.`
- **source:** [`docs/knowledge/extractor-charset-narrower-than-source.md`](docs/knowledge/extractor-charset-narrower-than-source.md)

### flat-lane-motif-metrics
_A flat run reports its own FSM / memory / packed-aggregate motifs — and `fsms_merged` is not a presence count_

- **answers:** how do I tell whether a generated module contains an FSM | how do I tell whether a generated module contains a memory | how do I tell whether a module used a packed aggregate interface | why does --introspect report no FSM metric on a single-module run | why is there no design_metrics section in my introspection document | what is num_fsms | what is num_memories | what is num_packed_aggregate_groups | what is the difference between num_fsms and num_fsm_modules | why is fsms_merged zero when my module has an FSM | why does fsm_prob=1.0 with memory_prob=1.0 build no FSM | why does aggregate_array_prob not raise the array-packed count | which introspection schema added the motif presence metrics
- **date:** 2026-08-15 · **status:** current
- **evidence:** `src/metrics.rs (Metrics::num_fsms / num_mealy_fsms / num_memories / num_packed_aggregate_groups / num_array_packed_aggregate_groups; the private motif_counts helper both compute and compute_design read; the motif_counts_agree_with_design_module_counts_for_* proofs); src/introspect/mod.rs (SCHEMA_VERSION); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.2 + the per-bump changelog); book/src/knobs.md "Per-module and per-design motif metrics are different questions"; book/src/api-introspection.md "Motif presence is on module_metrics"; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md (the .16 leaf); docs/tasks/CAPABILITY-BREADTH-EXPANSION.md (the .5a measurement that found it)`
- **reverify:** `'cargo run --quiet -- --seed 3 --count 1 --fsm-prob 1.0 --introspect > .cache/scratch/km-fsm.json && python3 -c "import json;m=json.load(open(\".cache/scratch/km-fsm.json\"))[\"introspection\"][\"module_metrics\"];assert m[\"num_fsms\"]>0, m[\"num_fsms\"];assert m[\"fsms_merged\"]==0;print(\"num_fsms\",m[\"num_fsms\"],\"fsms_merged\",m[\"fsms_merged\"])"'`
- **source:** [`docs/knowledge/flat-lane-motif-metrics.md`](docs/knowledge/flat-lane-motif-metrics.md)

### fsm-identity-merge
_Deterministic generated FSM blocks can merge under node-id identity_

- **answers:** can ANVIL merge duplicate FSM blocks | why can FSMs merge but memories stay opaque | what does fsms_merged measure | does full factorization include FSM state
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/ir/compact.rs; src/gen/module.rs; src/metrics.rs; book/src/factorization.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/fsm-identity-merge.md`](docs/knowledge/fsm-identity-merge.md)

### fsm-mealy-outputs
_How ANVIL emits a Mealy FSM output — the `fsm_mealy_prob` knob_

- **answers:** how do I make ANVIL emit a Mealy FSM | how do I turn on fsm_mealy_prob | how do I get a Mealy state machine output from ANVIL | which knob makes the FSM output depend on the input | what command emits a Mealy FSM | how is an ANVIL FSM output Moore vs Mealy | is the ANVIL FSM output Moore or Mealy by default | what is num_mealy_fsm_modules | what does the phase6_mealy_fsm tool_matrix scenario prove | what is saw_mealy_fsm_design | is the Mealy FSM extension default-off and byte-identical | where is Mealy FSM output emission implemented
- **date:** 2026-06-22 · **status:** current
- **evidence:** `src/config.rs (fsm_mealy_prob + --fsm-mealy-prob + config_category "fsm"); src/gen/module.rs (build_fsm_block rolls mealy_outputs); src/ir/types.rs (Fsm.mealy_outputs + is_mealy); src/ir/validate.rs (mealy_outputs shape/mask check); src/ir/compact.rs (Mealy FSMs excluded from merge_equivalent_fsms); src/emit/sv.rs (nested case(state)->case(sel) Mealy output decode); src/metrics.rs (num_mealy_fsm_modules); src/bin/tool_matrix.rs (phase6_mealy_fsm scenario, saw_mealy_fsm_design, --phase4-hierarchy-gate); book/src/sequential.md "FSM outputs: Moore vs Mealy"; docs/decisions/0024-mealy-fsm-outputs.md`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && cargo run --quiet -- --seed 3 --fsm-prob 1.0 --fsm-mealy-prob 1.0 --min-width 2 --max-width 4 --flop-prob 0.0 --constant-prob 0.0 --max-depth 1 | tee .cache/anvil-sandbox/mealy.sv | grep -c "case (sel" && verilator --lint-only .cache/anvil-sandbox/mealy.sv && echo CLEAN'`
- **source:** [`docs/knowledge/fsm-mealy-outputs.md`](docs/knowledge/fsm-mealy-outputs.md)

### gate-frequency-is-not-evidence
_A gate firing often is not evidence its remedy is wrong — it is evidence the constrained thing is at its limit; state the falsification test and RUN it before escalating "this mechanism misfires_

- **answers:** the MEMORY.md byte cap keeps firing, is the doctrine broken | a check fires every session, should I change it | is high gate-firing frequency a defect | should I raise a cap that keeps blocking commits | does routed-out MEMORY.md content come back | how do I test whether a doctrine's remedy is the wrong one | when is it safe to escalate a mechanism-misfires finding | is MEMORY.md a rotating log with entries to overwrite | can the MEMORY.md cap squeeze out the next-frontier pointer itself | how much headroom is left in MEMORY.md before something load-bearing must go
- **date:** 2026-08-01 · **status:** current
- **evidence:** `docs/tasks/RESUME-POINTER-CONTRACT.md (registered on the hypothesis, closed the same day by its own falsification test); docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md (where the cap comes from); scripts/check_memory_architecture.sh (the cap itself)`
- **reverify:** `git log --format=%h -40 -- MEMORY.md | while read c; do git show $c:MEMORY.md | wc -c; done   # the file sits in a narrow band just under the 6144 B cap, for 40 commits across many sessions — a steady state, not a drift. Then diff consecutive versions for phrases removed and later re-added: 185 removed, 1 re-added.`
- **source:** [`docs/knowledge/gate-frequency-is-not-evidence.md`](docs/knowledge/gate-frequency-is-not-evidence.md)

### gated-workflow-shell-gotchas
_`cmd | tail` **destroys** `cmd`'s exit status, and `scripts/check_doctrines.sh` must run **after** `git add` — two shell facts that have each produced a green result proving nothing_

- **answers:** why did cargo test appear to pass when it failed | does piping to tail hide a command's exit status | why was my commit message file emptied after a rejected commit | is git commit -F brief && truncate safe | which separator destroys an unlanded commit message | does && protect a cleanup command from a failed commit | how do I commit and clear the message file safely | why does a doctrine check not see my new file | when should I run check_doctrines.sh relative to git add | how do I capture a command's exit status safely in bash
- **date:** 2026-07-30 · **status:** current
- **evidence:** `docs/tasks/UNGATED-PRACTICE-AUDIT.md (`.3` — the third occurrence and the pipe fix; `.4` — the sandbox measurement that CORRECTED this card's `&&` claim, and scripts/commit_slice.sh); scripts/commit_slice.sh; scripts/probe_commit_slice.sh; scripts/ram_guard.sh; scripts/hooks/block_status_destroying_pipe.sh; .claude/settings.json; scripts/check_doctrines.sh; .githooks/pre-commit`
- **reverify:** `bash scripts/probe_commit_slice.sh   # 13/13. Part 1 re-establishes WHICH separator destroys an unlanded commit message (`&&` is SAFE; `;`, a piped commit, and an unconditional next command are not); Part 2 proves scripts/commit_slice.sh clears the brief only on a commit that landed. Then: bash scripts/hooks/probe_block_status_destroying_pipe.sh   # 34/34, incl. the git commit / git push heads. Then: bash scripts/ram_guard.sh --threshold 99 -- bash -c 'exit 7' 2>&1 | tail -1   # prints `ram_guard: EXIT 7` while the shell reports tail's 0 — the verdict survives as CONTENT.`
- **source:** [`docs/knowledge/gated-workflow-shell-gotchas.md`](docs/knowledge/gated-workflow-shell-gotchas.md)

### generate-loop-emit
_How ANVIL emits a `generate for` loop — the `generate_loop_emit_prob` replication emit-projection_

- **answers:** how do I make ANVIL emit a generate for loop | how do I turn on generate_loop_emit_prob | how do I get ANVIL to print a generate block or genvar | which replications qualify for generate-loop emission | does ANVIL emit a wider-lane generate-for part-select | how does ANVIL render a multi-bit lane replication as a generate loop | how does ANVIL render an emitted generate for loop | what is the genvar increment form in an emitted generate loop | is ANVIL generate-loop emission combinational only | what is num_emitted_generate_loops | what does tool_matrix --generate-loop-gate prove | how is the generate for loop emit surface proven downstream-clean | where is generate-loop emission implemented | does generate-loop emission change the emitted RTL behaviour
- **date:** 2026-06-17 · **status:** current
- **evidence:** `src/ir/generate_loop.rs (annotate_generate_loop_gates); src/config.rs (generate_loop_emit_prob); src/gen/mod.rs (generate_module + generate_design rolls, after the function_emit pass); src/emit/sv.rs (generate_loop_gate, render_generate_loop_block, the generate-block section + assign-loop suppression); src/metrics.rs (num_emitted_generate_loops); src/bin/tool_matrix.rs (--generate-loop-gate, ScenarioSet::GenerateLoopSweep, ModuleReport.emitted_generate_loop, saw_generate_loop_emit); book/src/structured-emission.md; docs/decisions/0013-structured-emission-second-surface-generate-loop.md; docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md (the .8b wider-lane part-select broadening); anvil-generate-loop-gate-r1/tool_matrix_report.json`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && cargo run --quiet -- --seed 1 --dump-config > .cache/anvil-sandbox/c.json && python3 -c "import json;c=json.load(open(\".cache/anvil-sandbox/c.json\"));c.update({\"generate_loop_emit_prob\":1.0,\"flop_prob\":0.0,\"constant_prob\":0.0,\"min_width\":4,\"max_width\":8,\"min_inputs\":3,\"max_inputs\":5,\"min_outputs\":1,\"max_outputs\":2,\"max_depth\":3});json.dump(c,open(\".cache/anvil-sandbox/gl.json\",\"w\"))" && cargo run --quiet -- --seed 12 --config .cache/anvil-sandbox/gl.json | tee .cache/anvil-sandbox/gl.sv | grep -c "generate" && verilator --lint-only .cache/anvil-sandbox/gl.sv && echo CLEAN'`
- **source:** [`docs/knowledge/generate-loop-emit.md`](docs/knowledge/generate-loop-emit.md)

### gfm-table-ends-at-the-first-non-row-line
_A GFM table ends at the **first line that is not a row** — a blank line, a blockquote, anything — so every `|`-line after it renders as literal pipe-text, or is swallowed **into** the preceding blockquote by lazy continuation_

- **answers:** why does my markdown table row render with visible pipes | why did only some rows of my table render as a table | can I put a blank line between markdown table rows | can I put a note or blockquote in the middle of a markdown table | why is half of the doctrine registry table not a table | does mdbook build fail on a broken markdown table | does a table row after a blockquote still render | what is GFM lazy continuation and how does it eat a table row | how do I find markdown table rows that are not in a table | how is this different from TABLE-RENDER-FIDELITY | why did every gate stay green while half a table was invisible
- **date:** 2026-08-12 · **status:** current
- **evidence:** `docs/tasks/MARKDOWN-TABLE-CONTINUITY.md (`.1`'s rendered-HTML oracle over `DOCTRINE_ENFORCEMENT.md` §10 — 10 rows in the source, 5 out as table rows — plus the repo-wide census; `.4` gated the class and RETIRED that census into scripts/check_markdown_tables.sh, retrievable at `git show 0842586:scripts/markdown_table_continuity_census.py`); scripts/check_markdown_tables.sh; scripts/control_markdown_tables.sh (the constructed-fixture negative control, 12 rows)`
- **reverify:** `bash scripts/check_markdown_tables.sh   # names every tracked *.md line that reads as a table row but is in no table, with the bytes it carries; bash scripts/control_markdown_tables.sh proves it can fire`
- **source:** [`docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md`](docs/knowledge/gfm-table-ends-at-the-first-non-row-line.md)

### gfm-table-unescaped-pipe-drops-content
_An unescaped `|` in a Markdown table cell — **including inside backticks** — splits the row, and every cell past the header's column count is **silently dropped from the rendered document**_

- **answers:** why did the end of my table row disappear when rendered | why is the link in my table's last column missing from the book | do backticks protect a pipe character inside a markdown table | how do I put a pipe character in a markdown table cell | what happens when a table row has more cells than the header | how do I find markdown table rows that silently lose content | why does a long table row render only partway
- **date:** 2026-07-31 · **status:** current
- **evidence:** `'docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md leaf .6 — tree-wide sweep over 243 tracked *.md, 394 tables, 2,310 data rows: 36 malformed rows, 57,283 chars dropped, 5 link cells lost'`
- **reverify:** `'Put a 3-column table in a scratch mdbook whose second row carries an unescaped pipe inside a code span, run mdbook build, and count rendered <td> cells: the row splits and the trailing cell is absent from the HTML. Repeat with the pipe written as backslash-pipe: the row keeps 3 cells and the trailing cell returns. Both directions were run 2026-07-31.'`
- **source:** [`docs/knowledge/gfm-table-unescaped-pipe-drops-content.md`](docs/knowledge/gfm-table-unescaped-pipe-drops-content.md)

### hierarchy-dedup-prune
_Hierarchy module dedup prunes definitions made unreachable by a merge_

- **answers:** does hierarchy module dedup remove unreachable modules | does hierarchy_module_dedup change under-instantiation | when are unused module definitions pruned | what happens after module dedup rewrites instances
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/ir/dedup.rs; book/src/knobs.md; book/src/hierarchy.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/hierarchy-dedup-prune.md`](docs/knowledge/hierarchy-dedup-prune.md)

### hierarchy-identity-boundary
_Hierarchy module dedup is structural, not semantic_

- **answers:** does hierarchy module dedup prove semantic equivalence | can hierarchy_module_dedup merge structurally different modules | why do semantically equal modules stay separate | what is the module dedup proof boundary
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/ir/dedup.rs; book/src/hierarchy.md; book/src/factorization.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/hierarchy-identity-boundary.md`](docs/knowledge/hierarchy-identity-boundary.md)

### identity-deepening-first-extension
_The first IDENTITY-DEEPENING extension is bounded bisimulation-based sequential flop equivalence (default-off, reusing the bounded combinational endpoint proof)_

- **answers:** what is the first IDENTITY-DEEPENING extension | does ANVIL merge mutually-recursive registers | can ANVIL merge non-exact feedback flops | what sequential equivalence does ANVIL prove beyond exact self-hold | how is the bisimulation flop merge proven sound | why not use bounded model checking for flop equivalence | what is the bisimulation flop merge budget | is the bisimulation flop merge default-off | does ANVIL merge retimed state | why did IDENTITY-DEEPENING pick sequential over module equivalence first
- **date:** 2026-06-15 · **status:** current
- **evidence:** `docs/decisions/0007-identity-deepening-first-extension.md; docs/tasks/IDENTITY-DEEPENING.md; src/ir/compact.rs; book/src/factorization.md; ROADMAP.md`
- **source:** [`docs/decisions/0007-identity-deepening-first-extension.md`](docs/decisions/0007-identity-deepening-first-extension.md)

### identity-deepening-whole-module-sequential-equivalence
_The second IDENTITY-DEEPENING extension is bounded whole-leaf-module sequential equivalence via cross-module bisimulation (default-off, beside dedup_semantic_modules)_

- **answers:** can ANVIL merge whole stateful modules by sequential equivalence | does ANVIL merge sequentially-equivalent modules | what is the second IDENTITY-DEEPENING extension | how would ANVIL prove two stateful modules equivalent | what is whole-module sequential equivalence in ANVIL | how is whole-module sequential equivalence proven sound | why not use reachable-product-state exploration for module equivalence | does sequential module dedup merge modules with memories or FSMs | what is the cross-module bisimulation state correspondence | does whole-module sequential equivalence retire the combinational module dedup | is the sequential module dedup default-off | what budget bounds whole-module sequential equivalence
- **date:** 2026-06-15 · **status:** current
- **evidence:** `docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md; docs/tasks/IDENTITY-DEEPENING.md; src/ir/dedup.rs; src/ir/compact.rs; src/metrics.rs; book/src/factorization.md; ROADMAP.md`
- **source:** [`docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md`](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md)

### introspection-schema-bump-classification
_Bumping the introspection schema is a classification pass, not a find-and-replace — and an evidence pointer names a symbol, never its value_

- **answers:** how do I bump the introspection schema version | how do I add a metric to the introspection document | which files do I update for a schema_version bump | can I sed the old schema version to the new one | why is there still an old schema version in the repo after a bump | should I update 1.26 to 1.27 in the schema changelog | what is a MINOR vs MAJOR introspection schema bump | why did a knowledge card go stale after a schema bump | how should a fact card cite a constant
- **date:** 2026-08-01 · **status:** current
- **evidence:** `src/introspect/mod.rs (SCHEMA_VERSION + its doc-comment history); docs/AGENT_INTROSPECTION_SCHEMA.md (section 7 policy + the per-bump changelog); src/mcp/mod.rs (the schema_version assertions); docs/knowledge/api-reference.md (the card that rotted to 1.11 against a live 1.27); docs/tasks/CAPABILITY-BREADTH-EXPANSION.md (the .4b.2a verification entry, which classifies every touched site)`
- **reverify:** `'grep -rn "SCHEMA_VERSION" src/introspect/mod.rs && grep -c "schema_version\"\], \"" src/mcp/mod.rs'`
- **source:** [`docs/knowledge/introspection-schema-bump-classification.md`](docs/knowledge/introspection-schema-bump-classification.md)

### iverilog-compile-matrix-axis
_tool_matrix has an optional Icarus compile axis_

- **answers:** does tool_matrix support Icarus Verilog compile checks | what does --iverilog-compile do | why do static case muxes lower to assign | why did Icarus warn always_comb process has no sensitivities | always_comb process has no sensitivities
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/bin/tool_matrix.rs; src/emit/sv.rs; book/src/synthesizability.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/iverilog-compile-matrix-axis.md`](docs/knowledge/iverilog-compile-matrix-axis.md)

### km-evidence-citations-measured-and-the-blind-universe
_The Knowledge Map's `evidence:` field is measured across the whole fact set — **23 of 727 cited paths do not resolve, and 18 of those are unresolvable by design** — so a resolution gate is declined at a measured 95 % cry-wolf rate; the *"does the evidence support the claim"* predicate is declined after it **passes the one defect it was built for**; and `0054` §(e)'s **22 of 80** is corrected to **52 of 133**, because that record measured a universe half the size of the one the doctrine governs and its own `reverify:` leg reproduced the blind spot faithfully_

- **answers:** does the knowledge map check that an evidence path exists | how many knowledge map evidence citations are broken | why is a dangling evidence citation not gated | can a check tell whether a cited file supports the card that cites it | how many fact cards have evidence but no reverify | how many knowledge map facts are there | does the knowledge map scan docs/decisions as well as docs/knowledge | why did 0054 say 22 of 80 fact cards | can a reverify leg catch an error in its own denominator | what does an unresolvable evidence path mean in this repo | why does a card cite a file that does not exist
- **date:** 2026-08-08 · **status:** accepted
- **evidence:** `docs/tasks/UNGATED-PRACTICE-AUDIT.md (`.5`'s census and this record's verdicts; `.4`'s field discovery that opened the class); docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md §(e) (the routed denominator this record corrects); knowledge-map/scripts/check_knowledge_map.sh (`KM_SCAN_DIRS` — the universe the doctrine actually governs); knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md (the `evidence` *or* `reverify` requirement); scripts/measure_km_evidence.py (the census); scripts/control_km_evidence.sh (its constructed-fixture control); docs/knowledge/gate-frequency-is-not-evidence.md (the one genuine dangling citation, repaired here); docs/archive/changes-md.md (the `former_path` the ARCHIVED class is derived from); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (R1-over-R2, and the constructed-fixture rung)`
- **reverify:** `python3 scripts/measure_km_evidence.py   # expect: fact set 134 (80 knowledge + 54 decisions) — MEASURED AT 133 AND RE-READ AT 134 ONCE THIS RECORD LANDED, because this record is itself a fact card and carries both fields, so its own commit adds 1 to the denominator and 9 to the cited-path count while changing no verdict. That is the observer effect UNGATED-PRACTICE-AUDIT.6/.7 measured on reverify_0054.sh leg 3, stated here in advance instead of being discovered by the next reader. LEG 1 736 literal paths, 23 unresolved = 11 BANK + 7 ARCHIVED + 5 UNEXPLAINED (all five citing checks retired with CHANGES.md at 0053 — the .8 class); LEG 2 52 of 134 carry evidence: with no reverify: (52 of 133 when measured), and the docs/knowledge-only slice still reproduces 0054 §(e)'s 22 of 80 so the correction is visible rather than asserted; LEG 3 the naive silence predicate flags 0 of 128 AND the vacuity probe reports it PASSING the known-wrong pre-.4 card (gated/workflow present in the miscited file, truncate/git_message_brief/emptied absent) — that pass is the verdict, not a footnote. Then: bash scripts/control_km_evidence.sh   # 5/5 — a missing path lands in UNEXPLAINED, an archive former_path in ARCHIVED, a bank corpus in BANK, and an EMPTY fact set trips the floor, without which every clean reading is also satisfied by an extractor that matched nothing. Every leg is count-floored. AMENDED 2026-08-08 at UNGATED-PRACTICE-AUDIT.8 (0056), and the numbers above are LEFT AS THE DATED MEASUREMENT THEY WERE rather than edited: leg 1 now reports a FOURTH class, so a re-run prints 11 BANK + 8 ARCHIVED + 5 RETIRED + 0 UNEXPLAINED, with ARCHIVED self-describing 8 of 8. Same five instances, same count, different class — RETIRED means the citation names a git locator for that exact path AND the locator resolves. If you are re-running this to check whether the census broke, it did not; the 5 that were UNEXPLAINED are the 5 that are now RETIRED.`
- **source:** [`docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md`](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md)

### knob-ergonomics-presets-and-queryable-catalog
_Knob ergonomics — promote high-value config-only knobs to CLI flags, add a declarative --profile preset registry, and expose an API-queryable knob catalog + preset registry (SCHEMA-DERIVED, decision 0017)_

- **answers:** how do I set ANVIL's config-file-only knobs from the CLI | which ANVIL knobs have no CLI flag | does ANVIL have presets or profiles | what does --profile do in ANVIL | how do I query ANVIL's knob catalog over MCP | can I list ANVIL's presets over the API | what is the CLI vs config-file vs profile vs default resolution order | do explicit knobs override a preset | is the ANVIL knob catalog API-queryable | how are ANVIL presets defined | are ANVIL presets byte-stable and reproducible | how many ANVIL knobs are config-file-only
- **date:** 2026-06-18 · **status:** accepted
- **evidence:** `docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md; docs/decisions/0017-api-first-everything-mcp-accessible.md; src/config.rs; src/main.rs; src/mcp/mod.rs; docs/tasks/KNOB-ERGONOMICS-AND-PRESETS.md; book/src/knobs.md`
- **source:** [`docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md`](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md)

### knob-name-suffix-enrolls-a-preset
_A new `Config` knob's **name** decides its catalog group, and one group is wired to a preset by a drift test — so ending a knob in `_emit_prob` silently enrols it in `--profile structured-emission-max`_

- **answers:** what do I have to do when I add a new Config knob | why did my new knob land in the other catalog group | what is knob_group and where does a knob's group come from | knob_catalog_classifies_every_field is failing | does a knob name ending in _emit_prob mean anything | how does a knob get added to a --profile automatically | why is structured-emission-max derived from the knob catalog | will naming my knob X put it in a preset
- **date:** 2026-08-01 · **status:** current
- **evidence:** `src/config.rs `knob_group` (the `name.ends_with("_emit_prob") || name == "soft_union_slice_prob"` arm returning `"structured_emission"`, and the `"other"` fallthrough); `knob_catalog_classifies_every_field` (forbids `"other"`, so a new field forces a classification); `structured_emission_max_preset_covers_every_non_version_gated_surface` (builds its expected set by filtering `knob_catalog()` on `group == "structured_emission"`, minus the version-gated `soft_union_slice_prob`, and asserts the `structured-emission-max` preset covers all of it); decision `0032` (why that preset means maximal surface *diversity* at `0.25`, not every knob at `1.0`); `CAPABILITY-BREADTH-EXPANSION.4a` (where the trap was found, before the knobs were written)`
- **reverify:** `grep -n 'ends_with(\"_emit_prob\")' src/config.rs   # the suffix rule in knob_group; then: grep -n 'fn knob_catalog_classifies_every_field' src/config.rs (an unclassified field is a hard failure, so a new knob MUST get a group) and grep -n 'k.group == \"structured_emission\"' src/config.rs (structured_emission_max_preset_covers_every_non_version_gated_surface derives its expected set from that group, so membership in the group IS membership in the preset)`
- **source:** [`docs/knowledge/knob-name-suffix-enrolls-a-preset.md`](docs/knowledge/knob-name-suffix-enrolls-a-preset.md)

### knob-presets-and-cli-flags
_ANVIL knob presets (--profile) and the CLI-flag promotion of 16 config-file-only knobs_

- **answers:** how do I set ANVIL's config-file-only knobs from the CLI | what does the --profile flag do in ANVIL | what ANVIL presets are there | does ANVIL have a --profile preset | how do I turn on ANVIL structured emission from the CLI | what is the ANVIL knob resolution order | do explicit ANVIL CLI flags override a --profile preset | which ANVIL knobs still have no CLI flag | how do I query the ANVIL knob catalog over MCP | can I discover ANVIL presets over the API | what is anvil://catalog/knob-schema | what is anvil://catalog/presets | can I apply an ANVIL preset over MCP
- **date:** 2026-06-18 · **status:** current
- **reverify:** `anvil --profile structured-emission-max --dump-config  (all EIGHT non-version-gated *_emit_prob knobs = 0.25 and comb/case/casez_mux_prob = 0.35, NOT 1.0 — decision 0032; --profile nope errors listing the 4 names; explicit --function-emit-prob 1.0 overrides the preset)`
- **source:** [`docs/knowledge/knob-presets-and-cli-flags.md`](docs/knowledge/knob-presets-and-cli-flags.md)

### live-doc-path-portability
_Live docs and book use repo-root-relative project paths_

- **answers:** should ANVIL docs use absolute paths | how should project file paths be written in live docs | repo-root-relative paths in ANVIL docs | are local checkout paths allowed in the book
- **date:** 2026-06-04 · **status:** current
- **evidence:** `docs/decisions/0002-live-doc-path-portability.md; DEVELOPMENT_NOTES.md; CHANGES.md (retired at 0053; retrievable via docs/archive/changes-md.md)`
- **source:** [`docs/decisions/0002-live-doc-path-portability.md`](docs/decisions/0002-live-doc-path-portability.md)

### live-document-size-containment-adoption
_ANVIL adopts the **Live-Document Size-Containment** doctrine as its fifth portable architecture — because `2` of ANVIL's **279** tracked documents are capped, they are the two *smallest*, and `MEMORY-ARCH`'s routing hint sends overflow into three **unbounded** neighbours_

- **answers:** why did ANVIL adopt LIVE_DOCUMENT_SIZE_CONTAINMENT.md | what is the difference between MEMORY_ARCHITECTURE.md and LIVE_DOCUMENT_SIZE_CONTAINMENT.md | does decision 0040 already cover document size containment | is it enough to cap README.md and MEMORY.md | where may an over-cap file route its overflow | what lifecycle class does a live document get | CHANGES.md is 2.6 MB and growing, is that a problem | why can docs/TASK_TREE.md not be opened by an agent read tool | may durable history grow without bound
- **date:** 2026-08-08 · **status:** accepted
- **evidence:** `LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the adopted standard, neutral body byte-identical to its template — SHA-256 verified at adoption); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md (the owning tree and its measured registration census); docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md (the predecessor this subsumes and extends); scripts/check_memory_architecture.sh (the routing hint whose three destinations are all unbounded)`
- **reverify:** `bash -c \"n=\\$(git ls-files '*.md' | wc -l | tr -d ' '); b=\\$(git ls-files '*.md' | xargs cat | wc -c | tr -d ' '); echo \\\"tracked *.md: \\$n files, \\$b bytes\\\"; echo 'mechanically capped today: README.md + MEMORY.md = 2'; wc -lc CHANGES.md DEVELOPMENT_NOTES.md docs/TASK_TREE.md; awk '{if(length(\\$0)>m)m=length(\\$0)}END{print \\\"docs/TASK_TREE.md max line bytes: \\\" m}' docs/TASK_TREE.md\"`
- **source:** [`docs/decisions/0052-live-document-size-containment-adoption.md`](docs/decisions/0052-live-document-size-containment-adoption.md)

### matched-mutation-is-not-the-intended-mutation
_An asserted substitution count proves the experiment **ran**, not that it ran the **intended** experiment — check a control's carrier against the rendered artifact, never against your intent for the regex_

- **answers:** my negative control applied but the check stayed silent — is the check blind | negative_control.sh said applied and the proof did not fire | how do I know my mutation mutated what I meant | is a substitution count of 1 enough to trust a control | why did dedenting a markdown list continuation not break the list | what is a lazy continuation in mdbook | my control passed but I changed the wrong whitespace | my scripted edit asserted the string was present and still edited nothing | is `assert needle in text` enough before a scripted replace
- **date:** 2026-08-02 · **status:** current
- **evidence:** `docs/tasks/BOOK-PARAGRAPH-BLOBS.md (`.4` Findings — the control that failed with an innocent instrument, and the carrier table); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (the count assertion this refines); scripts/negative_control.sh (`apply` exits 9 on a zero-count substitution)`
- **reverify:** `scripts/negative_control.sh probe book/src/knobs.md 's{(\\n\\n)(  \\*\\*Default `2012` is the honest floor\\.\\*\\*.*?)(\\n\\n)}{ $1 . ($2 =~ s/^  //mgr) . $3 }se' fires sh -c 'mdbook build book >/dev/null 2>&1 && scripts/book_list_signature.py --compare .cache/book-blob/li-baseline.json'   # save the baseline first with --save. Capturing (\\n) instead of (\\n\\n) still substitutes (count 1, `applied`) but deletes the blank line, so mdBook lazily continues the paragraph inside the same <li> and the proof is correctly SILENT.`
- **source:** [`docs/knowledge/matched-mutation-is-not-the-intended-mutation.md`](docs/knowledge/matched-mutation-is-not-the-intended-mutation.md)

### mdbook-md-to-html-rewrite-trap
_mdBook rewrites every `.md` link target to `.html`, so a chapter link to a repo-root file renders **dead** while resolving fine on GitHub — and `mdbook build` exits `0` on it_

- **answers:** why does a book link work on GitHub but 404 in the rendered book | does mdbook build check links | does mdbook build fail on a dead link | how do I link from a book chapter to a repo-root file like USER_GUIDE.md | why is my link to ../../USER_GUIDE.md dead in the book | how do I link-check a rendered mdBook | are there dead anchors in the book | why would a source-level link check miss a dead book link | how many links does the anvil book have | does print.html double-count a bad book link | what stops a dead book link from being committed | why does the book link check ignore anchors
- **date:** 2026-08-01 · **status:** current
- **evidence:** `docs/tasks/BOOK-LINK-INTEGRITY.md (`.1`'s two-derivation measurement — rendered and authored — with denominators, named offenders, and a four-predicate negative control on one sabotaged chapter)`
- **reverify:** `grep -rnE '\\]\\([^)]*\\.\\./[^)]*\\.md' book/src/*.md   # chapter links that escape book/src — each renders as a .html path outside book-out and is DEAD. Approximate: catches the escape class only, not intra-book dead files or dead anchors.`
- **source:** [`docs/knowledge/mdbook-md-to-html-rewrite-trap.md`](docs/knowledge/mdbook-md-to-html-rewrite-trap.md)

### mealy-fsm-outputs
_ANVIL's Mealy FSM output is a default-off combinational decode over (state_q, sel) extending the Phase-6 Moore-only `Fsm`_

- **answers:** does ANVIL emit a Mealy FSM | can ANVIL generate Mealy state-machine outputs | is the ANVIL FSM output Moore or Mealy | does an ANVIL FSM output depend on the current input | how does ANVIL extend the Phase-6 FSM motif with input-dependent outputs | what knob enables Mealy FSM outputs | does the ANVIL FSM output decode read the transition-select cone | why was Mealy FSM picked before the next SV up-opt | are enum/typedef or packed multidimensional arrays version-distinctive SV up-opts | is a Mealy output a behaviour-preserving emit-projection like the structured surfaces
- **date:** 2026-06-22 · **status:** accepted
- **evidence:** `docs/decisions/0024-mealy-fsm-outputs.md; docs/tasks/CAPABILITY-BREADTH-EXPANSION.md; src/ir/types.rs (Fsm, FsmEncoding, Node::FsmOut); src/emit/sv.rs (FSM next-state + Moore output decode); src/gen/module.rs (build_fsm_block, fsm_prob)`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && printf ''module mealy_clean(input logic clk,input logic rst_n,input logic [1:0] sel,output logic [3:0] y);localparam logic[1:0] S0=2'"'"'d0,S1=2'"'"'d1,S2=2'"'"'d2,S3=2'"'"'d3;logic[1:0] state_q,next_state;always_comb unique case(state_q) S0:next_state=sel[0]?S1:S2;S1:next_state=sel[1]?S2:S3;S2:next_state=sel[0]?S3:S0;default:next_state=S0;endcase always_ff @(posedge clk or negedge rst_n) if(!rst_n) state_q<=S0; else state_q<=next_state;always_comb unique case(state_q) S0:y=(sel==2'"'"'d0)?4'"'"'h1:(sel==2'"'"'d1)?4'"'"'h2:4'"'"'h4;S1:y=(sel==2'"'"'d0)?4'"'"'h3:4'"'"'h5;S2:y=(sel==2'"'"'d0)?4'"'"'hA:4'"'"'hB;default:y=4'"'"'hE;endcase endmodule\n'' > .cache/anvil-sandbox/mealy_clean.sv && for L in 1800-2012 1800-2017 1800-2023; do verilator --lint-only -Wall --language $L .cache/anvil-sandbox/mealy_clean.sv && echo "verilator $L CLEAN"; done && yosys -q -p "read_verilog -sv .cache/anvil-sandbox/mealy_clean.sv; synth -noabc; check" && iverilog -g2012 -o /dev/null .cache/anvil-sandbox/mealy_clean.sv && echo ALL-TOOL-CLEAN'`
- **source:** [`docs/decisions/0024-mealy-fsm-outputs.md`](docs/decisions/0024-mealy-fsm-outputs.md)

### memory-identity-boundary
_Inferrable memories stay instance-local under full factorization_

- **answers:** why doesn't ANVIL merge duplicate memories | does full factorization merge memories | are memory blocks state by instance | why can FSMs merge but memories stay separate | why not reset memories to make them mergeable | what did the reset-all memory probe show
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/ir/compact.rs; book/src/factorization.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/memory-identity-boundary.md`](docs/knowledge/memory-identity-boundary.md)

### multi-gate-cone-function-emit
_How ANVIL emits a multi-gate-cone `function automatic` — the `cone_function_emit_prob` gate emit-projection_

- **answers:** how do I make ANVIL emit a multi-gate cone function | how do I turn on cone_function_emit_prob | how do I get ANVIL to wrap a whole cone in one function automatic | how is the cone function different from the single-gate function_emit surface | which gates become a cone root and which interior gates get absorbed | why is an interior gate only absorbed when used once | how does ANVIL render a multi-statement cone function body | what is num_emitted_cone_functions | what does tool_matrix --cone-function-gate prove | how is the cone function emit surface proven downstream-clean | where is cone function emission implemented | does cone function emission change the emitted RTL behaviour | what is the __cf detection token
- **date:** 2026-06-17 · **status:** current
- **evidence:** `src/ir/cone_function_emit.rs (annotate_cone_function_gates, compute_use_counts, absorb_children single-use cone-walk); src/config.rs (cone_function_emit_prob); src/gen/mod.rs (generate_module + generate_design rolls, run last after the task_emit pass); src/emit/sv.rs (cone-decl section + interior-suppression + render_cone_function_decl/render_cone_function_call/render_cone_gate_expr/cone_function_params/cone_operand_ref); src/metrics.rs (num_emitted_cone_functions); src/introspect/mod.rs (SCHEMA_VERSION 1.11); src/bin/tool_matrix.rs (--cone-function-gate, ScenarioSet::ConeFunctionSweep, ModuleReport.emitted_cone_function, saw_cone_function_emit); book/src/structured-emission.md; docs/decisions/0016-structured-emission-fifth-surface-cone-function.md; anvil-cone-function-gate-r1/tool_matrix_report.json`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && cargo run --quiet -- --seed 4 --dump-config > .cache/anvil-sandbox/c.json && python3 -c "import json;c=json.load(open(\".cache/anvil-sandbox/c.json\"));c.update({\"cone_function_emit_prob\":1.0,\"flop_prob\":0.0,\"constant_prob\":0.0,\"gate_struct_weight\":0,\"terminal_reuse_prob\":0.1,\"min_width\":4,\"max_width\":4,\"min_inputs\":3,\"max_inputs\":4,\"min_outputs\":1,\"max_outputs\":1,\"max_depth\":2});json.dump(c,open(\".cache/anvil-sandbox/cf.json\",\"w\"))" && cargo run --quiet -- --seed 4 --config .cache/anvil-sandbox/cf.json | tee .cache/anvil-sandbox/cf.sv | grep -c "__cf(" && verilator --lint-only .cache/anvil-sandbox/cf.sv && echo CLEAN'`
- **source:** [`docs/knowledge/multi-gate-cone-function-emit.md`](docs/knowledge/multi-gate-cone-function-emit.md)

### multi-output-task-emit
_How ANVIL emits a multi-output `task automatic` — the `multi_output_task_emit_prob` co-supported-group emit-projection (k>=2)_

- **answers:** how do I make ANVIL emit a multi-output task | how do I turn on multi_output_task_emit_prob | how do I get ANVIL to co-emit several gates in one task with multiple outputs | how is the multi-output task different from the single-gate task_emit surface | which gates get co-emitted as one task | can a multi-output task have more than two outputs | how many outputs can a multi-output task have | what is the multi-output task group size cap | why must the grouped gates share a non-constant operand | why must the grouped gates be fan-in-independent | what is connected co-support | what is the co-supported sink | what is num_emitted_multi_output_tasks | what does tool_matrix --multi-output-task-gate prove | how is the multi-output task emit surface proven downstream-clean | where is multi-output task emission implemented | does multi-output task emission change the emitted RTL behaviour | what is the __mt detection token
- **date:** 2026-06-22 · **status:** current
- **evidence:** `src/ir/multi_output_task_emit.rs (.12b.1 pair + .13b wider k>2 groups — annotate_multi_output_task_groups one-roll-per-leader + greedy partner extension, MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS=8, connected_co_support, independent_of_all, shares_nonconst_operand, in_fanin bounded backward DFS); src/config.rs (multi_output_task_emit_prob + the --multi-output-task-emit-prob CLI flag); src/gen/mod.rs (generate_module + generate_design rolls, run after task_emit before cone_function); src/ir/cone_function_emit.rs (sibling_marked extended to exclude members); src/emit/sv.rs (k-agnostic multi-output task decl/call section + multi_output_task_params/render_multi_output_task_decl/render_multi_output_task_call reusing render_cone_gate_expr with an empty interior_set + the per-gate passthrough); src/metrics.rs (num_emitted_multi_output_tasks = groups.len(), valid for any k); src/introspect/mod.rs (SCHEMA_VERSION 1.14); src/bin/tool_matrix.rs (--multi-output-task-gate, ScenarioSet::MultiOutputTaskSweep, ModuleReport.emitted_multi_output_task, saw_multi_output_task_emit); book/src/structured-emission.md; docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md; anvil-mo-k3-gate-r1/tool_matrix_report.json (k=3 group present)`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && cargo run --quiet -- --seed 3 --dump-config > .cache/anvil-sandbox/c.json && python3 -c "import json;c=json.load(open(\".cache/anvil-sandbox/c.json\"));c.update({\"multi_output_task_emit_prob\":1.0,\"flop_prob\":0.0,\"constant_prob\":0.0,\"terminal_reuse_prob\":0.9,\"min_inputs\":3,\"max_inputs\":3,\"min_outputs\":2,\"max_outputs\":2,\"min_width\":4,\"max_width\":4,\"max_depth\":1});json.dump(c,open(\".cache/anvil-sandbox/mt.json\",\"w\"))" && cargo run --quiet -- --seed 3 --config .cache/anvil-sandbox/mt.json | tee .cache/anvil-sandbox/mt.sv | grep -c "__mt(" && verilator --lint-only .cache/anvil-sandbox/mt.sv && echo CLEAN'`
- **source:** [`docs/knowledge/multi-output-task-emit.md`](docs/knowledge/multi-output-task-emit.md)

### mux-if-emit
_How ANVIL emits a procedural `if`/`else` — the `mux_if_emit_prob` `always_comb` projection of a 2:1 `Mux`_

- **answers:** how do I make ANVIL emit a procedural if/else | how do I turn on mux_if_emit_prob | how do I get ANVIL to emit an always_comb if else block | how do I render a mux as a procedural conditional instead of a ternary | can ANVIL emit a 2:1 mux as an if/else statement | which gates become a procedural if/else | how is the procedural if/else different from CaseMux / casez | what is the seventh structured emission surface | what is num_emitted_mux_if_blocks | what does tool_matrix --mux-if-gate prove | how is the mux-if emit surface proven downstream-clean | where is procedural if/else emission implemented | does procedural if/else emission change the emitted RTL behaviour | what is the __cv detection token | why does the mux-if gate force comb_mux_encoding_prob
- **date:** 2026-06-22 · **status:** current
- **evidence:** `src/ir/mux_if_emit.rs (annotate_mux_if_gates — the GateOp::Mux candidate predicate excluding all six sibling marks, run last; gate_qualifies; collect-then-roll one gen_bool per candidate); src/config.rs (mux_if_emit_prob + the --mux-if-emit-prob CLI flag); src/main.rs (the flag overlay); src/gen/mod.rs (generate_module + generate_design rolls, run after cone_function); src/ir/types.rs (Module.mux_if_gates: BTreeSet<NodeId>); src/emit/sv.rs (the procedural-block section — logic [w-1:0] <wire>__cv; + always_comb if/else over node_ref operand refs + the gate-assign-loop <wire>__cv passthrough); src/metrics.rs (num_emitted_mux_if_blocks = m.mux_if_gates.len()); src/introspect/mod.rs (SCHEMA_VERSION 1.15); src/bin/tool_matrix.rs (--mux-if-gate, ScenarioSet::MuxIfSweep, mux_if_focus_config, ModuleReport.emitted_mux_if, saw_mux_if_emit); book/src/structured-emission.md; docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md; anvil-mux-if-gate-r1/tool_matrix_report.json (12/12 modules emit a __cv block / 215 blocks)`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && cargo run --quiet -- --seed 1 --dump-config > .cache/anvil-sandbox/c.json && python3 -c "import json;c=json.load(open(\".cache/anvil-sandbox/c.json\"));c.update({\"mux_if_emit_prob\":1.0,\"flop_prob\":0.0,\"constant_prob\":0.0,\"comb_mux_prob\":1.0,\"comb_mux_encoding_prob\":1.0,\"min_inputs\":3,\"max_inputs\":3,\"min_outputs\":1,\"max_outputs\":1,\"min_width\":4,\"max_width\":4,\"max_depth\":1,\"min_mux_arms\":2,\"max_mux_arms\":2});json.dump(c,open(\".cache/anvil-sandbox/mi.json\",\"w\"))" && cargo run --quiet -- --seed 1 --config .cache/anvil-sandbox/mi.json | tee .cache/anvil-sandbox/mi.sv | grep -c "__cv" && iverilog -g2012 -o .cache/anvil-sandbox/mi.vvp .cache/anvil-sandbox/mi.sv && echo CLEAN'`
- **source:** [`docs/knowledge/mux-if-emit.md`](docs/knowledge/mux-if-emit.md)

### n-flop-cdc-synchronizer
_N-flop CDC synchronizer is config-selectable_

- **answers:** can ANVIL generate N-flop CDC synchronizers | what does cdc_synchronizer_stages do | how can ANVIL prove a 3-flop CDC synchronizer was generated | does ANVIL generate async FIFOs or pulse synchronizers
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/gen/multi_clock.rs; src/config.rs; src/metrics.rs; src/bin/tool_matrix.rs; book/src/sequential.md; book/src/knobs.md`
- **source:** [`docs/knowledge/n-flop-cdc-synchronizer.md`](docs/knowledge/n-flop-cdc-synchronizer.md)

### negative-control-carrier-is-the-mutation
_The carrier is the **mutation**, not the control — prefer a mutation form that *cannot* silently no-op (R1), and where a textual substitution is unavoidable use a helper whose `apply` step refuses a zero-count substitution (R2); a doctrine check is **structurally disqualified**, because the only commit-visible trace is the author's own prose claim_

- **answers:** how do I stop a negative control passing on a sabotage that never applied | should proving the sabotage landed be a doctrine check | why is there no check that a negative control asserted its mutation | what is the right way to sabotage a file for a negative control | my sed or perl mutation may not have matched, how do I know | why does sed exit 0 when the pattern did not match | which mutation forms do not need a landing assertion | can a helper script make people run negative controls correctly | where should a negative-control mutation helper live | is a TOOLBOX entry enough to enforce a control practice
- **date:** 2026-08-01 · **status:** accepted
- **evidence:** `docs/tasks/NEGATIVE-CONTROL-HARNESS.md (`.1`'s measurement — 39 leaf-episodes, leg 3 visibly reported in 2, the 27-vs-2 revert/mutation asymmetry, and the shipped-control census); docs/decisions/0033-shadow-enumeration-classification.md (b) (the R1→R4 repair ladder this decision applies); DOCTRINE_ENFORCEMENT.md §6.1 (a box is EARNED, not ticked — why a prose-reading check is disqualified) and §7 (E1 discovery is not enforcement); src/ir/knob_roll.rs (the control that cannot ship, kept as prose)`
- **reverify:** `printf 'alpha\\n' > /dev/null; f=$(mktemp); printf 'alpha\\n' > \"$f\"; perl -pi -e 's/NOMATCH/x/' \"$f\"; echo \"non-matching substitution exit=$?\"   # 0 — indistinguishable from a matching one; then: perl -pi -e 'BEGIN{$c=0} $c+=s/NOMATCH/x/g; END{exit($c?0:9)}' \"$f\"; echo \"count-asserting exit=$?\"   # 9. The census behind the decision is docs/tasks/NEGATIVE-CONTROL-HARNESS.md 'The measurement'.`
- **source:** [`docs/decisions/0047-negative-control-carrier-is-the-mutation.md`](docs/decisions/0047-negative-control-carrier-is-the-mutation.md)

### negative-control-must-be-able-to-fail
_Check that a negative control **can** fail before trusting that it did — three passed on the first try and all three were too weak — and recognise `e3b0c44298fc…` on sight: it is the SHA-256 of the empty string_

- **answers:** how do I know my negative control actually proves anything | my control passed on the first try is that suspicious | what is e3b0c44298fc | two hashes matched but did the comparison compare anything | why did a byte-identity check pass when the run had errored | does hashing stdout capture --metrics or --trace output | is asserting the length of a hash a real assertion | one half of my compound assertion is real, does that make the row real
- **date:** 2026-07-31 · **status:** current
- **evidence:** `docs/tasks/COVERAGE-STEERED-GENERATION.md (`.6` — three controls that passed and were all too weak); docs/decisions/0033-shadow-enumeration-classification.md (b) (the both-directions control requirement); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md (`.27` — a hash-length leg that is 42 for every input, beside a real leg in one assertion)`
- **reverify:** ``python3 scripts/pinned_git_tally_census.py   # the candidate set the .27 site left: 7 files, and scripts/control_task_index.py is not among them. Then: python3 scripts/control_task_index.py   # 26 rows, 0 failed — row B now asserts only the byte-identical-renders claim its description always stated.``
- **source:** [`docs/knowledge/negative-control-must-be-able-to-fail.md`](docs/knowledge/negative-control-must-be-able-to-fail.md)

### never-parse-a-formatter-for-a-semantic-set
_Never parse a **formatter's** output for a semantic set — an extractor read 7 of 8 steering categories for its whole life because `rustfmt` wrapped the one match arm whose pattern got long enough, and it degrades exactly when the set **grows**_

- **answers:** why did my extractor silently miss one enum variant | is it safe to grep rustfmt output for a match arm | why did a doctrine check pass while a category was missing | what count floor should an extractor have | why is a one-directional coverage check a silent exemption | does grep -E want {0,1} or escaped braces | difference between ERE and BRE interval syntax in this repo
- **date:** 2026-07-31 · **status:** current
- **evidence:** `docs/tasks/PARITY-EXTRACTOR-ARM-SHAPE-GAP.md (the 7-of-8 measurement across all six extractors); docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md`
- **reverify:** `bash scripts/check_enumeration_parity.sh`
- **source:** [`docs/knowledge/never-parse-a-formatter-for-a-semantic-set.md`](docs/knowledge/never-parse-a-formatter-for-a-semantic-set.md)

### one-steering-aware-knob-roll-primitive
_There is exactly **one** knob-roll primitive, and it is steering-aware; a second hand-rolled primitive in the hierarchy planner made the whole `hierarchy` steering category a measured silent no-op_

- **answers:** why does --steer hierarchy do nothing | why does --steer hierarchy_sibling_route_prob not change anvil output | which ANVIL knobs are actually reachable by coverage steering | is every KnobId roll steered by SteeringConfig | where is ANVIL's knob-roll primitive | how does anvil stop a second knob-roll primitive from being written | why did the coverage-steering survey miss the hierarchy rolls | how do you find every knob-roll site in anvil | is hierarchy_parent_flop_prob steerable | what does knob_rolls.record mean and who may call it | where does anvil apply the coverage steering multiplier | how do I add a new steerable knob to anvil | why can I not call KnobRollCounters::record | how do I check that a steer actually changed generation
- **date:** 2026-07-30 · **status:** delivered
- **evidence:** `src/ir/knob_roll.rs (the SHIPPED single primitive `roll_knob_into` + the private `KnobRollCounters::record` — the R2 guard); src/gen/mod.rs (`Generator::roll_knob`, the crate-wide shim); src/gen/cone.rs (`roll_knob`, now a free-function alias over it); src/gen/hierarchy.rs (seven inline `g.roll_knob(m, KnobId::…, prob)` decision sites — the seven `roll_hierarchy_*` helpers are deleted); src/config.rs (`SteeringConfig::effective_prob` — the multiplier the deleted helpers never called); src/ir/types.rs (`KnobId::all` — the 22-knob universe); tests/pipeline.rs (`steering_shifts_hierarchy_category_construct_distribution`, per-knob + both weight directions; `neutral_hierarchy_steering_is_byte_identical_on_designs`); docs/tasks/COVERAGE-STEERED-GENERATION.md "Implementation Notes" (the `.1` survey claim "All 31 steerable rolls funnel through one function … No call site changes" — false when written, preserved unedited as layer-B history); measured probes reproducible from the commands in Context §2`
- **reverify:** `cargo run --release -- --seed 42 --hierarchy-depth 1 --num-leaf-modules 2 --num-child-instances 6 --flop-prob 0.0 --hierarchy-sibling-route-prob 0.3 --hierarchy-child-input-cone-prob 0.3 --steer hierarchy=9.0 --introspect   # coverage_readout.knob_fire_rates.hierarchy_child_input_cone_prob must read 5/5 (it read 0/5 before .3b); drop --steer and it reads 0/5`
- **source:** [`docs/decisions/0034-one-steering-aware-knob-roll-primitive.md`](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md)

### overflow-destination-classification-and-the-unmeasured-axis
_Overflow destinations are classified in **three** kinds — bounded-by-contract, bounded-in-kind-but-not-in-size, and append-only record — and the pressure a cap redirects lands not only on a neighbouring **surface** but on the neighbouring **axis of the capped file itself**, which is where `MEMORY.md` is now **1.65× README's byte cap** at exactly 50 of 50 lines_

- **answers:** which live docs may be size-capped and which must never be | why can USER_GUIDE.md or the book not be given a size cap | is MEMORY.md within its size limit | why is a line cap alone not enough | how do I derive a cap for a live doc instead of fitting it to current size | what is a bounded-in-kind surface | does counting distinct dates in a file tell you whether it is a log or a status view | why is the README routing hint missing CHANGES.md and DEVELOPMENT_NOTES.md | do ANVIL's two routing tables disagree and is that a bug | what is a mixed surface and how is it repaired | where did the growth go after README.md was capped | how much of MEMORY.md is layer-C content
- **date:** 2026-07-31 · **status:** accepted
- **evidence:** `scripts/check_readme_growth.sh:52 (BYTE_CAP=12288), :61-70 (the routing hint — 7 destinations, all inside note strings); scripts/check_memory_architecture.sh:10 (MEMORY_POINTER_LINE_CAP=50, no byte cap); README.md "## Where content goes" (6 rows); README_POLICY.md:29-32 (the append-only exemption and "USER_GUIDE.md's length is its purpose"); MEMORY_ARCHITECTURE.md §6 (one screen; "if it exceeds the cap, information is in the wrong layer"); docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md (.1's audit at 43aad06, §6 the PGEN mixed-surface measurement); docs/decisions/0036-readme-landing-page-restoration.md §(c) (caps derived, both axes, prose density is the hidden variable); docs/decisions/0031-ssd-volume-exclusivity.md; docs/decisions/0033-shadow-enumeration-classification.md test (2); docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md rule (a). All sizes re-measured 2026-07-31 at e4b4fd5.`
- **reverify:** `printf '%s %s %s\\n' \"$(wc -l < MEMORY.md)\" \"$(wc -c < MEMORY.md)\" \"$(( $(wc -c < MEMORY.md) / $(wc -l < MEMORY.md) ))\"  -> lines / bytes / bytes-per-line; the line cap is 50 (scripts/check_memory_architecture.sh:10) and README's byte cap is 12288 (scripts/check_readme_growth.sh:52)`
- **source:** [`docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md`](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md)

### owner-standing-directives-recorded-in-layer-c
_The owner's standing directives are **recorded here**, in layer C, not in the resume pointer — thirteen citations across nine decision records pointed at `MEMORY.md`, which is overwrite-only with a hard cap, so the directive that says *"if you just record it in `MEMORY.md` it will be lost there"* was itself parked in `MEMORY.md`_

- **answers:** what are the owner's standing directives for this project | must every defect be owned by a task tree | should I ask the owner or decide autonomously | what does DECIDE DON'T ASK mean and when do I escalate anyway | when am I allowed to stop and ask the owner a question | is it enough to record a finding in MEMORY.md | where is the owner directive that a defect is only handled if a task-tree owns it | may an agent delete or migrate ~/Documents/github | which directories are excluded from every audit | where do the standing directives live now that MEMORY.md points at them | why is a directive not recorded in the resume pointer | how often should I push to the remote | what is the push cadence for this project | how many unpushed commits are acceptable | should I push after every commit or after a batch | is the push cadence mechanically enforced | how do I surface a decision I have already made | should I offer to reverse a decision I already decided | is your call a valid callout label | does DECIDE DONT ASK apply to how I report as well as what I choose | am I qualified to make this scope call
- **date:** 2026-07-31 · **status:** accepted
- **evidence:** `MEMORY.md (the pre-move text, verbatim below; measured 2,696 B across 9 lines at e4b4fd5); docs/decisions/0032-emit-surface-interaction-gate.md:440 and 0035:324 (two of the four records citing "`MEMORY.md` standing directives, `2026-07-30`"); docs/decisions/0033-shadow-enumeration-classification.md:405 and 0034:373 (the "Owner doctrine" citations); MEMORY_ARCHITECTURE.md §3 (layer A is overwritten each update with a hard size cap) and §6; docs/decisions/0031-ssd-volume-exclusivity.md (the four directives that were ALREADY recorded in layer C and are pointed at rather than restated); docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md §4 (the measurement that 65 % of MEMORY.md is layer-C content). Counts re-derived 2026-07-31 at 85e4b7f.`
- **reverify:** `git grep -lE \"DECIDE, DON'T ASK|DEFECT IS ONLY HANDLED\" -- docs/decisions/ | wc -l  -> the records that cite these directives; before this record they cited MEMORY.md, an overwrite-only file with a hard line cap`
- **source:** [`docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md`](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md)

### paragraph-split-can-cut-a-sentence-in-half
_A paragraph splitter that breaks **before** the sentence-final token cuts a sentence in half — and every instrument in the kit either cannot see it or **rewards** it_

- **answers:** my rendered paragraph starts mid-sentence | a book paragraph ends with a dangling word and the next one starts lowercase | the word-identity proof passed but the prose is broken | how do I check a whitespace-only book edit did not split a sentence | why did the prose census not catch a bad paragraph break | is a smaller worst-block number always an improvement | what proof is missing when I insert blank lines into markdown | mdbook build exits 0 on a paragraph break inside a sentence
- **date:** 2026-08-02 · **status:** current
- **evidence:** `docs/tasks/BOOK-PARAGRAPH-BLOBS.md (`.3b` Findings — the four breaks `.1` shipped, and the 4-of-2,181 census that bounded them); git show df7bc6e -- book/src/architecture.md (the four `+` hunks that introduced them)`
- **reverify:** `python3 - <<'PY'  # 0 = clean; any hit is a break inside a sentence\nimport re,pathlib\nbad=0\nfor p in sorted(pathlib.Path('book/src').rglob('*.md')):\n    L=p.read_text().splitlines()\n    for i,l in enumerate(L):\n        if l.strip() or i==0 or i+1>=len(L): continue\n        b,a=L[i-1].rstrip(),L[i+1]\n        if b and a and not re.search(r'[.!?:;][\\\"'`)\\]]*$',b) and not re.match(r'^\\s*([A-Z0-9`*_\\[(|#>-]|$)',a):\n            print(f'{p}:{i}'); bad+=1\nprint('breaks inside a sentence:',bad)\nPY`
- **source:** [`docs/knowledge/paragraph-split-can-cut-a-sentence-in-half.md`](docs/knowledge/paragraph-split-can-cut-a-sentence-in-half.md)

### pgen-first-contact-parser-gap
_First-contact consumer result: ANVIL output exposed a missing case/endcase production in PGEN's parser within minutes_

- **answers:** has ANVIL found a real bug in a downstream consumer | did ANVIL find a parser bug | what did PGEN find with ANVIL | is there evidence ANVIL exposes real tool gaps | case endcase missing from a consumer grammar | who consumes the microdesign and frontend lanes
- **date:** 2026-07-29 · **status:** current
- **evidence:** `Owner-relayed consumer report (2026-07-29), recorded in docs/tasks/BOOK-LANE-COVERAGE.md; the reproducer lives in PGEN's repository (grammars/rtl_frontend.ebnf), not in this one`
- **source:** [`docs/knowledge/pgen-first-contact-parser-gap.md`](docs/knowledge/pgen-first-contact-parser-gap.md)

### plain-yaml-scalar-cannot-hold-colon-space
_A plain (unquoted) YAML scalar may not contain `": "` — so an ordinary one-line `run: echo "… clean: no …"` aborts the whole workflow document, and GitHub's only tell is that it lists the workflow by its **path** instead of its `name:`_

- **answers:** why does my github actions workflow show zero jobs | why did my workflow never run | what does 'mapping values are not allowed in this context' mean | why is my workflow listed by filename instead of its name in the actions API | can a yaml run: step contain a colon | how do I write a shell echo with a colon in a workflow step | how do I check a github workflow file parses without pushing | does anything in this repo parse .github/workflows | what is WORKFLOW-PARSE | python3 has no pyyaml, what do I use to parse yaml here | how long can a broken CI workflow go unnoticed
- **date:** 2026-08-12 · **status:** current
- **evidence:** `docs/tasks/CI-GATE-HEALTH.md (`.1` root-caused it from the workflows API and a parser rather than by eye; `.2` repaired it and negative-controlled the repair; `.7` gated the class); scripts/check_workflow_parse.sh; scripts/control_workflow_parse.sh (13-row constructed-fixture control, whose first row replays this exact defect)`
- **reverify:** `bash scripts/check_workflow_parse.sh   # every tracked workflow + composite action parses and carries a mapping document; bash scripts/control_workflow_parse.sh proves it can fire`
- **source:** [`docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md`](docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md)

### post-phase-followup-frontier-closed
_The five 2026-06-05 post-phase follow-up trees are closed_

- **answers:** are the five post-phase follow-up trees still active | what roadmap work remains after the five follow-up bullets | is SIGNOFF-SURFACE-EXPANSION closed | what is the current post-phase frontier | which follow-up task trees were exhausted on 2026-06-05
- **date:** 2026-06-05 · **status:** current
- **evidence:** `docs/TASK_TREE.md; docs/tasks/SIGNOFF-SURFACE-EXPANSION.md; ROADMAP.md; CODEBASE_ANALYSIS.md`
- **source:** [`docs/knowledge/post-phase-followup-frontier-closed.md`](docs/knowledge/post-phase-followup-frontier-closed.md)

### practice-survives-as-a-by-product-not-by-a-gate
_A practice survives where its output is a **by-product of work the author is already forced to do** — a gate is one way to force that, not the variable itself; measured against five *equally ungated* sections that split 100 %/94 %/94 % vs 64 %/50 %_

- **answers:** does a practice erode when no gate watches it | why did this checklist item decay when that one did not | should I add a gate to stop a practice eroding | what predicts whether an ungated practice stays healthy | why do some unobserved practices stay at 100 percent | how do I test whether a rule about process actually predicts anything | is a self-ticked checklist box observed | what is the difference between an eroding practice and a stale specification | how do I pick the denominator for a practice audit | can I use the complement of the doctrine registry as a candidate set
- **date:** 2026-08-02 · **status:** current
- **evidence:** `docs/tasks/UNGATED-PRACTICE-AUDIT.md (`.1`'s measurement — a 20-obligation denominator derived by recorded command from `COMMIT.md`'s checklist, five classes, 811 commits / 698 `CHANGES.md` entries (that file retired at 0053; retrievable via docs/archive/changes-md.md) / a 250-commit `MEMORY.md` hash trace, plus the gated control group); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (the R1-over-R2 ladder this refinement generalises); DOCTRINE_ENFORCEMENT.md §6.1 (a box is EARNED, not ticked) and §9 (honest limits)`
- **reverify:** `awk '/^## Non-negotiable pre-commit checklist$/{f=1;next} /^## /{f=0} f && /^[0-9]+\\. \\*\\*/' COMMIT.md   # the 12 items the denominator derives from (still 12 after decision 0053; item 2's subject moved from CHANGES.md to the owning task leaf). The CHANGES.md template half of the original scoring is no longer re-derivable from the tree — CHANGES.md was retired at 0053 — so re-score it at the commit it was measured: git show 614ad7e:CHANGES.md | awk '/^## /{n++} n<=50 && /^\\*\\*(Why|Impact)/' | wc -l   # vs entries 401-500.`
- **source:** [`docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md`](docs/knowledge/practice-survives-as-a-by-product-not-by-a-gate.md)

### probability-is-priority-under-mutual-exclusion
_Under mutual exclusion with a fixed pass order, a probability knob is **priority**, not intensity — setting nine emit probabilities to `1.0` makes the second pass claim every gate and five later surfaces emit **zero**_

- **answers:** why does structured-emission-max emit only one surface | why did setting every emit probability to 1.0 reduce diversity | how should mutually exclusive emit probabilities be calibrated | what value maximises the least represented emission surface | what probability should a new structured-emission surface get | are max coverage and max diversity the same thing
- **date:** 2026-07-30 · **status:** current
- **evidence:** `docs/decisions/0032-emit-surface-interaction-gate.md (the full measurement and the max-min calibration); src/config.rs (`presets()`; the preset-covers-every-surface drift test)`
- **reverify:** `cargo run -- --seed 42 --profile structured-emission-max --metrics`
- **source:** [`docs/knowledge/probability-is-priority-under-mutual-exclusion.md`](docs/knowledge/probability-is-priority-under-mutual-exclusion.md)

### readme-landing-page-restoration
_The README is restored to a landing page by **deletion, not relocation** — 92 % of it is a lossy précis of content that already lives in `docs/decisions/`, `docs/evidence/` and `USER_GUIDE.md`; a *generated* CLI reference is rejected because the SCHEMA-DERIVED one already exists_

- **answers:** why is ANVIL's README so long | where should new CLI documentation go | should ANVIL generate its CLI reference | what belongs in the ANVIL README | what are the README line and byte caps | where did Current CLI truth go | how is the README growth guard enforced | why was a generated CLI reference rejected
- **date:** 2026-07-30 · **status:** accepted
- **evidence:** `README.md (measured 2026-07-30 at HEAD `fcb9e58`: 1771 lines / 122,767 bytes; per-section table in Context §1); ../fsmgen/README_POLICY.md (the owner-provided policy, CLAUDE.md §14); docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md (the SCHEMA-DERIVED knob catalog that already is the machine-readable CLI truth); docs/decisions/0030-durable-closure-evidence-citations.md (`docs/evidence/`, the home for the banked tallies); docs/decisions/0033-shadow-enumeration-classification.md (the repair ladder this applies); measured duplication probe in Context §3`
- **source:** [`docs/decisions/0036-readme-landing-page-restoration.md`](docs/decisions/0036-readme-landing-page-restoration.md)

### reference-cache-stays-untracked-public-repo
_The local LRM cache is **never** tracked — `rdje/anvil` is a **public** repo and the material is `Copyright © 2024 IEEE. All rights reserved.`; under [`0031`](0031-ssd-volume-exclusivity.md)'s no-history-rewrite rule a mistaken commit would be **permanent**_

- **answers:** may I commit the SystemVerilog LRM into the repo | why is .cache/local-references not tracked | is the anvil repository public or private | can I git add -f the reference cache | how do I make the LRM durable without committing it | what may I cite from the LRM cache in a tracked file | why can a mistaken commit not simply be removed from this repo
- **date:** 2026-08-01 · **status:** accepted
- **evidence:** `measured 2026-08-01 — gh reported {\"isPrivate\":false,\"visibility\":\"PUBLIC\"}; the cache is 6,721,089 bytes across 118 Markdown files; section-1-overview.md of the 2023 edition carries 'Copyright (c) 2024 IEEE' and 'All rights reserved'; .gitignore:19 already excludes .cache/`
- **reverify:** `gh repo view rdje/anvil --json visibility  ->  PUBLIC ; git check-ignore -v .cache/local-references/sv/README.md  ->  matched by .gitignore:19`
- **source:** [`docs/decisions/0043-reference-cache-stays-untracked-public-repo.md`](docs/decisions/0043-reference-cache-stays-untracked-public-repo.md)

### reset-defined-self-hold-flop-identity
_Exact reset-defined self-hold flops can merge_

- **answers:** can self-holding flops merge | what sequential coinductive flop class does ANVIL support | does ANVIL merge resetless self-hold flops | why does exact D equals own Q prove flop equality
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/ir/compact.rs; book/src/factorization.md; book/src/sequential.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/reset-defined-self-hold-flop-identity.md`](docs/knowledge/reset-defined-self-hold-flop-identity.md)

### resource-safe-validation
_Full-suite validation is resource-monitored and not mandatory for workflow-doc memory and retrieval leaves_

- **answers:** should I run the full cargo test suite for memory architecture docs | should I run the full cargo test suite for Knowledge Map docs | what RAM threshold stops a full suite | when is focused workflow validation enough
- **date:** 2026-06-04 · **status:** current
- **evidence:** `docs/decisions/0003-resource-safe-validation.md; COMMIT.md; MEMORY.md`
- **source:** [`docs/decisions/0003-resource-safe-validation.md`](docs/decisions/0003-resource-safe-validation.md)

### resume-pointer-holds-one-work-unit-not-a-roster
_The resume pointer holds **one** work unit, not a roster — `MEMORY.md`'s `active_work_unit` was a `0033` shadow of the active-tree set that had already silently drifted to **7 of 16**, and the repair is **R1 deletion**, never a generator_

- **answers:** should MEMORY.md list every active task tree | why does MEMORY.md name only one work unit | MEMORY.md keeps hitting its byte cap, what is actually growing | is the active_work_unit field a shadow enumeration | should I generate the MEMORY.md current-state block | where is the list of all active task trees | how do I free space in MEMORY.md without trimming prose | a tree is paused but its file says active, where should the pause live
- **date:** 2026-08-07 · **status:** accepted
- **evidence:** `docs/tasks/RESUME-POINTER-COMMIT-PATH-COUPLING.md (`.1`'s measurement — 7 named of 16 active, and the 6,071 -> 5,235 B effect); MEMORY_ARCHITECTURE.md §6 (the template this restores, which is singular) and §12 (hand-maintained current-state is a listed anti-pattern); docs/decisions/0033-shadow-enumeration-classification.md (the three-part test and the R1 repair ladder); docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md (a directive parked in layer A is queued for deletion — the lesson that recurred here)`
- **reverify:** `python3 -c \"import re,glob,os;m=[l for l in open('MEMORY.md') if l.startswith('- active_work_unit')][0];named=set(re.findall(r'\\`([A-Z][A-Z0-9-]{4,})\\`',m));auth={os.path.basename(f)[:-3] for f in glob.glob('docs/tasks/*.md') if re.search(r'^- Status: \\`active\\`',open(f).read(),re.M)};print('named in MEMORY.md:',len(named),'| active on disk:',len(auth),'| ONE work unit is correct, a roster is the shadow')\"   # before this decision: 7 named, 16 active, 9 silently missing and no gate noticed`
- **source:** [`docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md`](docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md)

### run-a-new-tool-against-real-output
_The fixture agrees with you; the tool does not — run a new instrument against **real** output before trusting it, because a hand-made fixture is shaped by the same assumption as the parser_

- **answers:** why did my new checker pass on fixtures and fail on real data | should I trust a tool that only ran against a fixture | why did a deriver report thousands of gaps for an empty array | how do I validate a new analysis tool
- **date:** 2026-07-30 · **status:** current
- **evidence:** `docs/tasks/DIFFERENTIAL-SIMULATION.md (`.3b.2` — two-space `input  logic`); docs/tasks/PHASE-7-ORACLE-MICRODESIGN.md (`.2c.2b.1` — `rem_euclid` vs `%`); docs/tasks/EVIDENCE-BANK-DURABILITY.md (`.5` — a deriver reporting 2907 gaps for an empty array)`
- **source:** [`docs/knowledge/run-a-new-tool-against-real-output.md`](docs/knowledge/run-a-new-tool-against-real-output.md)

### sandbox-clear-during-test-run
_Never clear `.cache/anvil-sandbox` while a test run is in flight — it deletes the running tests' working dirs AND their stdout/stderr capture files, so the failure arrives with **empty** output_

- **answers:** why did book_examples fail with empty output | a test failed but captured no stdout or stderr at all | is it safe to clear the anvil sandbox during a test run | where does ANVIL scratch actually live | what should I suspect when a failure has no output
- **date:** 2026-07-30 · **status:** current
- **evidence:** `src/paths.rs (`sandbox_root()` resolves all ANVIL scratch to `.cache/anvil-sandbox/`); docs/decisions/0031-ssd-volume-exclusivity.md (why scratch moved onto the repo volume)`
- **reverify:** `grep -n 'sandbox_root' src/paths.rs`
- **source:** [`docs/knowledge/sandbox-clear-during-test-run.md`](docs/knowledge/sandbox-clear-during-test-run.md)

### saturated-instrument-cannot-discriminate
_An instrument that is **already firing** on your carrier file cannot discriminate — it reports the same verdict whatever you do, so prove it is **silent before the mutation** or move the carrier to a file that still passes_

- **answers:** my proof fires no matter what I do to the file | is a negative control valid on a file the check already fails | why did my control fire before I mutated anything | how do I pick a carrier file for a negative control | the proof reports DIFF on a file I have not modified yet | my negative control passed but I am not sure it proved anything | what is a saturated instrument
- **date:** 2026-08-07 · **status:** current
- **evidence:** `TOOLBOX.md §7 ("A control on a file the proof is already firing on proves nothing — the instrument is SATURATED and fires whatever you do"); docs/tasks/BOOK-PARAGRAPH-BLOBS.md (`.3b` and `.3c` each hit this and had to move the carrier to a file that still passed cleanly); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (the three legs a control needs, of which this is the precondition on leg 1)`
- **reverify:** `scripts/prove_clauses_unchanged.py --ref HEAD book/src/*.md   # every file must print OK BEFORE any mutation. A file that already prints CLAUSES DIFFER is SATURATED: it will print the same after your sabotage, so it cannot serve as a control carrier. The silence check IS the reverify.`
- **source:** [`docs/knowledge/saturated-instrument-cannot-discriminate.md`](docs/knowledge/saturated-instrument-cannot-discriminate.md)

### semantic-introspection-analyze-tool
_ANVIL ships a pure MCP `analyze` tool that returns an output's combinational support cone (schema 1.3)_

- **answers:** how does an agent query a generated module's support cone over MCP | what does the anvil analyze MCP tool return | how do I ask what an ANVIL output depends on | what is the output_support query | what is a SupportCone | what is a DerivedAnalysisDocument | which introspection schema version adds the analyze surface | how does ANVIL address a flop D cone in analyze | what does analyze return for an unknown query or target | is the analyze MCP tool default-off and DUT byte-identical | where is the ANVIL support-cone analysis implemented | does ANVIL recurse through flops or child instances in a support cone | how does an agent ask what drives output Y over MCP
- **date:** 2026-06-16 · **status:** current
- **evidence:** `src/introspect/analyze.rs (DerivedAnalysis/SupportCone, module_support_cones/design_support_cones); src/introspect/mod.rs (DerivedAnalysisDocument, derived_analysis_document, SCHEMA_VERSION = 1.3); src/mcp/mod.rs (run_analyze tool + analyze_schema + analysis resource); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7); book/src/agent-mcp.md; docs/decisions/0011-semantic-introspection-derived-query-surface.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-analyze-tool.md`](docs/knowledge/semantic-introspection-analyze-tool.md)

### semantic-introspection-derived-query-surface
_ANVIL gains a first-class, MCP-queryable, SCHEMA-DERIVED derived-relation introspection API; the first query is the transitive support cone of an output_

- **answers:** can ANVIL answer derived queries about a generated artifact | what depends on input X in an ANVIL module | what is the support of output Y / what drives output Y | does ANVIL expose dependency cones over MCP | is there a deep semantic introspection query API | what is the SEMANTIC-INTROSPECTION-EXPANSION first query | does ANVIL have a behavioral oracle or shadow simulator | how does an agent query a generated module's structure semantically | what is the derived-analysis introspection section | how is deep semantic introspection kept SCHEMA-DERIVED | what is the anvil analyze MCP tool
- **date:** 2026-06-16 · **status:** accepted
- **evidence:** `docs/decisions/0011-semantic-introspection-derived-query-surface.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md; docs/decisions/0004-agent-introspection-mcp-lane.md; docs/decisions/0005-agent-mcp-expansion-surface.md; docs/AGENT_INTROSPECTION_SCHEMA.md; src/introspect/mod.rs; src/mcp/mod.rs; src/metrics.rs; src/ir/types.rs`
- **source:** [`docs/decisions/0011-semantic-introspection-derived-query-surface.md`](docs/decisions/0011-semantic-introspection-derived-query-surface.md)

### semantic-introspection-flop-dependencies
_ANVIL's analyze tool answers flop_dependencies — the register-to-register dependency graph (per flop its predecessors/successors + self-feedback flag, schema 1.18)_

- **answers:** how do an ANVIL module's registers feed each other | what is the flop_dependencies query | what is the register-to-register dependency graph in ANVIL | which flops does a flop depend on / drive | how do I find self-feedback registers (counters/accumulators) over MCP | what is a FlopDependencies | does ANVIL expose the flop / register dependency graph | which introspection schema version adds flop_dependencies | how does ANVIL compute flop dependencies | does flop_dependencies keep the other analyze queries byte-identical | how is a flop addressed in the analyze tool | what is depends_on_flops / driven_flops / self_dependent | the fifth analyze derived query kind
- **date:** 2026-06-23 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_FLOP_DEPENDENCIES, FlopDependencies, DerivedAnalysis.flop_dependencies, module_flop_dependencies/design_flop_dependencies, flop_dependencies_with); src/mcp/mod.rs (run_analyze flop_dependencies dispatch + analyze_schema enum); src/introspect/mod.rs (SCHEMA_VERSION = 1.18); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.17 -> 1.18 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-flop-dependencies.md`](docs/knowledge/semantic-introspection-flop-dependencies.md)

### semantic-introspection-flop-reset-provenance
_ANVIL's analyze tool answers flop_reset_provenance — per-flop reset/data provenance (schema 1.6)_

- **answers:** which flops are reset-defined vs data-driven in an ANVIL module | what is the flop_reset_provenance query | how do I ask a flop's reset kind or reset value over MCP | what is a FlopProvenance | does ANVIL expose per-flop reset provenance | how does ANVIL report a flop's mux kind or default behavior | which introspection schema version adds flop_reset_provenance | why is reset_value a string not a number | what does default_behavior zero vs hold mean for a flop | does the flop_reset_provenance surface keep the other queries byte-identical | how is a flop addressed in the analyze tool | what does analyze flop_reset_provenance return for a flopless module
- **date:** 2026-06-16 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_FLOP_RESET_PROVENANCE, FlopProvenance, DerivedAnalysis.flop_provenance, module_flop_provenance/design_flop_provenance); src/mcp/mod.rs (run_analyze flop_reset_provenance dispatch + analyze_schema enum); src/introspect/mod.rs (SCHEMA_VERSION = 1.6); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.5 -> 1.6 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-flop-reset-provenance.md`](docs/knowledge/semantic-introspection-flop-reset-provenance.md)

### semantic-introspection-fsm-provenance
_ANVIL's analyze tool answers fsm_provenance — per-generated-encoding-FSM provenance (shape + the support cone of its transition-select sel input, schema 1.20)_

- **answers:** what drives an ANVIL FSM's state transitions | what is the fsm_provenance query | how do I see what feeds an FSM's sel input over MCP | does ANVIL expose FSM provenance | what is an FsmProvenance | how does ANVIL open the opaque FsmOut leaf boundary | which introspection schema version adds fsm_provenance | how is an FSM addressed in the analyze tool | what is sel_support | does fsm_provenance report num_states / encoding / state_width / is_mealy | does fsm_provenance keep the other analyze queries byte-identical | does ANVIL report whether an FSM is Moore or Mealy over introspection | the seventh analyze derived query kind
- **date:** 2026-06-23 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_FSM_PROVENANCE, FsmProvenance, DerivedAnalysis.fsm_provenance, module_fsm_provenance/design_fsm_provenance, fsm_provenance_with); src/mcp/mod.rs (run_analyze fsm_provenance dispatch + analyze_schema enum); src/introspect/mod.rs (SCHEMA_VERSION = 1.20); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.19 -> 1.20 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-fsm-provenance.md`](docs/knowledge/semantic-introspection-fsm-provenance.md)

### semantic-introspection-input-reach
_ANVIL's analyze tool answers input_reach — the dual fan-out of the support cone (schema 1.5)_

- **answers:** what does input X reach in an ANVIL module | what is the input_reach query | how do I ask which outputs an input drives over MCP | what does a flop Q reach in an ANVIL design | what is the dual of the output support cone | what is a ReachResult | how does ANVIL compute input_reach | which introspection schema version adds input_reach | why is reach_results a separate vec from results | does the input_reach surface keep output_support byte-identical | how is a child-instance output addressed as a reach source | what does analyze input_reach return for an unknown source
- **date:** 2026-06-16 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_INPUT_REACH, ReachResult, DerivedAnalysis.reach_results, module_input_reach/design_input_reach); src/mcp/mod.rs (run_analyze input_reach dispatch + analyze_schema enum); src/introspect/mod.rs (SCHEMA_VERSION = 1.5); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.4 -> 1.5 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-input-reach.md`](docs/knowledge/semantic-introspection-input-reach.md)

### semantic-introspection-instance-input-bindings
_ANVIL's analyze tool answers instance_input_bindings — the parent node driving each child input port, the parent-side dual of instance_provenance (schema 1.24)_

- **answers:** what drives a child instance's input ports from the parent | what is the instance_input_bindings query | how do I see what the parent feeds each child input over MCP | what is an InstanceInputBindings | the parent-side dual of instance_provenance | which introspection schema version adds instance_input_bindings | the eleventh analyze derived query kind | how do I map a child input back to the parent node in ANVIL | how do I trace a signal across the module boundary with analyze | how is a child instance addressed in instance_input_bindings | does instance_input_bindings keep the other analyze queries byte-identical | why is the instance_input_bindings module variant non-degenerate
- **date:** 2026-06-24 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_INSTANCE_INPUT_BINDINGS, InstanceInputBindings, InstanceInputBinding, DerivedAnalysis.instance_input_bindings, module_instance_input_bindings/design_instance_input_bindings, instance_input_bindings_analysis, the cross-boundary binding proof instance_input_bindings_resolve_the_parent_driver_across_the_boundary + the non-degenerate module-variant proof); src/mcp/mod.rs (run_analyze instance_input_bindings dispatch + analyze_schema enum + the 2 mcp proofs); src/introspect/mod.rs (SCHEMA_VERSION = 1.24); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.23 -> 1.24 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-instance-input-bindings.md`](docs/knowledge/semantic-introspection-instance-input-bindings.md)

### semantic-introspection-instance-provenance
_ANVIL's analyze tool answers instance_provenance — per-child-instance descent into the child module's graph, the third opaque-leaf boundary-opener (schema 1.23, design-only)_

- **answers:** what drives a child instance's outputs inside the child module | what is the instance_provenance query | how do I open the opaque InstanceOutput leaf in ANVIL introspection | what is an InstanceProvenance | how do I see inside a child instance over MCP | which introspection schema version adds instance_provenance | why is instance_provenance design-only | which analyze query crosses the module boundary | the tenth analyze derived query kind | how is a child instance addressed in the analyze tool | does instance_provenance keep the other analyze queries byte-identical | the third opaque-leaf boundary-opener after memory_provenance and fsm_provenance
- **date:** 2026-06-24 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_INSTANCE_PROVENANCE, InstanceProvenance, DerivedAnalysis.instance_provenance, module_instance_provenance/design_instance_provenance, instance_provenance_analysis, instance_role_str, the cross-boundary descent proof instance_provenance_descends_into_the_child_module); src/mcp/mod.rs (run_analyze instance_provenance dispatch + analyze_schema enum + the 2 mcp proofs); src/introspect/mod.rs (SCHEMA_VERSION = 1.23); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.22 -> 1.23 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-instance-provenance.md`](docs/knowledge/semantic-introspection-instance-provenance.md)

### semantic-introspection-longest-path
_ANVIL's analyze tool answers longest_path — one representative longest combinational fan-in path per target, the witness for output_support's cone_depth (schema 1.25)_

- **answers:** what is the longest_path query | how do I see the deepest dependency chain of an output over MCP | what is the longest combinational fan-in path of a target in ANVIL | what realizes output_support's cone_depth | what is a LongestPath / PathStep | how do I get the ordered chain of gates between an output and a leaf | the twelfth analyze derived query kind | which introspection schema version adds longest_path | is longest_path a timing critical path | how is longest_path's path made deterministic / unique | does longest_path keep the other analyze queries byte-identical | how is a longest_path target addressed | the witness for cone_depth / the transitive complement to node_drivers
- **date:** 2026-06-24 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_LONGEST_PATH, LongestPath, PathStep, DerivedAnalysis.longest_path, module_longest_path/design_longest_path, longest_path_with, build_longest_path, node_depth, longest_path_analysis, the depth==cone_depth consistency proof longest_path_realizes_the_output_support_cone_depth + the deterministic tie-break proof longest_path_tie_break_picks_the_smallest_operand_id); src/mcp/mod.rs (run_analyze longest_path dispatch + analyze_schema enum + the 2 mcp proofs analyze_returns_longest_path_and_caches_it / analyze_longest_path_unknown_target_is_invalid_params); src/introspect/mod.rs (SCHEMA_VERSION = 1.25); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.24 -> 1.25 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-longest-path.md`](docs/knowledge/semantic-introspection-longest-path.md)

### semantic-introspection-memory-provenance
_ANVIL's analyze tool answers memory_provenance — per-inferrable-memory port provenance (shape + the support cone of each of its read/write address, write-data, write-enable ports, schema 1.19)_

- **answers:** what drives an ANVIL memory's read or write address | what is the memory_provenance query | how do I see what feeds a memory's write data or write enable over MCP | does ANVIL expose memory port provenance | what is a MemoryProvenance | how does ANVIL open the opaque MemRead leaf boundary | which introspection schema version adds memory_provenance | how is a memory addressed in the analyze tool | what is read_addr_support / write_addr_support / write_data_support / write_enable_support | does memory_provenance keep the other analyze queries byte-identical | does ANVIL report a memory's addr_width / data_width / kind / single_port | the sixth analyze derived query kind
- **date:** 2026-06-23 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_MEMORY_PROVENANCE, MemoryProvenance, DerivedAnalysis.memory_provenance, module_memory_provenance/design_memory_provenance, memory_provenance_with); src/mcp/mod.rs (run_analyze memory_provenance dispatch + analyze_schema enum); src/introspect/mod.rs (SCHEMA_VERSION = 1.19); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.18 -> 1.19 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-memory-provenance.md`](docs/knowledge/semantic-introspection-memory-provenance.md)

### semantic-introspection-module-reachability
_ANVIL's analyze tool answers module_reachability — which modules in a design are reachable from the top via the instance graph (schema 1.7)_

- **answers:** which modules in an ANVIL design are reachable from the top | what is the module_reachability query | how do I ask which modules are dead or unreachable over MCP | what is a ModuleReachability | does ANVIL expose the design module / instance graph | how deep is a module in the hierarchy / what is its depth from the top | what modules does a module instantiate | which introspection schema version adds module_reachability | how does ANVIL compute module reachability | does module_reachability keep the other analyze queries byte-identical | how is a module addressed in the analyze tool | what does analyze module_reachability return for a combinational DUT
- **date:** 2026-06-16 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_MODULE_REACHABILITY, ModuleReachability, DerivedAnalysis.module_reachability, design_module_reachability/module_module_reachability); src/mcp/mod.rs (run_analyze module_reachability dispatch + analyze_schema enum); src/introspect/mod.rs (SCHEMA_VERSION = 1.7); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.6 -> 1.7 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-module-reachability.md`](docs/knowledge/semantic-introspection-module-reachability.md)

### semantic-introspection-node-drivers
_ANVIL's analyze tool answers node_drivers — per-node immediate (1-hop) driver adjacency + each node's GateOp (schema 1.21)_

- **answers:** what immediately drives an ANVIL IR node | what is the node_drivers query | how do I walk the ANVIL gate graph one hop at a time over MCP | does ANVIL expose a node's GateOp over introspection | what is a NodeDrivers / NodeRef | how is an IR node addressed in the analyze tool | which introspection schema version adds node_drivers | how is node_drivers different from output_support | does node_drivers keep the operand order | does node_drivers keep the other analyze queries byte-identical | the eighth analyze derived query kind | what is the atomic node-level primitive under the support cone
- **date:** 2026-06-23 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_NODE_DRIVERS, NodeDrivers, NodeRef, DerivedAnalysis.node_drivers, module_node_drivers/design_node_drivers, node_drivers_with, node_kind_str/gate_op_str/node_ref_of); src/mcp/mod.rs (run_analyze node_drivers dispatch + analyze_schema enum); src/introspect/mod.rs (SCHEMA_VERSION = 1.21); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.20 -> 1.21 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-node-drivers.md`](docs/knowledge/semantic-introspection-node-drivers.md)

### semantic-introspection-node-reach
_ANVIL's analyze tool answers node_reach — a node's transitive combinational fan-OUT (the output ports + flop D cones it reaches), the transitive complement to node_readers (schema 1.26)_

- **answers:** what is the node_reach query | how do I see what a node ultimately drives over MCP | what is the transitive combinational fan-out of an IR node in ANVIL | which outputs and flops does a node reach | what is a NodeReach | the transitive complement to node_readers | the node-addressed generalization of input_reach | the thirteenth analyze derived query kind | which introspection schema version adds node_reach | how do I get the per-FSM or per-memory reach in ANVIL | does node_reach keep the other analyze queries byte-identical | how is a node_reach target addressed | why does node_reach stop at the register boundary | is node_reach consistent with input_reach
- **date:** 2026-06-24 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_NODE_REACH, NodeReach, DerivedAnalysis.node_reach, module_node_reach/design_node_reach, node_reach_with, node_reach_analysis, the consistency proof node_reach_matches_input_reach_for_each_input_node + the register-boundary proof node_reach_records_the_flop_d_sink_and_stops_at_the_register_boundary + the instance-input-only boundary proof node_reach_instance_input_only_node_reaches_nothing); src/mcp/mod.rs (run_analyze node_reach dispatch + analyze_schema enum + the 2 mcp proofs analyze_returns_node_reach_and_caches_it / analyze_node_reach_unknown_target_is_invalid_params); src/introspect/mod.rs (SCHEMA_VERSION = 1.26); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.25 -> 1.26 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-node-reach.md`](docs/knowledge/semantic-introspection-node-reach.md)

### semantic-introspection-node-readers
_ANVIL's analyze tool answers node_readers — per-node immediate (1-hop) reader adjacency, the exact transpose of node_drivers (schema 1.22)_

- **answers:** what immediately reads an ANVIL IR node | what is the node_readers query | what nodes consume an ANVIL IR node | how do I walk the ANVIL gate graph fan-out one hop at a time over MCP | what is a NodeReaders | how is node_readers different from node_drivers | is node_readers the transpose of node_drivers | which introspection schema version adds node_readers | how is an IR node's fan-out addressed in the analyze tool | does node_readers keep the other analyze queries byte-identical | the ninth analyze derived query kind | how do I walk the ANVIL construction DAG in either direction
- **date:** 2026-06-24 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_NODE_READERS, NodeReaders, DerivedAnalysis.node_readers, module_node_readers/design_node_readers, node_readers_with, the transpose proof node_readers_is_the_exact_transpose_of_node_drivers); src/mcp/mod.rs (run_analyze node_readers dispatch + analyze_schema enum + the 2 mcp proofs); src/introspect/mod.rs (SCHEMA_VERSION = 1.22); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.21 -> 1.22 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-node-readers.md`](docs/knowledge/semantic-introspection-node-readers.md)

### semantic-introspection-reach-path
_ANVIL's analyze tool answers reach_path — a node's longest combinational fan-OUT path to a boundary sink, the forward complement to longest_path / the path-witness for node_reach (schema 1.27)_

- **answers:** what is the reach_path query | how do I see the longest forward path a node drives over MCP | what is the longest combinational fan-out path of an IR node in ANVIL | show me the deepest gate chain a node drives | what is a ReachPath | the forward complement to longest_path | the path-witness for node_reach | the fourteenth analyze derived query kind | which introspection schema version adds reach_path | how is a reach_path sink addressed | does reach_path keep the other analyze queries byte-identical | is reach_path consistent with node_reach | why does reach_path stop at the register boundary | is reach_path a timing critical path
- **date:** 2026-06-24 · **status:** current
- **evidence:** `src/introspect/analyze.rs (QUERY_REACH_PATH, ReachPath, DerivedAnalysis.reach_path, module_reach_path/design_reach_path, reach_path_with, build_reach_path, gate_reach_height, drives_sink/pick_sink, reach_path_analysis, the consistency proof reach_path_realizes_node_reach_with_a_forward_chain + the register-boundary proof reach_path_records_the_flop_d_sink_and_stops_at_the_register_boundary + the longest-chain proof reach_path_picks_the_longest_chain_and_depth_equals_path_len + the tie-break proof reach_path_tie_break_is_smallest_reader_id); src/mcp/mod.rs (run_analyze reach_path dispatch + analyze_schema enum + the 2 mcp proofs analyze_returns_reach_path_and_caches_it / analyze_reach_path_unknown_target_is_invalid_params); src/introspect/mod.rs (SCHEMA_VERSION, which read 1.27 when this landed and advances with every later additive bump — read the const, never a number copied here); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.26 -> 1.27 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md`
- **reverify:** `cargo test --lib analyze`
- **source:** [`docs/knowledge/semantic-introspection-reach-path.md`](docs/knowledge/semantic-introspection-reach-path.md)

### semantic-proof-budget
_Bounded semantic proofs use support, node, and work budgets_

- **answers:** how many endpoint bits can semantic gate merge prove | why does the semantic proof stop at 12 bits | what is the egraph truth table budget | why do larger semantic cones fall back to structural proof
- **date:** 2026-06-05 · **status:** current
- **evidence:** `src/ir/compact.rs; book/src/factorization.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/semantic-proof-budget.md`](docs/knowledge/semantic-proof-budget.md)

### sequential-module-dedup
_Opt-in hierarchy_sequential_module_dedup merges whole sequentially-equivalent stateful leaf modules (default-off)_

- **answers:** what does hierarchy_sequential_module_dedup do | what does dedup_sequential_modules do | how do I merge sequentially-equivalent stateful modules | is hierarchy_sequential_module_dedup default-off | what does modules_sequentially_equivalent do | how does ANVIL prove two whole stateful leaf modules sequentially equivalent in code | what metric counts sequentially-duplicate module pairs | what is sequential_module_proof_signatures | what is num_sequentially_duplicate_module_pairs | which modules are excluded from sequential module dedup | what introspection schema version adds the sequential module proof metric
- **date:** 2026-06-16 · **status:** current
- **evidence:** `src/ir/dedup.rs (dedup_sequential_modules, group_sequentially_equivalent_modules); src/ir/compact.rs (modules_sequentially_equivalent, build_combined_module, bisimulation_partition); src/metrics.rs (sequential_module_proof_signatures, num_sequentially_duplicate_module_pairs); src/gen/mod.rs; book/src/factorization.md (§9b); book/src/hierarchy.md; docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md`
- **reverify:** `cargo test --lib sequential   (the proof + metric + bank tests); downstream bank: ANVIL_DUMP_SEQ_MODULE_SV=1 cargo test --lib sequential_dedup_merged_design_is_downstream_clean, split the dump per module, then lint with verilator --lint-only -Wall + yosys (both modes) + iverilog -g2012`
- **source:** [`docs/knowledge/sequential-module-dedup.md`](docs/knowledge/sequential-module-dedup.md)

### shadow-enumeration-classification
_A hand-maintained list is a **shadow enumeration** only if it is derivable, growth-coupled, and silent on omission — the three-question rule, the four standard repairs, and the honest verdict that the class is not mechanizable as a discovery doctrine_

- **answers:** how do I tell an authoritative enumeration from a shadow one | when must a hand-maintained list in anvil be derived or guarded | why are check_no_boot_volume_refs's allow-list and the EVIDENCE-CITATIONS §1 pin not shadow enumerations | what is the standard repair for a list that mirrors a growing set | is the shadow-enumeration defect class mechanizable as a registered doctrine | why does anvil not add a doctrine check that finds shadow enumerations | which hand-maintained lists in anvil are silent when they fall behind | how severe is a forgotten merge_coverage line | can a forgotten merge_coverage line make a tool_matrix gate report false coverage | why can omitting a gate flag from tool_matrix produce a gate that cannot fail | what guards Config::apply_cli_overrides against a forgotten knob | what is the model derived-expectation test in anvil
- **date:** 2026-07-30 · **status:** accepted
- **evidence:** `src/bin/tool_matrix.rs:70-231 (the `Cli` gate-flag fields — 15), :952-970 (`ScenarioSet` — 15 variants, compiler-enforced), :1136-1230 (`MatrixReport` gate fields — 15), :1490 (the `fail_on_coverage_gap`-gated `bail!`), :1526-1582 (`derive_run_plan` + the or-chain), :1584-1636 (`select_scenario_set` + the exclusivity sum), :642-800 (`CoverageSummary` — 149 fields), :8484-8720 (`merge_coverage` — 149 merged, 135 `|=` + 13 `.extend` + 1 `.max`, all monotone), :8938+ (`compute_coverage_gaps` — every gap is `if !coverage.saw_x`, 134 of 149 fields referenced); src/config.rs:1734 (`apply_cli_overrides` — 87 fields, unguarded), :2005 (`Overrides` — 87 fields), :2154 (`presets()` — authoritative), :2401 (`knob_catalog()`), :2664 (`knob_catalog_classifies_every_field` — the model derived test), :2569 (`structured_emission_max_preset_covers_every_non_version_gated_surface` — the second model); src/main.rs:1066 (`cli_overrides` — exhaustive struct literal, compiler-enforced); src/downstream/mod.rs:1080 (`ADAPTER_REGISTRY` — 5), src/mcp/mod.rs:278,303,327,458 (4 hardcoded adapter-id JSON-schema enums); scripts/check_doctrines.sh:30-38 (`DOCTRINES` — 6, authoritative, meta-checked) vs DOCTRINE_ENFORCEMENT.md §10 (6 rows, unguarded); book/src/SUMMARY.md (29 links) vs book/src/*.md (29 chapters + SUMMARY). All counts measured `2026-07-30`.`
- **source:** [`docs/decisions/0033-shadow-enumeration-classification.md`](docs/decisions/0033-shadow-enumeration-classification.md)

### signoff-automation-first-increment
_The first SIGNOFF-AUTOMATION-EXPANSION increment promotes unswept generator knobs into explicit matrix axes + coverage facts_

- **answers:** what is the first SIGNOFF-AUTOMATION-EXPANSION increment | why not add a formal or techmapping acceptance column first | which generator knobs are not yet swept by tool_matrix | how does ANVIL remove hidden bias from the adversarial knob sweep | are microdesign and frontend lanes run through the tool_matrix acceptance columns | what acceptance columns does tool_matrix run today | why does ANVIL not add a new downstream tool column as the first signoff increment | what is ROADMAP steering gap 3 about adversarial axis coverage
- **date:** 2026-06-15 · **status:** current
- **evidence:** `docs/decisions/0006-signoff-automation-first-increment.md; docs/tasks/SIGNOFF-AUTOMATION-EXPANSION.md; src/bin/tool_matrix.rs; src/downstream/mod.rs; ROADMAP.md`
- **source:** [`docs/decisions/0006-signoff-automation-first-increment.md`](docs/decisions/0006-signoff-automation-first-increment.md)

### signoff-knob-sweep-gate
_tool_matrix --signoff-knob-sweep-gate promotes four previously-unswept knobs into explicit axes with provable coverage facts_

- **answers:** what does tool_matrix --signoff-knob-sweep-gate do | which generator knobs does the signoff knob-sweep gate cover | how does ANVIL prove operand_duplication_rate fired | which metric proves mux_arm_duplication_rate fired | how does ANVIL prove aggregate_array_prob selected an array-packed aggregate | how does ANVIL prove a memory module and an FSM module in one design | what is num_operator_gates_with_duplicate_operands | which saw_* facts does the signoff knob-sweep gate require | why is the mux-arm-duplication scenario a single-module DUT not a wrapper design | where is the banked signoff knob-sweep report
- **date:** 2026-06-15 · **status:** current
- **evidence:** `src/bin/tool_matrix.rs (ScenarioSet::SignoffKnobSweep, build_signoff_knob_sweep_scenarios, compute_coverage_gaps); src/metrics.rs (num_operator_gates_with_duplicate_operands); DEVELOPMENT_NOTES.md (SIGNOFF-AUTOMATION-EXPANSION.2b); anvil-signoff-knob-sweep-r1/tool_matrix_report.json`
- **reverify:** `cargo run --release --bin tool_matrix -- --signoff-knob-sweep-gate --yosys-mode both --out .cache/anvil-sandbox/anvil-signoff-knob-sweep-check`
- **source:** [`docs/knowledge/signoff-knob-sweep-gate.md`](docs/knowledge/signoff-knob-sweep-gate.md)

### slang-adapter
_ANVIL has a slang elaboration acceptance adapter (the first fact-bearing downstream tool)_

- **answers:** does ANVIL have a slang column | does tool_matrix support slang | how do I run slang on ANVIL output | is slang a downstream tool in ANVIL | how do I add the slang elaboration acceptance column | can I select slang over the MCP tools arg | what is the first fact-bearing downstream adapter in ANVIL | how does ANVIL extract facts from slang --ast-json | what happens when slang is not installed
- **date:** 2026-06-21 · **status:** current
- **evidence:** `'cargo test --test slang_e2e   (portable: slang is a public selectable, fact-bearing adapter — supports_facts=true; the real-tool gate is #[ignore], skips green when slang is absent). Also: cargo run --bin tool_matrix -- --out .cache/anvil-sandbox/x --skip-verilator --skip-yosys --slang  ⇒  exits 0 with "slang pass/fail = 0/0" and no slang invocations when slang is absent (the friendly no-op).'`
- **source:** [`docs/knowledge/slang-adapter.md`](docs/knowledge/slang-adapter.md)

### ssd-volume-exclusivity
_ANVIL stores and references nothing on the boot volume — the SSD is the only project volume_

- **answers:** can ANVIL write to /tmp | where does ANVIL store its working data | is the boot volume allowed | can the project reference Macintosh HD | do CARGO_HOME and RUSTUP_HOME move to the SSD | why is ANVIL_SANDBOX_ROOT set | what volume must project data live on | is cross-volume access ever allowed | are shared $HOME stores a policy violation
- **date:** 2026-07-29 · **status:** current
- **evidence:** `docs/tasks/VOLUME-DATA-LOCALITY.md; src/paths.rs; CHANGES.md (retired at 0053; retrievable via docs/archive/changes-md.md)`
- **reverify:** `grep -rn 'temp_dir()' src/ tests/  → matches only src/paths.rs (the OS temp dir is named in exactly one place)`
- **source:** [`docs/decisions/0031-ssd-volume-exclusivity.md`](docs/decisions/0031-ssd-volume-exclusivity.md)

### steering-width-motif-and-emission-knobs
_Steering's **width** — the 16 motif and emit-projection knobs join the `KnobId` universe under two new categories (`motifs`, `emission`), routed through the one primitive so they gain telemetry and steerability together_

- **answers:** why can I not steer memory_prob or function_emit_prob | how do I add a new steerable knob to ANVIL | which ANVIL knobs are missing from the coverage readout | what are the ANVIL steering categories | does adding a KnobId change the introspection schema version | why does a default-off knob record zero attempts instead of zero fires | are operand_duplication_rate and mux_arm_duplication_rate steerable | what is library_prob | how many roll sites does an emit-projection knob have | how do I measure how often each structured-emission surface fires | what are the motifs and emission steering categories | how do I steer all nine emit-projection surfaces at once | why is emission a separate steering category from motifs | why is KnobId::all generated from a macro table | where is the authoritative list of ANVIL steerable knobs | when should a guard be removed instead of reinforced | why was the KnobId index() guard deleted
- **date:** 2026-07-30 · **status:** delivered
- **evidence:** `src/config.rs:1657-1729 (the 41-entry probability validation list — all 16 candidates are range-checked into [0,1], which is what makes the routing byte-identical); src/gen/module.rs:386-417 (the 4 module-level motif rolls) + src/gen/mod.rs:77-190,196-460 (the multi-clock / aggregate / 9 emit-projection call sites, each duplicated across `generate_module` and `generate_module_with_interface_profile`); src/ir/{soft_union,function_emit,generate_loop,task_emit,multi_output_task_emit,cone_function_emit,mux_if_emit,case_mux_if_emit,casez_mux_if_emit}.rs (the 9 `annotate_*(m, rng, prob)` signatures that must gain a `&SteeringConfig`); src/ir/knob_roll.rs (the one primitive, decision 0034); src/ir/types.rs (`KnobId::all` — the 22-entry list this widens to 38); docs/AGENT_INTROSPECTION_SCHEMA.md §6.8 (`coverage_readout` is a map, so widening its key set is data, not shape); DELIVERED by .4b.1 (7 motif knobs) + .4b.2 (9 emission knobs) + .4c (docs), on the guard .5 completed; SINCE .6 (2026-07-31, see the Resolution section) the knob universe lives in src/ir/knob_id.rs as ONE `knob_ids!` macro table that generates the enum + all() + name() + category(), so the `KnobId::all` list this decision widened no longer exists to be widened — a new knob is one row`
- **reverify:** `cargo run --release -- --seed 7 --profile structured-emission-max --introspect   # introspection.coverage_readout.knob_fire_rates must carry all 8 non-version-gated emission knobs, each ~0.25, under a single `emission` category; before .4b.2 it carried NONE. Then: cargo run --release -- --seed 7 --memory-prob 0.5 --introspect  # memory_prob under `motifs`; the readout was EMPTY before .4b.1. Then, for the .6 Resolution: for v in $(sed -n '/^knob_ids! {$/,/^}$/p' src/ir/knob_id.rs | sed -nE 's/^[[:space:]]*([A-Za-z0-9_]+)[[:space:]]*=>.*;$/\1/p'); do grep -c "\b$v\b" src/ir/knob_id.rs; done | sort -u   # must print exactly `1` — every variant name appears once in the file; the same loop against `git show 218277d:src/ir/knob_id.rs` prints `5``
- **source:** [`docs/decisions/0035-steering-width-motif-and-emission-knobs.md`](docs/decisions/0035-steering-width-motif-and-emission-knobs.md)

### structured-emission-eighth-surface-case-mux-priority-chain
_ANVIL's eighth richer-structured SV surface is a default-off, valid-by-construction procedural `always_comb` `if`/`else if` priority-chain emit-projection of a `CaseMux` gate_

- **answers:** what is the eighth STRUCTURED-EMISSION-EXPANSION surface | does ANVIL emit an if else if priority chain | can ANVIL render an N-way case as an if/else if chain | what does case_mux_if_emit_prob do | does ANVIL project a CaseMux to a procedural priority chain | can ANVIL emit a case statement as a chain of if else if | what structured SV surface comes after the procedural if/else mux | how does ANVIL emit an N-way priority mux | why an if/else if priority chain after the 2:1 mux if/else | is ANVIL case-mux priority-chain emission default-off and byte-identical
- **date:** 2026-06-22 · **status:** accepted
- **evidence:** `docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md (the procedural-conditional family this generalizes from the 2:1 Mux to the N-way CaseMux; it recorded the CaseMux -> if/else if priority chain as the .16+ follow-up); src/emit/sv.rs (the CaseMux gate renders today as `always_comb begin case (sel) W'dk: name = arm_k; default: name = WIDTH'h0; endcase end` at the structured-case block; the projection re-expresses exactly that case as an if/else if chain); docs/tasks/STRUCTURED-EMISSION-EXPANSION.md (the .16 leaf records the eighth surface); empirical tool-acceptance + simulation-equivalence probe this session (Verilator 5.046 -Wall accepts the if/else if priority chain warning-clean under --language 1800-2012/2017/2023; Yosys 0.64 synth -noabc clean [32 cells, no warnings] and abc -fast clean; iverilog -g2012 compiles; iverilog vvp proves the chain bit-equal to the parallel `case (sel) ... default` form over 20000 random vectors plus an exhaustive selector sweep -> EQUIV OK)`
- **source:** [`docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md`](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md)

### structured-emission-fifth-surface-cone-function
_ANVIL's fifth richer-structured SV surface is a default-off, valid-by-construction multi-gate-cone `function automatic` emit-projection of an existing combinational cone_

- **answers:** what is the fifth STRUCTURED-EMISSION-EXPANSION surface | does ANVIL emit a multi-statement function automatic | does ANVIL emit a function with local variables | can ANVIL wrap a whole combinational cone as one function | does ANVIL emit a function body with more than one statement | what structured SV surface comes after the wider-lane generate for | why a cone function over nested generate or a multi-output task | is the cone function default-off and byte-identical | how does ANVIL render a combinational cone as a function automatic | does cone_function_emit_prob change the default output
- **date:** 2026-06-17 · **status:** accepted
- **evidence:** `docs/decisions/0012-structured-emission-first-surface-combinational-function.md (the first surface — a SINGLE gate over its direct operands; the cone/slice-aware projection recorded there as a follow-up); docs/decisions/0013-structured-emission-second-surface-generate-loop.md; docs/decisions/0014-structured-emission-third-surface-combinational-task.md; docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md; docs/tasks/STRUCTURED-EMISSION-EXPANSION.md; src/ir/function_emit.rs (annotate_function_emit_gates + gate_qualifies — the single-gate predicate this deepens; positional params = the gate's DIRECT operands); src/emit/sv.rs (the <wire>__f function automatic decl/body/call rendering this extends to a multi-statement cone body); src/introspect/analyze.rs (output_support — the existing cone-walk to the support-leaf boundary the impl reuses); empirical tool-acceptance probe this session (anvil-se9-probe/) — a multi-gate-cone function automatic with function-local logic temps + a topo-ordered statement sequence is accepted with ZERO %Warning by Verilator 5.046 -Wall --lint-only + both repo Yosys 0.64 modes (synth -noabc and abc -fast; opt -fast; check) + Icarus iverilog -g2012, and an iverilog simulation proves it bit-equal to the inline cone over 4000 random vectors; the same probe confirms a multi-output combinational task automatic is also clean + sim-equiv (the strong runner-up, deferred for a policy-laden source) and that nested/multi-level generate is clean but has NO routine by-construction 2D source (full factorization collapses {N{ {M{x}} }})`
- **source:** [`docs/decisions/0016-structured-emission-fifth-surface-cone-function.md`](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md)

### structured-emission-first-surface-combinational-function
_ANVIL's first richer-structured SV surface is a default-off, valid-by-construction combinational `function automatic` emit-projection of an existing cone_

- **answers:** can ANVIL emit a SystemVerilog function | does ANVIL emit function automatic or task bodies | what is the first STRUCTURED-EMISSION-EXPANSION surface | how does ANVIL emit richer structured SystemVerilog | what does function_emit_prob do | is ANVIL function emission default-off and byte-identical | why does ANVIL not emit interfaces or modports first | what structured SV surfaces does ANVIL support | does ANVIL wrap a combinational cone as a function | is the function emit surface rules-first or generate-then-filter
- **date:** 2026-06-16 · **status:** accepted
- **evidence:** `docs/decisions/0012-structured-emission-first-surface-combinational-function.md; docs/tasks/STRUCTURED-EMISSION-EXPANSION.md; src/emit/sv.rs (to_sv_with_modules + the aggregate_layout projection + soft_union_slice_overlay precedents); src/ir/soft_union.rs; src/config.rs (the default-off emit-projection knobs aggregate_prob / soft_union_slice_prob); docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md; docs/decisions/0011-semantic-introspection-derived-query-surface.md`
- **source:** [`docs/decisions/0012-structured-emission-first-surface-combinational-function.md`](docs/decisions/0012-structured-emission-first-surface-combinational-function.md)

### structured-emission-fourth-surface-wide-lane-generate-loop
_ANVIL's fourth richer-structured SV surface is a default-off, valid-by-construction wider-lane `generate for` part-select emit-projection of an existing `{N{x}}` replication_

- **answers:** what is the fourth STRUCTURED-EMISSION-EXPANSION surface | does ANVIL emit a wider-lane generate for loop | can ANVIL emit a generate for loop with a part-select body | does ANVIL emit an indexed part-select inside a generate loop | does ANVIL handle a multi-bit lane replication as a generate loop | what structured SV surface comes after the task automatic | why a wider-lane generate-for over nested generate or interface modport | is the wider-lane generate loop default-off and byte-identical | how does ANVIL render a W-bit replication as a generate for loop
- **date:** 2026-06-17 · **status:** accepted
- **evidence:** `docs/decisions/0012-structured-emission-first-surface-combinational-function.md; docs/decisions/0013-structured-emission-second-surface-generate-loop.md; docs/decisions/0014-structured-emission-third-surface-combinational-task.md; docs/tasks/STRUCTURED-EMISSION-EXPANSION.md; src/ir/generate_loop.rs (annotate_generate_loop_gates + gate_qualifies — the existing 1-bit-lane predicate this leaf broadens); src/emit/sv.rs (generate_loop_gate + render_generate_loop_block — the existing `assign <wire>[gi] = <x>;` body this leaf extends to `assign <wire>[gi*LW +: LW] = <x>;`); empirical tool-acceptance probe this session (Verilator 5.046 -Wall --lint-only + Yosys 0.64 both modes + Icarus iverilog -g2012 accept a wider-lane `generate for` part-select warning-clean, and iverilog simulation proves the unrolled loop is bit-equal to `{4{b}}`; the same probe DISQUALIFIES interface/modport — Icarus syntax-fails the modport port and Yosys warns on implicit `.data` declaration)`
- **source:** [`docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md`](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md)

### structured-emission-ninth-surface-casez-mux-masked-priority-chain
_ANVIL's ninth richer-structured SV surface is a default-off, valid-by-construction procedural `always_comb` `if`/`else if` **masked** priority-chain emit-projection of a `CasezMux` gate_

- **answers:** what is the ninth STRUCTURED-EMISSION-EXPANSION surface | does ANVIL emit a masked if else if priority chain | can ANVIL render a casez as an if/else if chain | what does casez_mux_if_emit_prob do | does ANVIL project a CasezMux to a procedural masked priority chain | can ANVIL emit a casez statement as a chain of if else if with a mask | what structured SV surface comes after the case-mux if/else if priority chain | how does ANVIL emit a wildcard casez priority mux | why a masked (sel & care_mask) == value comparison instead of ==? | is the casez ==? wildcard-equality operator accepted by yosys | is ANVIL casez-mux priority-chain emission default-off and byte-identical
- **date:** 2026-06-23 · **status:** accepted
- **evidence:** `docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md (the plain-CaseMux equality priority chain this generalizes to the wildcard CasezMux; it recorded the CasezMux masked chain as the follow-up); src/emit/sv.rs (the CasezMux gate renders today as `always_comb begin casez (sel) SW'b<bits>: name = data; default: name = WIDTH'h0; endcase end` at the structured-case block :724; `render_casez_pattern` :2171 builds the `SW'b<bits>` string with `?` at wildcard positions); src/gen/cone/motifs.rs:832 (`build_casez_patterns`: `wildcard_bits = 1`, arms `(idx << 1, width_mask(1))` ⇒ arms NON-OVERLAPPING by construction, all-wildcard arm impossible); src/metrics.rs:2940 + src/ir/compact.rs:603 (the established `care_mask = (!wildcard_mask) & sel_mask` idiom; match = `(sel & care_mask) == (pattern & care_mask)`); empirical tool-acceptance + simulation-equivalence probe this session (scratchpad/probe — see Context)`
- **source:** [`docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md`](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md)

### structured-emission-second-surface-generate-loop
_ANVIL's second richer-structured SV surface is a default-off, valid-by-construction `generate for` loop emit-projection of an existing replicated construction_

- **answers:** what is the second STRUCTURED-EMISSION-EXPANSION surface | does ANVIL emit a generate for loop | does ANVIL emit a generate block or genvar | can ANVIL emit a SystemVerilog generate construct in the DUT lane | what does generate_loop_emit_prob do | why generate before task or interface | is ANVIL generate emission default-off and byte-identical | how does ANVIL emit a generate-for as an emit-projection | does ANVIL re-render a replication as a generate loop | what structured SV surface comes after the combinational function
- **date:** 2026-06-16 · **status:** accepted
- **evidence:** `docs/decisions/0012-structured-emission-first-surface-combinational-function.md; docs/tasks/STRUCTURED-EMISSION-EXPANSION.md; src/emit/sv.rs (to_sv_with_modules — no generate/genvar in the DUT lane today); src/frontend/mod.rs (the Phase-8 `generate if` precedent in the frontend lane); src/ir/function_emit.rs + src/ir/soft_union.rs (the gen-time-annotation emit-projection precedents); empirical tool-acceptance probe (Verilator 5.046 -Wall + Yosys 0.64 both modes + Icarus iverilog -g2012 accept a `generate for` lane unroll and a replication->generate-for projection warning-clean)`
- **source:** [`docs/decisions/0013-structured-emission-second-surface-generate-loop.md`](docs/decisions/0013-structured-emission-second-surface-generate-loop.md)

### structured-emission-seventh-surface-procedural-if-else
_ANVIL's seventh richer-structured SV surface is a default-off, valid-by-construction procedural `always_comb` `if`/`else` emit-projection of a `Mux` gate_

- **answers:** what is the seventh STRUCTURED-EMISSION-EXPANSION surface | does ANVIL emit a procedural if/else | can ANVIL emit an always_comb if else block | what does mux_if_emit_prob do | does ANVIL render a mux as a procedural conditional | can ANVIL emit a 2:1 mux as an if/else statement instead of a ternary | what structured SV surface comes after the multi-output task | how does ANVIL emit a procedural conditional mux | why procedural if/else after the multi-output task | is ANVIL procedural if/else emission default-off and byte-identical
- **date:** 2026-06-22 · **status:** accepted
- **evidence:** `docs/decisions/0014-structured-emission-third-surface-combinational-task.md (the single-gate task's output-var + passthrough projection mechanism reused); docs/decisions/0012-structured-emission-first-surface-combinational-function.md (the per-gate emit-projection family); src/ir/task_emit.rs (annotate_task_emit_gates — the exact gen-time annotation precedent) + src/emit/sv.rs (the Mux gate renders today as the ternary `({}) ? ({}) : ({})`, and no surface emits a procedural `if`/`else` statement); docs/tasks/STRUCTURED-EMISSION-EXPANSION.md (the `.14` leaf records the seventh surface); empirical tool-acceptance + simulation-equivalence probe this session (Verilator 5.046 -Wall accepts the `always_comb if/else` projection of a 2:1 mux into a `<wire>__cv` output var warning-clean under --language 1800-2012/2017/2023; Yosys 0.64 synth -noabc and abc -fast both clean with no warnings; iverilog -g2012 compiles; iverilog vvp proves the if/else block bit-equal to the inline `(sel)?(a):(b)` ternary over 20000 random vectors)`
- **source:** [`docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md`](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md)

### structured-emission-sixth-surface-multi-output-task
_ANVIL's sixth richer-structured SV surface is a default-off, valid-by-construction multi-output combinational `task automatic` co-emitting a mutually-independent group of co-supported gates_

- **answers:** what is the sixth STRUCTURED-EMISSION-EXPANSION surface | does ANVIL emit a multi-output task | can ANVIL emit a task with multiple output arguments | what does multi_output_task_emit_prob do | does ANVIL emit a task automatic with more than one output | can ANVIL co-emit two gates that share an input into one task | what structured SV surface comes after the multi-gate-cone function | how does ANVIL emit a co-supported-sink task | why multi-output task after the cone function | is ANVIL multi-output task emission default-off and byte-identical
- **date:** 2026-06-22 · **status:** accepted
- **evidence:** `docs/decisions/0014-structured-emission-third-surface-combinational-task.md (the single-gate `task automatic` surface this generalizes); docs/decisions/0016-structured-emission-fifth-surface-cone-function.md (the deduplicated-shared-formal cone-render primitives reused: cone_function_params / cone_operand_ref / render_cone_gate_expr); docs/tasks/STRUCTURED-EMISSION-EXPANSION.md (the `.9` probe recorded the multi-output task as the deferred runner-up); src/ir/task_emit.rs + src/emit/sv.rs (render_gate_task_decl / render_gate_task_call / render_cone_gate_expr); empirical tool-acceptance + simulation-equivalence probe this session (Verilator 5.046 -Wall accepts a 2-output combinational `task automatic` called once from `always_comb` warning-clean under --language 1800-2012/2017/2023; Yosys 0.64 synth -noabc and abc -fast both clean; iverilog -g2012 compiles; iverilog vvp proves the 2-output task bit-equal to the inline two assigns over 5000 random vectors)`
- **source:** [`docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md`](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md)

### structured-emission-third-surface-combinational-task
_ANVIL's third richer-structured SV surface is a default-off, valid-by-construction combinational `task automatic` emit-projection of an existing combinational gate_

- **answers:** what is the third STRUCTURED-EMISSION-EXPANSION surface | does ANVIL emit a task automatic | can ANVIL emit a SystemVerilog task in the DUT lane | what does task_emit_prob do | why task after function and generate | is ANVIL task emission default-off and byte-identical | how does ANVIL emit a combinational task as an emit-projection | does ANVIL call a task from always_comb | what structured SV surface comes after the generate for loop
- **date:** 2026-06-16 · **status:** accepted
- **evidence:** `docs/decisions/0012-structured-emission-first-surface-combinational-function.md; docs/decisions/0013-structured-emission-second-surface-generate-loop.md; docs/tasks/STRUCTURED-EMISSION-EXPANSION.md; src/ir/function_emit.rs + src/ir/generate_loop.rs + src/ir/soft_union.rs (the gen-time-annotation emit-projection precedents); src/emit/sv.rs (to_sv_with_modules — the function-decl / generate-block sections + the per-gate assign loop); empirical tool-acceptance probe this session (Verilator 5.046 -Wall + Yosys 0.64 both modes + Icarus iverilog -g2012 accept a combinational `task automatic` called from `always_comb`, in both the direct-output form and the minimal-blast-radius output-var + passthrough-assign form, warning-clean)`
- **source:** [`docs/decisions/0014-structured-emission-third-surface-combinational-task.md`](docs/decisions/0014-structured-emission-third-surface-combinational-task.md)

### sv-version-first-upopt-soft-packed-union
_ANVIL's first version-distinctive up-opt is a heterogeneous-width packed `union soft` (IEEE 1800-2023 §7.3.1), default-off / byte-identical_

- **answers:** what is ANVIL's first up-opted SystemVerilog construct | what is the first SV-VERSION-TARGETING up-opt | does ANVIL emit a SystemVerilog 2023 soft packed union | what construct does sv_version >= 2023 gate | is a heterogeneous-width packed union legal before SystemVerilog 2023 | do downstream tools enforce IEEE 1800 version acceptance | does verilator --language reject newer SystemVerilog constructs | does verilator 5.046 differentiate 1800-2012 1800-2017 1800-2023 | why is the first ANVIL up-opt a 2023 construct and not a 2017 construct | how does ANVIL prove an up-opted 2023 construct is downstream-accepted | why does the soft union up-opt record yosys and icarus as no-ops
- **date:** 2026-06-16 · **status:** accepted
- **evidence:** `docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md; docs/tasks/SV-VERSION-TARGETING.md; docs/decisions/0009-sv-version-targeting.md; src/emit/sv.rs; src/ir/aggregate.rs; src/bin/tool_matrix.rs`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && printf ''module v(input logic[7:0] a,input logic b,output logic[7:0] y);typedef union soft{logic[7:0] m0;logic m1;}u_t;u_t u;always_comb u=a;assign y=u.m0^{7''"''"''b0,u.m1}^{7''"''"''b0,b};endmodule\n'' > .cache/anvil-sandbox/us.sv && verilator --lint-only --language 1800-2023 .cache/anvil-sandbox/us.sv && echo accepts-2023; printf ''module v(input logic[7:0] a,output logic[7:0] y);typedef union packed{logic[7:0] m0;logic m1;}u_t;u_t u;always_comb u=a;assign y=u.m0;endmodule\n'' > .cache/anvil-sandbox/up.sv && (verilator --lint-only --language 1800-2012 .cache/anvil-sandbox/up.sv || echo hard-union-rejected-pre-2023)'`
- **source:** [`docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md`](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md)

### sv-version-soft-union-upopt
_ANVIL's first version-distinctive up-opt is a live default-off `union soft` low-bits-slice overlay gated on `--sv-version 2023`_

- **answers:** what is soft_union_slice_prob | what does soft_union_slice_prob do | does ANVIL emit a SystemVerilog 2023 union soft | how does ANVIL emit a heterogeneous-width packed union | what is the first ANVIL up-opted construct that ships | how do I make ANVIL emit a union soft overlay | is the union soft overlay byte-identical by default | how is the union soft overlay rendered | does the union soft overlay change behaviour | which tools accept the ANVIL union soft overlay | where is the union soft up-opt implemented | how does ANVIL down-gate a union soft slice below 2023 | what is saw_sv_version_2023_soft_union_upopt | is the union soft up-opt enforced by a repo-owned matrix gate | how does the sv-version gate prove the union soft up-opt | why does the union soft matrix scenario run Verilator-only
- **date:** 2026-06-16 · **status:** current
- **evidence:** `src/ir/soft_union.rs; src/emit/sv.rs (soft_union_slice_overlay); src/config.rs (soft_union_slice_prob); src/gen/mod.rs (generate_module + generate_design rolls); src/bin/tool_matrix.rs (soft_union_upopt_config, scenario_emits_soft_union_overlay, ModuleReport.emitted_soft_union_overlay, saw_sv_version_2023_soft_union_upopt); tests/sv_version_downstream.rs; anvil-sv-version-gate-upopt-r1/tool_matrix_report.json; docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md`
- **reverify:** `'mkdir -p .cache/anvil-sandbox && cargo run --quiet -- --seed 1 --dump-config > .cache/anvil-sandbox/c.json && python3 -c "import json;c=json.load(open(\".cache/anvil-sandbox/c.json\"));c.update({\"soft_union_slice_prob\":1.0,\"sv_version\":\"2023\",\"gate_struct_weight\":10,\"min_width\":4,\"max_width\":16});json.dump(c,open(\".cache/anvil-sandbox/su.json\",\"w\"))" && cargo run --quiet -- --seed 7 --config .cache/anvil-sandbox/su.json | tee .cache/anvil-sandbox/su.sv | grep -c "union soft" && verilator --lint-only --language 1800-2023 .cache/anvil-sandbox/su.sv && echo CLEAN'`
- **source:** [`docs/knowledge/sv-version-soft-union-upopt.md`](docs/knowledge/sv-version-soft-union-upopt.md)

### sv-version-targeted-acceptance-gate
_tool_matrix --sv-version-gate proves each IEEE 1800 target is accepted in the matching Verilator --language standard mode_

- **answers:** what does tool_matrix --sv-version-gate do | how does ANVIL prove version-targeted RTL is accepted by downstream tools | how does ANVIL run Verilator in a specific SystemVerilog language mode | which saw_* facts does the sv-version gate require | what is saw_sv_version_targeted_acceptance | how does the matrix run Verilator --language 1800-2017 or 1800-2023 | where is the banked sv-version gate report | does the sv-version matrix gate change emitted RTL | which scenarios does the sv-version sweep run
- **date:** 2026-06-16 · **status:** current
- **evidence:** `src/bin/tool_matrix.rs (ScenarioSet::SvVersionSweep, build_sv_version_sweep_scenarios, verilator_language_for, light_sv_version_acceptance, compute_coverage_gaps); src/downstream/mod.rs (run_verilator(_design) language selector); anvil-sv-version-gate-r1/tool_matrix_report.json; docs/decisions/0009-sv-version-targeting.md`
- **reverify:** `cargo run --release --bin tool_matrix -- --sv-version-gate --yosys-mode both --out .cache/anvil-sandbox/anvil-sv-version-gate-check`
- **source:** [`docs/knowledge/sv-version-targeted-acceptance-gate.md`](docs/knowledge/sv-version-targeted-acceptance-gate.md)

### sv-version-targeting
_ANVIL gains a --sv-version capability gate that targets a chosen IEEE 1800 standard valid-by-construction (default byte-identical)_

- **answers:** can ANVIL target a specific SystemVerilog version | what does --sv-version do | does ANVIL support IEEE 1800-2017 or 1800-2023 | how does ANVIL target a chosen SystemVerilog standard | is --sv-version default-off / byte-identical | how does ANVIL prove version-targeted RTL is accepted by downstream tools | what SystemVerilog version does ANVIL emit | can ANVIL emit 2023-only or 2017-only constructs | why a SystemVerilog version capability gate
- **date:** 2026-06-15 · **status:** accepted
- **evidence:** `docs/decisions/0009-sv-version-targeting.md; docs/tasks/SV-VERSION-TARGETING.md; src/emit/sv.rs; src/downstream/mod.rs; src/config.rs; ROADMAP.md`
- **source:** [`docs/decisions/0009-sv-version-targeting.md`](docs/decisions/0009-sv-version-targeting.md)

### sv2v-adapter
_ANVIL has an sv2v transpile acceptance adapter (the first new downstream tool)_

- **answers:** does ANVIL have an sv2v column | does tool_matrix support sv2v | how do I run sv2v on ANVIL output | is sv2v a downstream tool in ANVIL | how do I add the sv2v transpile acceptance column | can I select sv2v over the MCP tools arg | what is the first new downstream adapter in ANVIL | what happens when sv2v is not installed
- **date:** 2026-06-18 · **status:** current
- **evidence:** `'cargo test --test sv2v_e2e   (portable: sv2v is a public selectable adapter; the real-tool gate is #[ignore], skips green when sv2v is absent). Also: cargo run --bin tool_matrix -- --out .cache/anvil-sandbox/x --skip-verilator --skip-yosys --sv2v  ⇒  exits 0 with "sv2v pass/fail = 0/0" and no sv2v invocations when sv2v is absent (the friendly no-op).'`
- **source:** [`docs/knowledge/sv2v-adapter.md`](docs/knowledge/sv2v-adapter.md)

### sweep-exemption-past-vs-present-and-recorded-recall
_A sweep's exemption is keyed on whether the enclosing record speaks about the **past or the present** — never on whether it is **dated** — and a sweep must record its **match count**, not only its finds, or its recall is unauditable_

- **answers:** what is exempt from a shadow-enumeration sweep | is a dated claim history and therefore exempt from a sweep | why did a dated test count survive the sweep built to catch it | how do I decide whether a doc claim is a standing claim or a historical record | how should a sweep record its result so its coverage can be audited | why is reporting finds without reporting candidates not enough | how do I tell whether a sweep had good recall or just got lucky | what must a verification log say about a sweep | does a self-declared Last updated field detect a stale standing claim | should a staleness instrument be shared between an inline dated claim and a file freshness field | why can a staleness check not be applied to a closed task tree | why is the past-versus-present test not mechanizable as a gate
- **date:** 2026-07-31 · **status:** accepted
- **evidence:** `docs/tasks/DATED-COUNT-SWEEP-EXEMPTION.md (.1 the measurement and the refuted first hypothesis; .2 the 14-match enumeration and the two-copies-disagreed clincher); docs/tasks/BOOK-TEST-COUNT-SHADOWS.md (.1's verification log — the sweep that reported finds without candidates); docs/decisions/0033-shadow-enumeration-classification.md (the classification rule this record leaves untouched and the "discovered by review" verdict it supplies conduct rules for); docs/decisions/0037-enumeration-parity-declared-sites-and-list-scoped-coverage.md (delete-the-subject vacuity test; sweep from the authoritative set); docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md §6 finding 2 (the self-declared-date candidate instrument this record measures against). All counts re-derived 2026-07-31 at e954fe8.`
- **reverify:** `git ls-files '*.md' | grep -vE '^(CHANGES\\.md|DEVELOPMENT_NOTES\\.md|docs/tasks/|docs/TASK_TREE\\.md|docs/evidence/|docs/decisions/)' | xargs grep -lEi '^[*_> -]*(last[ -]updated|updated on|as of|snapshot date|generated on)[*_ ]*:' | wc -l  -> 0 live-doc self-declared freshness fields; the same pattern over docs/tasks/*.md returns 75 files (60 done/closed + 14 active + 1 TEMPLATE), which is the negative control proving the 0 is real`
- **source:** [`docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md`](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md)

### sweep-must-not-rewrite-its-own-subject
_A repo-wide string sweep must allow-list the documents whose **subject** is that string and must anchor a path rewrite to a path start — an unanchored sweep once rewrote a decision record's own `reverify` command into nonsense and minted ten paths to a directory that never existed_

- **answers:** how do I safely run a repo-wide string replacement | why did a sweep break a decision record's reverify command | which documents must be excluded from a mass rewrite | why did a path rewrite fire inside target/tmp | how do I write a gate for a path rule without inheriting the sweep's blind spot | is it safe to mass-rewrite /tmp references
- **date:** 2026-07-30 · **status:** current
- **evidence:** `docs/decisions/0031-ssd-volume-exclusivity.md (the damaged `reverify`; the load-bearing allow-list); docs/tasks/CARGO-TMPDIR-SWEEP-REGRESSION.md (the unanchored-prefix regression); scripts/check_no_boot_volume_refs.sh`
- **reverify:** `bash scripts/check_no_boot_volume_refs.sh`
- **source:** [`docs/knowledge/sweep-must-not-rewrite-its-own-subject.md`](docs/knowledge/sweep-must-not-rewrite-its-own-subject.md)

### task-tree-and-commit-doctrine
_Task-tree ownership before work and strict commit workflow_

- **answers:** what is ANVIL's task-tree doctrine | do I need a task tree before changing code | what is the commit workflow | when should git_message_brief.txt be cleared
- **date:** 2026-06-04 · **status:** current
- **evidence:** `docs/decisions/0001-task-tree-and-commit-doctrine.md; docs/TASK_TREE.md; COMMIT.md; MEMORY_ARCHITECTURE.md`
- **source:** [`docs/decisions/0001-task-tree-and-commit-doctrine.md`](docs/decisions/0001-task-tree-and-commit-doctrine.md)

### task-tree-index-is-a-mixed-surface
_The task-tree **index** is a mixed surface — its *"Current frontier"* column, a field whose contract is **one value**, re-states **416 of the 508 leaves (81.9 %)** the tree files already own; `0040` §(f)'s *"ANVIL has no mixed surface today"* is **superseded on measurement**_

- **answers:** is docs/TASK_TREE.md a bounded surface or an append-only record | does ANVIL have a mixed surface | why is docs/TASK_TREE.md not classified by decision 0040 | what class does the task-tree index belong to | how do I detect a mixed surface without a distinct-date count | why does a one-row status edit produce a 37 KB git diff | what belongs in a task-tree index row and what does not | where does cross-tree status go when README overflows | why was the mixed-surface category left with no detector
- **date:** 2026-07-31 · **status:** accepted
- **evidence:** `docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md leaves .6 (the tree-wide measurement) and .8 (this classification); docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md §(a) (the three-class scheme), §(f) (the claim this record supersedes) and §(g) (the routing gap, of which this is the second instance); docs/decisions/0036-readme-landing-page-restoration.md (the lossy-copy signature); docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md rule (a) (past-tense closure facts inside a present-tense document are correct) and rule (b) (record the match count)`
- **reverify:** `the frontier-column probe recorded in docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md leaf .8 — for each row, take the leaf IDs the owning docs/tasks/<TREE>.md itself declares as the authoritative set, then count how many the index's Current-frontier cell re-states; it reported 416/508 = 81.9 % with 22 of 74 cells re-stating >=5 of their own tree's leaves`
- **source:** [`docs/decisions/0042-task-tree-index-is-a-mixed-surface.md`](docs/decisions/0042-task-tree-index-is-a-mixed-surface.md)

### test-seam-bypassing-the-extraction-under-test
_A test seam that bypasses the extraction under test converts an oracle into a tautology — use a seam when the bypassed thing is INPUT, refuse one when it is the SUBJECT_

- **answers:** should my check script have an env seam for its self-test | how do I negative-control a doctrine check | can I reuse DOCTRINE_STAGED_OVERRIDE in a new check | why do the CHANGES-ENTRY-PLACEMENT controls run in a throwaway git repo | how do I test a script that reads git diff --cached | my control passes but proves nothing | where do I put a scratch git repo for a shell control | does a gate made only of exemptions need a floor | why does an untracked CHANGES.md fail the placement check
- **date:** 2026-08-01 · **status:** current
- **evidence:** `scripts/check_changes_entry_placement.sh (retired at 0053 with the live-doc it asserted; read it at git show 614ad7e:scripts/check_changes_entry_placement.sh); scripts/check_diagnosis_evidence.sh (retired the same way; read it at git show 614ad7e:scripts/check_diagnosis_evidence.sh); scripts/check_task_tree_ownership.sh; docs/decisions/0045-changes-entry-placement-authoring-path-check.md; docs/tasks/CHANGES-ENTRY-PLACEMENT.md; DEVELOPMENT_NOTES.md`
- **reverify:** `grep -ln 'DOCTRINE_STAGED_OVERRIDE' scripts/check_*.sh   # ONE check carries the seam today: check_task_tree_ownership.sh, where the staged list is INPUT to the assertion. Its former co-holder check_diagnosis_evidence.sh and the counter-example check_changes_entry_placement.sh were BOTH deleted at decision 0053 (CHANGES.md retired), so the card's original 2-vs-1 census is no longer re-derivable from the tree — read it at the last commit that held both scripts: git show 614ad7e:scripts/check_changes_entry_placement.sh | grep -n 'git ls-files --error-unmatch'   # the anti-vacuity floor, preserved as the worked example (928817f, the census commit, PREDATES the check — the file was added at 1cd46c3). The PRINCIPLE is unaffected: the seam is admissible where the bypassed thing is input, refused where it is the subject.`
- **source:** [`docs/knowledge/test-seam-bypassing-the-extraction-under-test.md`](docs/knowledge/test-seam-bypassing-the-extraction-under-test.md)

### the-resume-pointer-is-updated-when-resumable-state-changes
_The resume pointer is amended when **resumable state changes**, not before every commit — `MEMORY.md` is a `bounded_snapshot` holding only what the repository cannot derive, so `latest_commit` and the cross-tree priority queue are deleted and `CODE-CHANGE-EVIDENCE` stops asserting the file_

- **answers:** must I update MEMORY.md before every commit | why does MEMORY.md no longer record latest_commit | where do I find the current commit if MEMORY.md does not say | why did CODE-CHANGE-EVIDENCE stop requiring MEMORY.md | should MEMORY.md carry a queue of what to do after the next action | which tree do I pick after the current one closes | when should a doctrine check assert that a file was co-staged | MEMORY.md keeps hitting its byte cap on commits that changed nothing in it
- **date:** 2026-08-08 · **status:** accepted
- **evidence:** `docs/tasks/RESUME-POINTER-COMMIT-PATH-COUPLING.md (`.2`'s measurement — the queue reconstructed as `docs/TASK_TREE.md`'s active-row order minus one silently dropped tree, and the 5,235 -> 5,175 B / four-fields effect); docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md (`.1`, which deleted the roster field and left the queue open); docs/decisions/0033-shadow-enumeration-classification.md (the three-part test and the R1 ladder); DOCTRINE_ENFORCEMENT.md §6.1 (a box is earned, not ticked — the reason the dropped assertion was never evidence); scripts/check_memory_architecture.sh (the forbidden-field assertion, negative-controlled both ways)`
- **reverify:** `bash -c \"grep -qE '^[-*[:space:]]*\\`?latest_commit\\`?[[:space:]]*:' MEMORY.md && echo 'BREACH: latest_commit field is back' || echo 'ok: HEAD stays derived'; DOCTRINE_STAGED_OVERRIDE=\\$'src/gen/mod.rs\\nCHANGES.md' bash scripts/check_diagnosis_evidence.sh >/dev/null && echo 'ok: a code change no longer needs MEMORY.md staged'\"`
- **source:** [`docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md`](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)

### the-un-bypassable-layer-is-unobserved-by-construction
_E4 is the layer that **cannot be defeated from a clone** and the only layer **nothing in the repository can read** — its verdict lives behind an API, and `DOCTRINE_ENFORCEMENT.md` §4(3) requires every check to be network-free, so *"is CI green?"* is structurally ungateable rather than an unwritten check_

- **answers:** why does no doctrine check whether CI is green | can a doctrine check call the github api | how long was ANVIL's CI red before anyone noticed | what is the E4 honest limit in practice | is 'only as strong as CI actually running' a real limit or a formality | does WORKFLOW-PARSE mean CI is now watched | what class of CI defect is gated and what class is not | why can't the pre-commit driver observe a red build | who reads CI's verdict in this project | should CI run on a schedule
- **date:** 2026-08-12 · **status:** accepted
- **evidence:** `docs/tasks/CI-GATE-HEALTH.md (`.1`'s root-cause of all three defects from CI's own artifacts; `.2`/`.3`/`.4`'s repairs; `.7`'s `WORKFLOW-PARSE` registration); DOCTRINE_ENFORCEMENT.md §7 (the E1→E4 layering and the *"cannot be defeated from a clone"* claim), §4(3) (deterministic, no network) and §9 (the honest-limits list this record is cited from); scripts/check_workflow_parse.sh; scripts/control_workflow_parse.sh; docs/knowledge/plain-yaml-scalar-cannot-hold-colon-space.md`
- **reverify:** `grep -lE 'gh api|curl |wget |https?://[a-z]' scripts/check_*.sh knowledge-map/scripts/check_*.sh scripts/verify_changes_archive.sh   # expect NO OUTPUT: not one registered doctrine check reaches the network, so not one of them CAN read CI's verdict. That is the whole argument — the limit is a consequence of §4(3), not an omission anybody chose. Then: bash scripts/check_workflow_parse.sh   # the class that is gated. Both together are the boundary this record draws.`
- **source:** [`docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md`](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md)

### ungated-practice-treatments-and-the-prose-gate-limit
_The four candidates from `UNGATED-PRACTICE-AUDIT.1` are decided — one **specification repair** (the eroding candidate was **re-hosted, not repaired**, by the retirement that deleted its file), two **recorded acceptances on measured evidence**, one **routed to the leaf that owns its class** — and the general limit behind three of the four verdicts is that **a gate over prose cannot be written without crying wolf**, measured by building the same predicate three times and getting two confident wrong answers_

- **answers:** should MEMORY.md have a freshness or currency check | why is there no gate that next_action is up to date | did retiring CHANGES.md fix the five-section template erosion | where do What Why Validation Impact live now that CHANGES.md is gone | should check_no_boot_volume_refs.sh be widened to untracked files | where should an agent write scratch files in this repo | why does a doctrine check only read tracked files | a knowledge map card described the wrong mechanism, what stops that | does a reverify field prove a card is correct | when is a lexical gate over a prose document the wrong mechanism | how do I decide between a gate, a redesign, and a recorded acceptance
- **date:** 2026-08-08 · **status:** accepted
- **evidence:** `docs/tasks/UNGATED-PRACTICE-AUDIT.md (`.1`'s 20-obligation classification and its single eroding candidate; `.2`'s re-derivation and the three-predicate census); COMMIT.md item 2 (the re-hosted requirement); docs/tasks/TEMPLATE.md and docs/TASK_TREE.md "Node Rules" (the host template, which defines `Verification:`/`Commit:` and none of the four labels); docs/decisions/0053-changes-md-retirement.md (the retirement that moved the requirement); docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md (the honest limit this record answers); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (R1-over-R2, and candidate C's "a check over prose gates a self-description"); docs/decisions/0031-ssd-volume-exclusivity.md §1 (agent scratch is inside the storage obligation); scripts/check_no_boot_volume_refs.sh (tracked-only by construction); docs/knowledge/gated-workflow-shell-gotchas.md (the card whose `reverify:` covered one of its two claims)`
- **reverify:** `bash scripts/reverify_0054.sh   # re-derives all THREE of this record's counted claims: §(b) the four labels of COMMIT.md item 2 against the 86 task files that host them (expect 0/0/1/0); §(e) the fact cards carrying evidence: with no reverify: (expect 22 of 80 — the denominator is cards, i.e. files carrying `answers:`, NOT files in the directory); §(d) the tracked files naming .cache/scratch (expect 2, both decision records). Each leg is COUNT-FLOORED so an extractor that silently matches nothing fails loudly instead of confirming the claim — §(e)'s own finding applied to §(e)'s own record. Then §(c)'s census, which is this record's central empirical claim and therefore carries its own leg rather than resting on prose: bash scripts/control_pointer_staleness.sh   # 3/3 — the predicate FIRES on a done leaf, is SILENT on a pending one, and reports UNRESOLVED on a nonexistent one, so the zero below is known not to be an inert instrument. Then: bash scripts/measure_pointer_staleness.sh 250   # expect 0 STALE of ~211 resolved; its header records v1 and v2, the two predicates that got this wrong, because the disagreement IS the finding.`
- **source:** [`docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md`](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md)

### verilator-declfilename-on-fixed-filename-dumps
_`verilator -Wall` always fails `DECLFILENAME` on a fixed-filename dump — pass `-Wno-DECLFILENAME`; it is a filename artifact, not a generator defect_

- **answers:** why does verilator -Wall report DECLFILENAME on generated RTL | is a DECLFILENAME warning a generator bug | what verilator flags should a fixed-filename dump use | how do I lint a generated module written to a fixed path
- **date:** 2026-07-30 · **status:** current
- **evidence:** `docs/tasks/VOLUME-DATA-LOCALITY.md; docs/tasks/STRUCTURED-EMISSION-EXPANSION.md (repeated probe invocations)`
- **reverify:** `verilator --lint-only -Wall -Wno-DECLFILENAME generated/mod_42_0000.sv`
- **source:** [`docs/knowledge/verilator-declfilename-on-fixed-filename-dumps.md`](docs/knowledge/verilator-declfilename-on-fixed-filename-dumps.md)

### verilator-json-frontend-parity
_Verilator JSON checks all frontend manifest categories_

- **answers:** can ANVIL check frontend manifests with Verilator JSON | what does parity_against_real_verilator_json_frontend_ast verify | does Verilator expose frontend top localparams and package constants | which frontend facts does the Verilator JSON gate check
- **date:** 2026-06-05 · **status:** current
- **evidence:** `tests/frontend_parity.rs; book/src/ir.md; USER_GUIDE.md; ROADMAP.md; DEVELOPMENT_NOTES.md`
- **source:** [`docs/knowledge/verilator-json-frontend-parity.md`](docs/knowledge/verilator-json-frontend-parity.md)
