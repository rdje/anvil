#!/usr/bin/env bash
# TRUST-HARDENING.15c — scan Cargo.lock against a recorded local OSV snapshot.
set -euo pipefail
cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"

unavailable() {
  printf 'Dependency advisory check unavailable. %s\n' "$*" >&2
  exit 2
}

mode="${1:-check}"
case "$mode:$#" in
  check:0|check:1|check:2|refresh:1) ;;
  *) unavailable 'Use check_dependency_advisories.sh [check [database-sha256] | refresh].' ;;
esac

version=v2.7.1
# Published asset digests from the OSV Scanner release manifest for this tag.
case "$(uname -s)/$(uname -m)" in
  Darwin/arm64) asset=darwin_arm64; scanner_sha=b22c02877a811c8f78956e8643efa554932b7378f590d13f8e97d4e9448a29f3 ;;
  Darwin/x86_64) asset=darwin_amd64; scanner_sha=b8420d5485ba792626315f1bf9a5a2046e971d38eea75bf9090c38852dbc3b1b ;;
  Linux/aarch64) asset=linux_arm64; scanner_sha=983d22fbad9724514e3fcc6acc83b5fa64c5ffa6b0d9f510028f22c1b223ff81 ;;
  Linux/x86_64) asset=linux_amd64; scanner_sha=fb7dab19a8bd9bbe5c3189f09d4b7ee1820c9553a23bac202648a56efd2f6ee8 ;;
  *) unavailable 'Use a macOS or Linux host with arm64 or x86_64.' ;;
esac

cache=.cache/scratch/dependency-advisories
scanner="$cache/$version/osv-scanner_$asset"
db_file=osv-scalibr/crates.io/all.zip

sha256() {
  shasum -a 256 "$1" | cut -d ' ' -f 1
}

verified_scanner() {
  [ -x "$scanner" ] && [ "$(sha256 "$scanner")" = "$scanner_sha" ]
}

mkdir -p "$cache/tmp" || unavailable 'Could not create project-local scratch.'
export TMPDIR="$PWD/$cache/tmp"

if [ "$mode" = refresh ]; then
  stage="$(mktemp -d "$cache/.refresh.XXXXXX")" || unavailable 'Could not stage a refresh.'
  trap 'rm -rf -- "$stage"' EXIT
  if ! verified_scanner; then
    url="https://github.com/google/osv-scanner/releases/download/$version/osv-scanner_$asset"
    curl --disable --fail --silent --show-error --location --retry 2 --max-time 120 "$url" -o "$stage/scanner" \
      || unavailable 'Could not download the pinned scanner.'
    [ "$(sha256 "$stage/scanner")" = "$scanner_sha" ] || unavailable 'Scanner checksum mismatch.'
    mkdir -p "$(dirname "$scanner")" && chmod 700 "$stage/scanner" && mv -f "$stage/scanner" "$scanner" \
      || unavailable 'Could not install the verified scanner.'
  fi
  curl --disable --fail --silent --show-error --location --retry 2 --max-time 120 \
    https://osv-vulnerabilities.storage.googleapis.com/crates.io/all.zip -o "$stage/database.zip" \
    || unavailable 'Could not download the crates.io database.'
  unzip -tq "$stage/database.zip" || unavailable 'The downloaded database archive is invalid.'
  digest="$(sha256 "$stage/database.zip")" || unavailable 'Could not checksum the downloaded database.'
  snapshot="$cache/db/$digest"
  mkdir -p "$(dirname "$snapshot/$db_file")" && mv -f "$stage/database.zip" "$snapshot/$db_file" \
    || unavailable 'Could not save the database snapshot.'
  printf '%s\n' "$digest" > "$stage/current" && mv -f "$stage/current" "$cache/current" \
    || unavailable 'Could not select the refreshed database.'
  printf 'Saved crates.io database SHA-256 %s\n' "$digest"
  exit 0
fi

verified_scanner || unavailable 'Run refresh to install the pinned scanner.'
digest="${2:-}"
if [ "$#" -lt 2 ]; then
  digest="$(cat "$cache/current" 2>/dev/null)" || unavailable 'Run refresh to download the database.'
fi
[[ "$digest" =~ ^[0-9a-f]{64}$ ]] || unavailable 'Expected a lowercase database SHA-256.'
snapshot="$cache/db/$digest"
database="$snapshot/$db_file"
[ -s "$database" ] || unavailable "Database snapshot $digest is missing."
[ "$(sha256 "$database")" = "$digest" ] || unavailable "Database snapshot $digest has changed."
lock_sha="$(sha256 Cargo.lock)" || unavailable 'Could not read Cargo.lock.'
printf 'OSV Scanner %s\nCargo.lock SHA-256 %s\nDatabase SHA-256 %s\n' "$version" "$lock_sha" "$digest"

rc=0
OSV_SCANNER_LOCAL_DB_CACHE_DIRECTORY="$PWD/$snapshot" \
  "$scanner" scan source --offline --lockfile Cargo.lock || rc=$?
[ "$(sha256 Cargo.lock)" = "$lock_sha" ] || unavailable 'Cargo.lock changed during the scan.'
case "$rc" in
  0) printf 'No advisories matched this snapshot.\n' ;;
  1) printf 'Advisories matched this snapshot.\n'; exit 1 ;;
  *) unavailable "The scanner exited $rc." ;;
esac
