#!/usr/bin/env bash
#
# scripts/check_pass_order_claims.sh — the PASS-ORDER-CLAIMS doctrine.
#
# DOCTRINE_ENFORCEMENT.md §4 (contract) / §10 (registry). Registered by
# STRUCTURED-EMISSION-EXPANSION-2.4a on the class .4 measured and repaired.
#
# WHAT IT CATCHES. `src/gen/mod.rs` runs the emit-projection passes in a fixed
# order, and the doc comments that explain the resulting mutual exclusion reach
# for a POSITIONAL sentence: "this pass runs last, so it excludes every sibling
# mark". That sentence is true when written and false the moment a pass is
# appended after it. The tenth surface falsified 42 of them across ten files in
# one commit, including `src/config.rs`'s account of `casez_mux_if` — which runs
# NINTH of ten.
#
# WHY THIS IS REGISTRABLE WHERE A PROSE CLAIM IS NOT. DOCTRINE_ENFORCEMENT.md §9
# records that nothing here reads a claim published in prose, and that the one
# candidate predicate over prose gave OPPOSITE VERDICTS TO TWO VERBATIM COPIES OF
# ONE SENTENCE. This class is different in kind: it is a JOIN, not a reading. The
# executed order is derived from one file, and the SUBJECT of a sentence is read
# off the declaration, call site or filename it belongs to — never off the
# sentence's meaning. Two verbatim copies in the same kind of position get the
# same verdict by construction, which is §9's own cheap test for a prose
# predicate, passed rather than argued.
#
# WHAT IT ASSERTS, AND WHAT IT DELIBERATELY DOES NOT — stated here because the
# §10 `proves:` line must not over-claim (§9's anti-pattern list ends with
# "over-claiming impossible to violate"):
#
#   ASSERTED  a `runs last` claim whose subject is read STRUCTURALLY (from the
#             item its doc comment is attached to, from the annotate call the
#             comment precedes, or from the `src/ir/<pass>.rs` file it lives in)
#             names the last member of the scope its own sentence declares — the
#             projections when it says "of the ten", the whole chain otherwise,
#             the subject's own family when it says neither.
#
#   NOT       a claim whose subject can only be guessed from PROSE. The nearest
#             pass name beside this idiom is routinely the SIBLING BEING
#             EXCLUDED, not the subject; six such false positives were measured
#             at .4 before two rules cut them, and the residue is REPORTED by
#             `--census` rather than gated. A gate that fired on them would cry
#             wolf on the tenth surface's own correct sentences.
#
#   NOT       the layers whose contract forbids an in-place claim repair:
#             docs/tasks/ (layer B), DEVELOPMENT_NOTES.md (append-only), and
#             docs/decisions/ + docs/knowledge/ (additive corrections only,
#             decision 0056). A gate demanding edits there would demand a
#             doctrine violation. Their residue is `-2.4c`'s subject.
#
# SCOPE-AWARE? NO, DELIBERATELY — like README-GROWTH, BOOK-LINK-TARGETS and
# LIVE-DOC-CONTAINMENT. A contradicted claim arrives by REORDERING A PASS, in a
# commit that touches no document at all; a staged-set filter would be blind to
# exactly the change this doctrine exists to catch. That is not hypothetical: it
# is the negative control .4 ran, and it flipped six sites with no document
# edited.
#
# COST, MEASURED RATHER THAN ASSUMED (§4(7)). The census resolves the
# structured-emission knob set THROUGH THE BINARY, so this check runs
# `cargo run --quiet -- --dump-config`. Timed at .4a: 1.08 s warm, 3.52 s when
# the crate must relink. `scripts/check_doctrines.sh` itself takes 31.02 s, so
# this is well inside §4(7)'s "fast, or deferred" and stays at pre-commit.
#
# A MISSING TOOLCHAIN IS A LOUD FAILURE, NEVER A SKIP — the choice
# WORKFLOW-PARSE makes for its parser and verify_changes_archive.sh for its
# digest tool. The alternative was to re-derive the knob set from the
# `name.ends_with("_emit_prob")` rule in src/config.rs, which would be a fourth
# hand-written copy of the set STRUCTURED-EMISSION-EXPANSION-2.3 reduced to one
# derivation. This is a Rust repository; requiring cargo to read its own knobs is
# not a new dependency.
#
# EXIT STATUS
#   0  every structurally-attributed claim agrees with the executed order
#   1  at least one contradicts it (each named, with the ordinal that refutes it)
#   2  THE CHECK COULD NOT RUN — the lanes disagree on a shared pass, a
#      structured-emission knob has no call site, the binary would not answer, or
#      VERSION_GATED_EMIT_SURFACE is gone. The driver reads any nonzero as FAIL,
#      which is correct: a derivation that cannot be made is not a clean tree.

set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

exec python3 scripts/pass_order_census.py --check
