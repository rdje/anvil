#!/usr/bin/env bash
#
# scripts/workflow_env.sh — read ONE top-level `env:` key out of a GitHub workflow.
#
# ── WHY THIS IS A SOURCED LIBRARY AND NOT AN INSTRUMENT ───────────────────────
#
# `CI-GATE-HEALTH.22` gave `scripts/hygiene.sh` a reader for `ci.yml`'s
# `CI_RUST_TOOLCHAIN`, so the local lint gate runs on the toolchain CI runs
# instead of on whatever the author happens to have. `.23` needs the identical
# read for `CI_MDBOOK_VERSION`, so that the local BOOK gate runs on the mdBook CI
# runs. Two callers, one job — and a second copy of ~70 lines of YAML-AST walking
# would be exactly the second mechanism `feedback_full_factorization` refuses and
# the shadow decision `0033` classifies: derivable from the first, growth-coupled
# to it, and silent when the two drifted.
#
# So the READER is shared and the DIAGNOSIS is not. Each caller keeps its own
# prose for every `ERR` below, because *"that key IS the local gate's toolchain"*
# and *"that key IS the mdBook version CI installs"* are different sentences with
# different repair instructions, and a generic message would be neither.
#
# It carries no TOOLBOX row and no `docs/toolbox/` record on purpose: `TOOLBOX.md`
# catalogues **instruments** — things an author runs to pinpoint something — and
# this is a function two of them call. It is reached through its callers, which do
# have rows, and it is covered by their controls rather than by one of its own.
#
# ── WHY THE AST IS WALKED RATHER THAN THE DOCUMENT LOADED ─────────────────────
#
# `Psych.parse_stream` constructs no Ruby objects, so this behaves identically on
# the system ruby 2.6 that ships with macOS and on a modern ruby where `YAML.load`
# is `safe_load` with a different permitted-class set — the same choice, for the
# same reason, as `scripts/check_workflow_parse.sh`.
#
# Only the FIRST document's top-level `env:` mapping is read, deliberately: a key
# moved into a job or a matrix is a MISSING key here, LOUDLY, rather than a
# silently different one.
#
# ── THE CONTRACT ──────────────────────────────────────────────────────────────
#
#   workflow_env_read <workflow-file> <KEY>
#
# Prints exactly one line to stdout and returns 0 in every case — the LINE is the
# verdict, not the status, so a caller cannot accidentally read "could not parse"
# as "no key". Callers map these to their own messages and their own exit codes:
#
#   OK <value>                 the key resolved to a usable scalar
#   ERR no-file                the workflow file does not exist
#   ERR no-parser              no usable ruby+psych on PATH
#   ERR unparseable <detail>   the file is not YAML (the 2026-06-21 class)
#   ERR empty                  it parses into zero documents
#   ERR root-not-a-mapping     the first document's root is not a mapping
#   ERR no-env                 no top-level `env:`
#   ERR env-not-a-mapping      `env:` is present but is not a mapping
#   ERR no-key <names>         `env:` exists and does not declare KEY; the names
#                              it DOES declare follow, so a rename is visible
#   ERR value-not-a-scalar     the key maps to a sequence or a mapping
#   ERR empty-value            the key is declared with no value
#   ERR bad-shape <inspect>    a value that is not usable as a bare token — a
#                              `${{ … }}` expression, an embedded space, a quote
#
# THE SHAPE TEST IS THE LIBRARY'S AND THE MEANING IS THE CALLER'S. Every value
# either caller wants is a bare token that goes on a command line: a toolchain
# name (`1.98.0`, `stable`, `nightly-2026-01-01`) or a release version (`0.4.40`).
# Anything a shell would have to re-quote is refused here; whether a well-shaped
# token is the RIGHT KIND of token is the caller's question, not this one's.
#
# No caller sources this for its side effects: it defines one function and does
# nothing at source time, so sourcing it twice is free.
#
# Owned by CI-GATE-HEALTH.23 (extracted from CI-GATE-HEALTH.22's scripts/hygiene.sh).

# shellcheck shell=bash

workflow_env_read() {
  local file="$1" key="$2"

  if [ ! -f "$file" ]; then
    printf 'ERR no-file\n'
    return 0
  fi
  if ! command -v ruby >/dev/null 2>&1 || ! ruby -ryaml -e 'exit 0' >/dev/null 2>&1; then
    printf 'ERR no-parser\n'
    return 0
  fi

  ruby -ryaml -e '
    path, key = ARGV[0], ARGV[1]
    begin
      stream = Psych.parse_stream(File.read(path))
    rescue => e
      puts "ERR unparseable #{e.class}: #{e.message.lines.first.to_s.strip}"
      exit 0
    end
    docs = stream.children.select { |d| d.is_a?(Psych::Nodes::Document) }
    if docs.empty?
      puts "ERR empty"
      exit 0
    end
    root = docs.first.children.first
    unless root.is_a?(Psych::Nodes::Mapping)
      puts "ERR root-not-a-mapping"
      exit 0
    end
    # Psych mapping children alternate key, value.
    pick = lambda do |map, want|
      i = 0
      found = nil
      while i < map.children.length - 1
        k = map.children[i]
        found = map.children[i + 1] if k.is_a?(Psych::Nodes::Scalar) && k.value == want
        i += 2
      end
      found
    end
    env = pick.call(root, "env")
    if env.nil?
      puts "ERR no-env"
      exit 0
    end
    unless env.is_a?(Psych::Nodes::Mapping)
      puts "ERR env-not-a-mapping"
      exit 0
    end
    val = pick.call(env, key)
    if val.nil?
      names = env.children.each_slice(2).map { |k, _| k.is_a?(Psych::Nodes::Scalar) ? k.value : "?" }
      puts "ERR no-key #{names.join(",")}"
      exit 0
    end
    unless val.is_a?(Psych::Nodes::Scalar)
      puts "ERR value-not-a-scalar"
      exit 0
    end
    v = val.value.to_s.strip
    if v.empty?
      puts "ERR empty-value"
      exit 0
    end
    # A bare command-line token: `1.98.0`, `stable`, `nightly-2026-01-01`, `0.4.40`.
    # Anything else — a shell expansion, a GitHub `${{ … }}` expression, an
    # embedded space — is unresolvable HERE even though it is valid YAML, and
    # saying so beats handing it to cargo or to curl.
    unless v =~ /\A[A-Za-z0-9][A-Za-z0-9._+-]*\z/
      puts "ERR bad-shape #{v.inspect}"
      exit 0
    end
    puts "OK #{v}"
  ' "$file" "$key" 2>&1
  return 0
}
