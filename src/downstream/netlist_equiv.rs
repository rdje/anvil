//! Does synthesis preserve what a unit computes? The opt-in `tool_matrix --netlist-equiv`
//! column (`TRUST-HARDENING.8c`).
//!
//! **It runs `scripts/rtl_netlist_equiv.py` and reads what it prints, on purpose.** That
//! script holds the verdicts, the replay rule they rest on, its self-test and its negative
//! controls, and that rule took three tries to get right. A second implementation here
//! would be a shadow that could drift from it without anything going red. So this column
//! needs a checkout, `python3` and Yosys, and a replay also needs Icarus and Verilator. If
//! the first three are absent the column is a friendly no-op, and says why.
//!
//! A floor is not a verdict. If the small designs get a wrong answer, or a planted mismatch
//! reads as proved, the bench means nothing, so that stops the run rather than reading as data.

use super::{run_bounded, signal_of, tool_version};
use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

/// Where the script lives, relative to where `tool_matrix` is run.
pub const DEFAULT_SCRIPT: &str = "scripts/rtl_netlist_equiv.py";

/// How long one unit may run. The script bounds every step it takes, so this is only the
/// backstop for one that hangs: up to three bounds and a second start on each plan, a plant,
/// and simulator builds for replay and bounded pass localization. Typical units take seconds.
const UNIT_DEADLINE: Duration = Duration::from_secs(7200);

/// How long the small designs may run, once per run.
const INSTRUMENTS_DEADLINE: Duration = Duration::from_secs(1800);

/// What the proof and simulation checks established.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EquivVerdict {
    /// No output differs within the bound, with inputs free, from all-zero state.
    Proved,
    /// Every module in the unflattened plan proved at the bound with matched child cuts.
    ProvedHierarchical,
    /// Proof timed out, and simulation agreed on the RTL's defined bits for the sampled inputs.
    SimulatedAgree,
    /// It differs from zero, and the netlist only picked a value where the RTL leaves one
    /// unknown, which is legal.
    RefinesUnknown,
    /// It still differs. The row's replay says how far to believe that.
    Counterexample,
    /// No answer at the bound in the time allowed, which says nothing either way at that
    /// bound. The row's `proved_cycles` says whether a smaller one was proved.
    Timeout,
    /// Yosys failed, which is never a proof.
    Error,
}

/// What a replay in simulators said about a counterexample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayVerdict {
    /// The RTL holds the bit steady and the netlist gets it wrong, in both simulators.
    Confirmed,
    /// Anything else. The reason says which.
    Lead,
}

/// A counterexample's replay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EquivReplay {
    pub verdict: ReplayVerdict,
    pub reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub localization: Option<ReplayLocalization>,
}

/// What the replay found at synthesis checkpoints for its confirmed witness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalizationVerdict {
    ObservedDifference,
    NotReproduced,
    Unavailable,
}

/// Pass checkpoints from the exact plan and replay scope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayLocalization {
    pub verdict: LocalizationVerdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkpoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    pub checked: usize,
    pub skipped: Vec<SkippedCheckpoint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining: Option<usize>,
    pub seconds: f64,
}

/// A checkpoint that could not be replayed for the confirmed witness.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedCheckpoint {
    pub checkpoint: String,
    pub pass: String,
    pub reason: String,
}

/// One question asked of one synthesis plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EquivRow {
    pub plan: String,
    pub verdict: EquivVerdict,
    pub seconds: f64,
    /// The deepest bound proved, which is the report's `cycles` on a proof, and on a timeout
    /// whatever a smaller question reached. Zero is none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub proved_cycles: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replay: Option<EquivReplay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hierarchical: Option<HierarchicalProof>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulation: Option<TimeoutSimulation>,
}

/// Evidence from the sampled simulation after a timeout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeoutSimulation {
    pub seed: u64,
    pub seconds: f64,
    pub reason: String,
    /// Number of sampled steps both Icarus runs completed.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub steps: u32,
    #[serde(default, skip_serializing_if = "is_zero_count")]
    pub defined_bits: usize,
}

/// Progress of the module-local fallback after a whole-design timeout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HierarchicalProof {
    pub checked: usize,
    pub proved: usize,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_difference: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refined_unknown: Vec<String>,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// The column's cell for one unit. The bound is part of the answer, so it travels with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetlistEquivReport {
    pub cycles: u32,
    pub limit_s: u32,
    pub rows: Vec<EquivRow>,
    /// The same questions with one top output inverted, on the units that ran one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control: Option<EquivRow>,
}

/// What the small designs said, once per run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Instruments {
    pub small_designs: usize,
    #[serde(default)]
    pub wrong: Vec<String>,
    /// What this host's tools are known to carry, so a reader can weigh a `confirmed`.
    #[serde(default)]
    pub known_tool_bugs: Vec<String>,
}

/// The whole run's tally. Off the wire when the column did not run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetlistEquivSummary {
    pub proved: usize,
    #[serde(default, skip_serializing_if = "is_zero_count")]
    pub proved_hierarchical: usize,
    #[serde(default, skip_serializing_if = "is_zero_count")]
    pub simulated_agree: usize,
    pub refines_unknown: usize,
    pub counterexample: usize,
    /// How many counterexamples a replay confirmed. Part of `counterexample`, not beside it.
    pub confirmed: usize,
    pub timeout: usize,
    /// Timeouts that proved a smaller bound. Part of `timeout`, not beside it.
    #[serde(default)]
    pub proved_shallower: usize,
    pub error: usize,
    pub plants_run: usize,
    /// Plants the solver answered, which is what shows a proof here could have failed.
    pub plants_caught: usize,
    /// Answered plants that a replay also confirmed.
    pub plants_confirmed: usize,
}

fn is_zero_count(value: &usize) -> bool {
    *value == 0
}

impl NetlistEquivSummary {
    pub fn add(&mut self, report: &NetlistEquivReport) {
        for row in &report.rows {
            match row.verdict {
                EquivVerdict::Proved => self.proved += 1,
                EquivVerdict::ProvedHierarchical => self.proved_hierarchical += 1,
                EquivVerdict::SimulatedAgree => self.simulated_agree += 1,
                EquivVerdict::RefinesUnknown => self.refines_unknown += 1,
                EquivVerdict::Counterexample => {
                    self.counterexample += 1;
                    if matches!(&row.replay, Some(r) if r.verdict == ReplayVerdict::Confirmed) {
                        self.confirmed += 1;
                    }
                }
                EquivVerdict::Timeout => {
                    self.timeout += 1;
                    if row.proved_cycles > 0 {
                        self.proved_shallower += 1;
                    }
                }
                EquivVerdict::Error => self.error += 1,
            }
        }
        if let Some(control) = &report.control {
            self.plants_run += 1;
            if control.verdict == EquivVerdict::Counterexample {
                self.plants_caught += 1;
                if matches!(&control.replay, Some(r) if r.verdict == ReplayVerdict::Confirmed) {
                    self.plants_confirmed += 1;
                }
            }
        }
    }

    pub fn merge(&mut self, other: &Self) {
        self.proved += other.proved;
        self.proved_hierarchical += other.proved_hierarchical;
        self.simulated_agree += other.simulated_agree;
        self.refines_unknown += other.refines_unknown;
        self.counterexample += other.counterexample;
        self.confirmed += other.confirmed;
        self.timeout += other.timeout;
        self.proved_shallower += other.proved_shallower;
        self.error += other.error;
        self.plants_run += other.plants_run;
        self.plants_caught += other.plants_caught;
        self.plants_confirmed += other.plants_confirmed;
    }

    /// Why this run cannot read as clean, if it cannot. A counterexample is a finding and an
    /// error is no answer that should have been one. With no plant caught, nothing shows that
    /// a proof here could have failed, so the proofs mean nothing.
    pub fn failure(&self) -> Option<String> {
        if self.counterexample > 0 {
            return Some(format!(
                "{} counterexample(s), {} confirmed by a replay",
                self.counterexample, self.confirmed
            ));
        }
        if self.error > 0 {
            return Some(format!("{} error(s), which are never a proof", self.error));
        }
        let answered = self.proved
            + self.proved_hierarchical
            + self.refines_unknown
            + self.simulated_agree
            + self.timeout;
        if answered > 0 && self.plants_caught == 0 {
            return Some(format!(
                "no planted mismatch was caught in {} tried, so a proof here means nothing",
                self.plants_run
            ));
        }
        None
    }

    /// The one line a run prints.
    pub fn line(&self, cycles: u32, limit_s: u32) -> String {
        format!(
            "within {cycles} cycles, {limit_s} s of solver per question: proved={} proved_hierarchical={} refines_unknown={} counterexample={} (confirmed={}) timeout={} (proved a smaller bound={}) simulated_agree={} error={}, plants caught={} of {} (confirmed={})",
            self.proved,
            self.proved_hierarchical,
            self.refines_unknown,
            self.counterexample,
            self.confirmed,
            self.timeout,
            self.proved_shallower,
            self.simulated_agree,
            self.error,
            self.plants_caught,
            self.plants_run,
            self.plants_confirmed
        )
    }
}

/// How to reach the script, and the bound to ask it for.
#[derive(Debug, Clone)]
pub struct Runner {
    pub python: String,
    pub script: PathBuf,
    pub yosys: String,
    pub cycles: u32,
    pub limit_s: u32,
}

impl Runner {
    /// What is absent, if anything. A requested column with no tools records nothing and
    /// never bails a run, like every other opt-in column here.
    pub fn missing(&self) -> Option<String> {
        if !self.script.is_file() {
            return Some(format!(
                "{} is not there, so run from a checkout or pass --netlist-equiv-script",
                self.script.display()
            ));
        }
        for tool in [&self.python, &self.yosys] {
            if tool_version(tool).is_none() {
                return Some(format!("{tool} is not installed"));
            }
        }
        None
    }

    /// The small designs with known answers. Any wrong one means the bench is wrong, so that
    /// is an error here and not a verdict.
    pub fn instruments(&self, work: &Path) -> Result<Instruments> {
        std::fs::create_dir_all(work).with_context(|| format!("create {}", work.display()))?;
        let mut command = Command::new(&self.python);
        command
            .arg(&self.script)
            .arg("--instruments")
            .arg("--work")
            .arg(work);
        let output = self.run(&mut command, INSTRUMENTS_DEADLINE)?;
        let Some(output) = output else {
            bail!(
                "the small designs ran past {} s",
                INSTRUMENTS_DEADLINE.as_secs()
            );
        };
        let instruments: Instruments = parse_last_line(&output.stdout)?;
        if !instruments.wrong.is_empty() {
            bail!(
                "a small design with a known answer got the wrong one, so the bench is wrong: {:?}",
                instruments.wrong
            );
        }
        Ok(instruments)
    }

    /// One unit through both plans, and a plant if asked.
    pub fn unit(&self, files: &[PathBuf], work: &Path, plant: bool) -> Result<NetlistEquivReport> {
        std::fs::create_dir_all(work).with_context(|| format!("create {}", work.display()))?;
        let mut command = Command::new(&self.python);
        command.arg(&self.script).arg("--design");
        command.args(files);
        command
            .arg("--work")
            .arg(work)
            .arg("--cycles")
            .arg(self.cycles.to_string())
            .arg("--limit")
            .arg(self.limit_s.to_string());
        if plant {
            command.arg("--plant");
        }
        match self.run(&mut command, UNIT_DEADLINE)? {
            Some(output) => parse_last_line(&output.stdout),
            // The bench is fine and this one unit is not: a row that says so, and the run goes on.
            None => Ok(NetlistEquivReport {
                cycles: self.cycles,
                limit_s: self.limit_s,
                rows: vec![EquivRow {
                    plan: "all".to_string(),
                    verdict: EquivVerdict::Error,
                    seconds: UNIT_DEADLINE.as_secs_f64(),
                    proved_cycles: 0,
                    error: format!("the script ran past {} s", UNIT_DEADLINE.as_secs()),
                    replay: None,
                    hierarchical: None,
                    simulation: None,
                }],
                control: None,
            }),
        }
    }

    /// `None` if the deadline ended it. Any other exit but 0 is the script refusing to answer,
    /// which never reads as data.
    fn run(&self, command: &mut Command, deadline: Duration) -> Result<Option<Output>> {
        let bounded = run_bounded(command, deadline)
            .with_context(|| format!("run {} {}", self.python, self.script.display()))?;
        if bounded.timed_out {
            return Ok(None);
        }
        let output = bounded.output;
        if output.status.success() {
            return Ok(Some(output));
        }
        let how = match output.status.code() {
            Some(code) => format!("exited {code}"),
            None => format!("died on signal {:?}", signal_of(&output.status)),
        };
        let tail = |bytes: &[u8]| -> String {
            let text = String::from_utf8_lossy(bytes);
            let lines: Vec<&str> = text.lines().rev().take(3).collect();
            lines.into_iter().rev().collect::<Vec<_>>().join(" | ")
        };
        Err(anyhow!(
            "{} {how}: {} {}",
            self.script.display(),
            tail(&output.stdout),
            tail(&output.stderr)
        ))
    }
}

/// The script prints one line of JSON last. A run that printed anything else is refused
/// rather than read as an empty answer.
fn parse_last_line<T: serde::de::DeserializeOwned>(stdout: &[u8]) -> Result<T> {
    let text = String::from_utf8_lossy(stdout);
    let line = text
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .context("the script printed nothing")?;
    serde_json::from_str(line).with_context(|| format!("read the script's answer: {line}"))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    fn row(verdict: EquivVerdict, replay: Option<ReplayVerdict>) -> EquivRow {
        EquivRow {
            plan: "without-abc".to_string(),
            verdict,
            seconds: 1.0,
            proved_cycles: 0,
            error: String::new(),
            replay: replay.map(|verdict| EquivReplay {
                verdict,
                reason: "why".to_string(),
                localization: None,
            }),
            hierarchical: None,
            simulation: None,
        }
    }

    fn report(rows: Vec<EquivRow>, control: Option<EquivRow>) -> NetlistEquivReport {
        NetlistEquivReport {
            cycles: 4,
            limit_s: 30,
            rows,
            control,
        }
    }

    fn scratch(label: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(".cache/scratch/netlist-equiv-test")
            .join(format!("{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A stand-in for the script: `python` here is this shell file, so the test reads what the
    /// column does with an answer, with no real tool in the way.
    fn runner_printing(dir: &Path, name: &str, body: &str) -> Runner {
        let python = dir.join(name);
        fs::write(&python, format!("#!/bin/bash\n{body}\n")).unwrap();
        fs::set_permissions(&python, fs::Permissions::from_mode(0o755)).unwrap();
        let script = dir.join("script.py");
        fs::write(&script, "").unwrap();
        Runner {
            python: python.display().to_string(),
            script,
            yosys: "yosys".to_string(),
            cycles: 4,
            limit_s: 30,
        }
    }

    #[test]
    fn a_counterexample_is_tallied_with_its_replay_and_fails_the_run() {
        let mut summary = NetlistEquivSummary::default();
        summary.add(&report(
            vec![
                row(EquivVerdict::Counterexample, Some(ReplayVerdict::Confirmed)),
                row(EquivVerdict::Counterexample, Some(ReplayVerdict::Lead)),
            ],
            Some(row(
                EquivVerdict::Counterexample,
                Some(ReplayVerdict::Confirmed),
            )),
        ));
        assert_eq!((summary.counterexample, summary.confirmed), (2, 1));
        assert_eq!(
            (
                summary.plants_run,
                summary.plants_caught,
                summary.plants_confirmed
            ),
            (1, 1, 1)
        );
        assert!(summary
            .failure()
            .unwrap()
            .contains("2 counterexample(s), 1 confirmed"));
    }

    #[test]
    fn a_clean_run_with_a_caught_plant_passes_and_a_timeout_is_no_failure() {
        let mut summary = NetlistEquivSummary::default();
        summary.add(&report(
            vec![
                row(EquivVerdict::Proved, None),
                row(EquivVerdict::Timeout, None),
            ],
            Some(row(
                EquivVerdict::Counterexample,
                Some(ReplayVerdict::Confirmed),
            )),
        ));
        assert_eq!(summary.failure(), None);
    }

    #[test]
    fn a_timeout_that_proved_a_smaller_bound_stays_a_timeout_and_is_counted_inside_it() {
        let mut shallower = row(EquivVerdict::Timeout, None);
        shallower.proved_cycles = 2;
        let mut summary = NetlistEquivSummary::default();
        summary.add(&report(
            vec![
                shallower.clone(),
                row(EquivVerdict::Timeout, None),
                row(EquivVerdict::Proved, None),
            ],
            None,
        ));
        assert_eq!(
            (summary.proved, summary.timeout, summary.proved_shallower),
            (1, 2, 1)
        );
        let mut merged = NetlistEquivSummary::default();
        merged.merge(&summary);
        merged.merge(&summary);
        assert_eq!(merged.proved_shallower, 2);
        assert!(summary
            .line(4, 30)
            .contains("timeout=2 (proved a smaller bound=1)"));
        let wire = serde_json::to_string(&shallower).unwrap();
        assert!(wire.contains("\"proved_cycles\":2"), "{wire}");
        let back: EquivRow = serde_json::from_str(&wire).unwrap();
        assert_eq!(back, shallower);
    }

    #[test]
    fn a_row_from_before_the_bound_was_reported_reads_as_no_depth() {
        let old = r#"{"plan":"without-abc","verdict":"timeout","seconds":1.0}"#;
        let read: EquivRow = serde_json::from_str(old).unwrap();
        assert_eq!(read.proved_cycles, 0);
        assert!(!serde_json::to_string(&read)
            .unwrap()
            .contains("proved_cycles"));
    }

    #[test]
    fn a_replay_round_trips_the_localized_pass_and_skipped_stages() {
        let old = r#"{"verdict":"confirmed","reason":"mismatched"}"#;
        let old_replay: EquivReplay = serde_json::from_str(old).unwrap();
        assert!(old_replay.localization.is_none());

        let wire = r#"{"verdict":"confirmed","reason":"mismatched","localization":{
            "verdict":"observed_difference","pass":"opt_muxtree","checkpoint":"3.8.4",
            "module":"t","checked":10,"skipped":[{"pass":"alumacc","checkpoint":"3.7",
            "reason":"Icarus rejected the netlist"}],"seconds":0.6}}"#;
        let replay: EquivReplay = serde_json::from_str(wire).unwrap();
        let localized = replay.localization.as_ref().unwrap();
        assert_eq!(localized.module.as_deref(), Some("t"));
        assert_eq!(localized.pass.as_deref(), Some("opt_muxtree"));
        assert_eq!(localized.skipped[0].pass, "alumacc");
        assert_eq!(
            serde_json::to_value(replay).unwrap(),
            serde_json::from_str::<serde_json::Value>(wire).unwrap()
        );
    }

    #[test]
    fn a_hierarchical_proof_is_read_and_counted_separately() {
        let wire = r#"{"plan":"without-abc","verdict":"proved_hierarchical","seconds":1.0,
                       "proved_cycles":4,"hierarchical":{"checked":2,"proved":2}}"#;
        let row: EquivRow = serde_json::from_str(wire).unwrap();
        assert_eq!(row.verdict, EquivVerdict::ProvedHierarchical);
        assert_eq!(row.hierarchical.as_ref().unwrap().proved, 2);
        let mut summary = NetlistEquivSummary::default();
        summary.add(&report(vec![row], None));
        assert_eq!(summary.proved, 0);
        assert_eq!(summary.proved_hierarchical, 1);
        assert!(summary.failure().unwrap().contains("no planted mismatch"));
    }

    #[test]
    fn simulation_agreement_keeps_the_smaller_bound_and_does_not_count_as_proof() {
        let wire = r#"{"plan":"without-abc","verdict":"simulated_agree","seconds":2.0,
                       "proved_cycles":2,"simulation":{"seed":0,"steps":64,"seconds":1.0,
                       "defined_bits":512,"reason":"all sampled bits agree"}}"#;
        let outcome: EquivRow = serde_json::from_str(wire).unwrap();
        assert_eq!(outcome.proved_cycles, 2);
        let sample = outcome.simulation.as_ref().unwrap();
        assert_eq!(
            (sample.seed, sample.steps, sample.defined_bits),
            (0, 64, 512)
        );
        let mut summary = NetlistEquivSummary::default();
        summary.add(&report(vec![outcome.clone()], Some(outcome)));
        assert_eq!(
            (summary.proved, summary.timeout, summary.plants_caught),
            (0, 0, 0)
        );
        assert_eq!(summary.simulated_agree, 1);
        assert!(summary.line(4, 30).contains("simulated_agree=1"));
        assert!(summary.failure().unwrap().contains("no planted mismatch"));
    }

    #[test]
    fn proofs_with_no_plant_caught_mean_nothing() {
        for control in [None, Some(row(EquivVerdict::Timeout, None))] {
            let mut summary = NetlistEquivSummary::default();
            summary.add(&report(vec![row(EquivVerdict::Proved, None)], control));
            assert!(
                summary
                    .failure()
                    .unwrap()
                    .contains("no planted mismatch was caught"),
                "{summary:?}"
            );
        }
    }

    #[test]
    fn an_error_is_never_a_proof() {
        let mut summary = NetlistEquivSummary::default();
        summary.add(&report(
            vec![row(EquivVerdict::Error, None)],
            Some(row(EquivVerdict::Counterexample, None)),
        ));
        assert!(summary.failure().unwrap().contains("1 error(s)"));
    }

    #[test]
    fn merging_two_tallies_adds_every_field() {
        let mut one = NetlistEquivSummary::default();
        one.add(&report(
            vec![
                row(EquivVerdict::Proved, None),
                row(EquivVerdict::RefinesUnknown, None),
                row(EquivVerdict::SimulatedAgree, None),
                row(EquivVerdict::Counterexample, Some(ReplayVerdict::Confirmed)),
                row(EquivVerdict::Timeout, None),
                row(EquivVerdict::Error, None),
            ],
            Some(row(
                EquivVerdict::Counterexample,
                Some(ReplayVerdict::Confirmed),
            )),
        ));
        let mut two = one.clone();
        two.merge(&one);
        assert_eq!(
            two,
            NetlistEquivSummary {
                proved: 2,
                proved_hierarchical: 0,
                simulated_agree: 2,
                refines_unknown: 2,
                counterexample: 2,
                confirmed: 2,
                timeout: 2,
                proved_shallower: 0,
                error: 2,
                plants_run: 2,
                plants_caught: 2,
                plants_confirmed: 2,
            }
        );
    }

    #[test]
    fn the_script_answer_is_read_and_extra_fields_are_ignored() {
        let dir = scratch("read");
        let answer = r#"{"cycles": 4, "limit_s": 30, "control": null, "rows": [
            {"plan": "without-abc", "verdict": "counterexample", "seconds": 1.5, "error": "",
             "replay": {"verdict": "confirmed", "reason": "o[1] at step 1", "steps": 4}},
            {"plan": "with-abc", "verdict": "refines_unknown", "seconds": 2.5, "dismissal": "x"}]}"#
            .replace('\n', " ");
        let runner = runner_printing(
            &dir,
            "fake",
            &format!("echo 'a line before it'\necho '{answer}'"),
        );
        let got = runner
            .unit(&[dir.join("t.sv")], &dir.join("work"), false)
            .unwrap();
        assert_eq!(got.rows.len(), 2);
        assert_eq!(got.rows[0].verdict, EquivVerdict::Counterexample);
        assert_eq!(
            got.rows[0].replay.as_ref().unwrap().verdict,
            ReplayVerdict::Confirmed
        );
        assert_eq!(got.rows[1].verdict, EquivVerdict::RefinesUnknown);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_floor_or_a_crash_stops_the_run_and_never_reads_as_data() {
        let dir = scratch("floor");
        let floor = runner_printing(
            &dir,
            "floor",
            "echo '{\"error\": \"a planted mismatch read as proved\"}'\nexit 2",
        );
        let err = floor
            .unit(&[dir.join("t.sv")], &dir.join("work"), true)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("exited 2") && err.contains("read as proved"),
            "{err}"
        );
        let crash = runner_printing(&dir, "crash", "echo 'Traceback' >&2\nexit 1");
        let err = crash
            .unit(&[dir.join("t.sv")], &dir.join("work"), false)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("exited 1") && err.contains("Traceback"),
            "{err}"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_answer_that_is_not_one_is_refused() {
        let dir = scratch("garbled");
        let bodies = [
            "true",
            "echo 'not json'",
            "echo '{\"cycles\": 4}'",
            "echo '{\"cycles\": 4, \"limit_s\": 30, \"rows\": [{\"plan\": \"p\", \"verdict\": \"maybe\", \"seconds\": 1}]}'",
        ];
        for (index, body) in bodies.iter().enumerate() {
            let runner = runner_printing(&dir, &format!("garbled{index}"), body);
            assert!(
                runner
                    .unit(&[dir.join("t.sv")], &dir.join("work"), false)
                    .is_err(),
                "{body} read as an answer"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_wrong_small_design_stops_the_run_and_a_good_one_names_what_the_host_carries() {
        let dir = scratch("instruments");
        let bad = runner_printing(
            &dir,
            "bad",
            "echo '{\"small_designs\": 8, \"wrong\": [\"a real difference\"]}'",
        );
        let err = bad.instruments(&dir.join("work")).unwrap_err().to_string();
        assert!(
            err.contains("the bench is wrong") && err.contains("a real difference"),
            "{err}"
        );
        let good = runner_printing(
            &dir,
            "good",
            "echo '{\"small_designs\": 8, \"wrong\": [], \"known_tool_bugs\": [\"b\"]}'",
        );
        let got = good.instruments(&dir.join("work")).unwrap();
        assert_eq!(
            (got.small_designs, got.known_tool_bugs),
            (8, vec!["b".to_string()])
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_flags_it_passes_are_the_ones_the_script_reads() {
        let dir = scratch("argv");
        let log = dir.join("argv.txt");
        let runner = runner_printing(
            &dir,
            "argv",
            &format!(
                "echo \"$@\" > {}\necho '{{\"cycles\": 4, \"limit_s\": 30, \"rows\": []}}'",
                log.display()
            ),
        );
        runner
            .unit(
                &[dir.join("a.sv"), dir.join("b.sv")],
                &dir.join("work"),
                true,
            )
            .unwrap();
        let argv = fs::read_to_string(&log).unwrap();
        for piece in [
            "--design",
            "a.sv",
            "b.sv",
            "--work",
            "--cycles 4",
            "--limit 30",
            "--plant",
        ] {
            assert!(argv.contains(piece), "{piece} missing from {argv}");
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_absent_script_or_tool_is_named_and_does_not_read_as_a_failure() {
        let dir = scratch("missing");
        let mut runner = runner_printing(&dir, "fake", "echo 3.14");
        runner.yosys = dir.join("no-such-yosys").display().to_string();
        assert!(runner.missing().unwrap().contains("no-such-yosys"));
        runner.script = dir.join("no-such-script.py");
        assert!(runner.missing().unwrap().contains("no-such-script.py"));
        fs::remove_dir_all(dir).unwrap();
    }
}
