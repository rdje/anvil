//! `VOLUME-DATA-LOCALITY.2` — the single resolver for where ANVIL writes
//! its own working data.
//!
//! **The rule this module enforces:** no ANVIL-owned data — sandboxes,
//! reproducer bundles, scratch corpora, debug dumps — may land on a
//! different filesystem volume from the project it belongs to. The OS
//! temp directory (`std::env::temp_dir()`, i.e. `/tmp` on Unix) fails
//! that rule whenever the project lives on a mounted volume rather than
//! the boot disk, which is the normal case for a large checkout on an
//! external SSD. Data written there is also silently purged, so a
//! "banked" artifact can evaporate between sessions (the defect
//! `EVIDENCE-BANK-DURABILITY` was opened for).
//!
//! Every call site therefore resolves through [`sandbox_root`] rather
//! than reaching for `temp_dir()` itself — one resolver, not a policy
//! re-implemented per module (`feedback_full_factorization`).
//!
//! ## Why not simply "the ANVIL repo root"?
//!
//! ANVIL is **distributed**: tagged release binaries and a composite
//! GitHub Action run `anvil hunt` inside *other people's* projects,
//! where no ANVIL checkout exists. A hardcoded repo path would be both
//! wrong and unportable there. The honest generalization is *the
//! current project's own volume, derived at runtime* — which is what
//! the resolution order below computes, and why nothing here is ever
//! persisted as an absolute path.

use std::path::{Path, PathBuf};

/// Environment override for the sandbox root. Set it to place ANVIL's
/// working data anywhere the caller chooses (a RAM disk, a scratch
/// volume, a CI workspace). It wins over every derived location.
pub const SANDBOX_ROOT_ENV: &str = "ANVIL_SANDBOX_ROOT";

/// Directory, relative to the resolved project root, that holds ANVIL's
/// working data. Repo-root-*relative* by construction: the absolute
/// path is only ever derived at runtime, never stored.
const SANDBOX_SUBDIR: &str = ".cache/anvil-sandbox";

/// Markers that identify a project root when walking up from the
/// current directory. `.git` first: it is the outermost boundary of a
/// checkout, whereas `Cargo.toml` also appears in nested crates.
const ROOT_MARKERS: [&str; 2] = [".git", "Cargo.toml"];

/// The project root that ANVIL-owned data should live under, found by
/// walking up from `start` for a [`ROOT_MARKERS`] entry.
///
/// Returns `None` when no marker is found — the caller then falls back
/// to `start` itself, which is still on the project's volume (the
/// property that actually matters) even though it is not a "root".
pub fn find_project_root(start: &Path) -> Option<PathBuf> {
    for dir in start.ancestors() {
        if ROOT_MARKERS.iter().any(|m| dir.join(m).exists()) {
            return Some(dir.to_path_buf());
        }
    }
    None
}

/// Where ANVIL writes its sandboxes and other working data.
///
/// Resolution order, first match wins:
///
/// 1. `$ANVIL_SANDBOX_ROOT`, if set to a non-empty value — used
///    verbatim, so a caller can always place the data explicitly.
/// 2. `<project root>/.cache/anvil-sandbox`, where the root is the
///    nearest ancestor of the current directory holding a `.git` or
///    `Cargo.toml` marker. This keeps the data on the project's volume.
/// 3. `<current directory>/.cache/anvil-sandbox`, when no marker is
///    found — still the caller's own volume.
///
/// It never returns the OS temp directory. If the current directory
/// cannot be read at all (a deleted CWD), it resolves relative to `.`,
/// which remains volume-correct.
///
/// # If you are about to join a fixed name onto this, read [`process_scratch`] first
///
/// This resolves to one directory per **checkout**, deliberately: a
/// sandbox and a bundle are addressed by content so that two runs of
/// the same `(seed, knobs)` agree, and a caller may set the root
/// explicitly. The consequence is that `sandbox_root().join("name")`
/// is unique among *callers* and identical across *processes* — safe
/// under one process's threads, a data race across two. That is
/// `CI-GATE-HEALTH.10`, and it cost a diagnosis rather than a re-run,
/// because the panic named the writer under test rather than the
/// fixture underneath it. [`process_scratch`] is the resolver for
/// anything that then touches the disk.
///
/// Nothing enforces this, and that is measured rather than assumed:
/// `scripts/shared_root_fixture_census.py` classifies every call site
/// here, and `CI-GATE-HEALTH.11` records why the predicate is an
/// instrument and not a gate — every version of it fires on a
/// compliant site, and the only ways to silence that are an allowlist
/// or editing the compliant site to suit the check.
pub fn sandbox_root() -> PathBuf {
    if let Some(explicit) = std::env::var_os(SANDBOX_ROOT_ENV) {
        if !explicit.is_empty() {
            return PathBuf::from(explicit);
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let root = find_project_root(&cwd).unwrap_or(cwd);
    root.join(SANDBOX_SUBDIR)
}

/// A working directory under [`sandbox_root`] that no **concurrently
/// running** process shares — `CI-GATE-HEALTH.10`.
///
/// [`sandbox_root`] resolves to one directory per checkout, so two
/// processes started against the same clone compute it identically. A
/// caller that then joins a fixed name — a fixture named after the
/// test that owns it, say — holds a path that is unique among
/// *callers* and shared among *processes*. That is safe under one
/// process's own thread parallelism and unsafe across two, and the
/// difference is invisible until it fires: two concurrent `cargo test`
/// runs on one clone, one deleting the tree the other was mid-write
/// in, surfacing as an `ENOENT` naming the writer under test rather
/// than the fixture underneath it.
///
/// Appending the PID closes that, because the OS will not hand the
/// same one to two live processes. It is **not** a uniqueness token in
/// any other sense: a PID is reused once its process exits, so a
/// caller that needs a clean directory still sweeps it on entry —
/// which is what keeps a dead run's leftovers out of a fresh one. The
/// path is stable within the process precisely so that sweep is safe
/// to write.
///
/// Nothing is created here; the path is computed and the caller
/// decides whether it should exist.
///
/// # What accumulates, and why that is ACCEPTED rather than swept
///
/// One directory per `(label, process)` means a process that exits
/// leaves its own set behind for good: the entry sweep a caller runs
/// is scoped to the directory it is about to use, and nothing removes
/// a previous process's. `CI-GATE-HEALTH.13` measured the growth and
/// accepted it. **The two units are stated separately because summing
/// them is the mistake available here:** the test suite leaves **14**
/// directories per `cargo test` process — re-measured across two runs
/// at two distinct pids, **14 → 28**, so the law is per-process and
/// not per-run-of-anything-else — and those 28 directories hold
/// **0 bytes**, every one of them empty, because the tests remove
/// their contents and leave the directory. The scratch root also
/// holds banked gate corpora, and none of that is this.
///
/// So the growth is unbounded in **inode count** and exactly zero in
/// **size**, and it is inert by construction: correctness never
/// depends on a leftover being gone, because a caller that needs a
/// clean directory sweeps on entry. Reclaiming it is therefore always
/// safe and is one command — `rm -rf .cache/anvil-sandbox` — for the
/// same reason.
///
/// **Sweeping on exit was refused on cost, not on the reason the leaf
/// was registered with.** That registration said a panicking test
/// leaves its directory anyway; under this crate's `[profile.test]`,
/// which sets no `panic` strategy and therefore unwinds, a `Drop`
/// guard *would* run — so the honest refusal is the measured one:
/// **19** test functions across three modules would each have to hold
/// a guard, to reclaim zero bytes. **A reaper was refused on
/// correctness:** it would have to ask the OS whether an arbitrary
/// pid is live, and a pid is reused, so a reaper can delete the
/// directory of a *running* process — which is exactly the class
/// `CI-GATE-HEALTH.10` closed.
pub fn process_scratch(label: &str) -> PathBuf {
    sandbox_root().join(process_scoped(label))
}

/// `label`, made unique to this process — the same rule as
/// [`process_scratch`], as a **name** rather than a path.
///
/// It exists for the callers that already hold the root they mean to
/// write under, which is every caller that honours decision `0004`'s
/// *the caller fixes the root, never the agent*. Those cannot go
/// through [`process_scratch`], because that would silently overrule
/// the root they were given; what they need is the leaf name.
///
/// `CI-GATE-HEALTH.12`. The two are one function so the PID is spelled
/// in exactly one place — `process_scratch(l) == sandbox_root().join(
/// process_scoped(l))` by construction rather than by agreement
/// (`feedback_full_factorization`).
pub fn process_scoped(label: &str) -> String {
    format!("{label}-p{}", std::process::id())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unique on-volume scratch directory for a test, derived through
    /// the resolver itself — so the test suite obeys the same rule it
    /// checks.
    fn scratch(tag: &str) -> PathBuf {
        let d = process_scratch(&format!("paths-test-{tag}"));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("create scratch");
        d
    }

    #[test]
    fn sandbox_root_is_never_the_os_temp_dir() {
        // The defect this module exists to prevent: the OS temp dir is
        // a different volume from a checkout on an external disk.
        let root = sandbox_root();
        assert!(
            !root.starts_with(std::env::temp_dir()),
            "sandbox root {} must not live under the OS temp dir {}",
            root.display(),
            std::env::temp_dir().display()
        );
    }

    #[test]
    fn sandbox_root_lands_under_a_project_root_when_one_exists() {
        // Running under `cargo test`, the CWD is inside this crate, so
        // the marker walk must find a root and use it.
        let cwd = std::env::current_dir().expect("cwd");
        let root = find_project_root(&cwd).expect("crate has a Cargo.toml/.git marker");
        assert!(
            sandbox_root().starts_with(&root),
            "sandbox root must sit under the resolved project root"
        );
        assert!(sandbox_root().ends_with(SANDBOX_SUBDIR));
    }

    #[test]
    fn find_project_root_walks_up_to_the_marker() {
        let base = scratch("walk-up");
        let nested = base.join("a/b/c");
        std::fs::create_dir_all(&nested).expect("create nested");
        // No marker anywhere under `base`, but `base` itself is inside
        // this crate, so the walk finds the crate root — never `None`
        // for a path inside a checkout.
        let found = find_project_root(&nested).expect("a root exists above the crate scratch dir");
        assert!(nested.starts_with(&found));
        assert!(
            ROOT_MARKERS.iter().any(|m| found.join(m).exists()),
            "the returned root must actually carry a marker"
        );
        std::fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn find_project_root_prefers_the_nearest_marker() {
        let base = scratch("nearest");
        let inner = base.join("inner");
        std::fs::create_dir_all(inner.join("deeper")).expect("create inner");
        std::fs::write(inner.join("Cargo.toml"), "[package]\n").expect("write marker");
        assert_eq!(
            find_project_root(&inner.join("deeper")).expect("marker found"),
            inner,
            "the nearest ancestor carrying a marker wins over the crate root above it"
        );
        std::fs::remove_dir_all(&base).ok();
    }

    /// The env override is read per call (no caching), so a caller can
    /// place the data explicitly. Asserted without mutating the process
    /// environment, which would race other tests.
    #[test]
    fn env_override_is_honoured_when_set() {
        match std::env::var_os(SANDBOX_ROOT_ENV) {
            Some(v) if !v.is_empty() => {
                assert_eq!(sandbox_root(), PathBuf::from(v));
            }
            _ => {
                // Unset in this run: the derived path must still be
                // marker-based, which the tests above already pin.
                assert!(sandbox_root().ends_with(SANDBOX_SUBDIR));
            }
        }
    }

    /// A per-process scratch path is still ANVIL-owned working data, so
    /// it obeys the volume rule the rest of this module exists for.
    #[test]
    fn process_scratch_stays_under_the_sandbox_root() {
        let d = process_scratch("under-root");
        assert!(
            d.starts_with(sandbox_root()),
            "{} must sit under the sandbox root {}",
            d.display(),
            sandbox_root().display()
        );
        assert_eq!(d.parent(), Some(sandbox_root().as_path()));
    }

    /// The PID is what separates two concurrent processes, so it must be
    /// *this* process's — asserted against `std::process::id()` rather
    /// than against a recorded number, which could only ever describe
    /// some earlier run.
    #[test]
    fn process_scratch_is_keyed_by_this_process_id() {
        let d = process_scratch("keyed");
        let leaf = d
            .file_name()
            .expect("a named leaf")
            .to_string_lossy()
            .to_string();
        assert_eq!(leaf, format!("keyed-p{}", std::process::id()));
        // The discriminating half: the label alone does not determine
        // the path, which is the whole property. A run under a
        // different PID lands somewhere else.
        assert_ne!(leaf, "keyed");
    }

    /// Stable within the process — callers `remove_dir_all` this path on
    /// entry, and a path that moved between two calls would delete a
    /// directory they had already written into.
    #[test]
    fn process_scratch_is_stable_within_the_process_and_split_by_label() {
        assert_eq!(process_scratch("stable"), process_scratch("stable"));
        assert_ne!(process_scratch("stable"), process_scratch("other"));
    }

    /// The two resolvers are one rule, so a caller that already holds its
    /// own root cannot drift from a caller that does not — the PID is
    /// spelled in exactly one place and this is what says so.
    #[test]
    fn process_scoped_is_the_leaf_name_process_scratch_joins() {
        assert_eq!(
            process_scratch("same-rule"),
            sandbox_root().join(process_scoped("same-rule"))
        );
        assert_eq!(
            process_scoped("same-rule"),
            format!("same-rule-p{}", std::process::id())
        );
    }
}
