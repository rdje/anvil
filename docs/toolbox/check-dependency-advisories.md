# `scripts/check_dependency_advisories.sh`

Scans the crates.io packages in `Cargo.lock` using the pinned OSV Scanner
binary and a local database snapshot. `refresh` downloads the published
binary for the host and the crates.io database. The script verifies the
binary checksum and saves the database by its SHA-256. A refresh selects
the new snapshot once its download and archive check succeed.

`check` uses the selected snapshot. Pass a SHA-256 after `check` to replay
an earlier retained snapshot. The tool, snapshot and temporary files live
under `.cache/scratch/dependency-advisories/`. The command prints both
input digests and returns `0` for no match, `1` for matches and `2` when
the check is unavailable. Use the same scanner version, lockfile and
database digest for a repeatable comparison.

[Book instructions](../../book/src/architecture.md#testing-strategy) ·
[Scanner release](https://github.com/google/osv-scanner/releases/tag/v2.7.1) ·
[Offline database layout](https://github.com/google/osv-scanner/blob/v2.7.1/docs/offline-mode.md)
