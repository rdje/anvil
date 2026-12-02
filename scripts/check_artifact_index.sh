#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

# Use the version in the index so an unstaged ignore edit cannot hide a forced
# addition. Read only the repository's rules, independently of personal excludes.
rules="$(git show :.gitignore)"
ignored="$(git ls-files --cached --ignored --exclude-from=<(printf '%s\n' "$rules"))"
if [[ -n "$ignored" ]]; then
    printf 'artifact-index: paths covered by .gitignore are in the Git index:\n%s\n' "$ignored" >&2
    printf 'artifact-index: remove their tracking with git rm --cached; keep any needed local copy.\n' >&2
    exit 1
fi
