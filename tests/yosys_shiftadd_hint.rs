//! Live check of the shiftadd resource hint in ANVIL's two Yosys synthesis paths.

use anvil::downstream::{run_yosys, YosysMode};
use anvil::paths::process_scoped;
use std::fs;
use std::path::Path;

fn indexed_window(offset: u32) -> String {
    format!(
        "module window (
    input logic [7:0] data,
    input logic signed [3:0] position,
    output logic [1:0] selected
);
    wire signed [4:0] low_bit = position - 4'sd{offset};
    assign selected = data[low_bit +: 2];
endmodule
"
    )
}

#[test]
#[ignore = "requires Yosys 0.68+post or another version with the same shiftadd diagnostic"]
fn shiftadd_hint_is_accepted_in_both_yosys_plans() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".cache/scratch")
        .join(process_scoped("yosys-shiftadd-hint"));
    fs::create_dir_all(&dir).expect("create Yosys fixture workspace");

    for (offset, expects_hint) in [(5, true), (4, false)] {
        let stem = format!("offset-{offset}");
        let path = dir.join(format!("{stem}.sv"));
        fs::write(&path, indexed_window(offset)).expect("write the indexed window");
        let invocations = run_yosys(YosysMode::Both, "yosys", &dir, &path, &stem)
            .expect("invoke both ANVIL Yosys plans");
        assert_eq!(invocations.len(), 2);

        for invocation in invocations {
            assert_eq!(invocation.exit_code, Some(0), "{invocation:?}");
            let logs: Vec<_> = [
                invocation.stdout_log.as_ref(),
                invocation.stderr_log.as_ref(),
            ]
            .into_iter()
            .flatten()
            .map(|name| fs::read_to_string(dir.join(name)).expect("read Yosys output"))
            .collect();
            let warnings: Vec<_> = logs
                .iter()
                .flat_map(|log| log.lines())
                .map(str::trim_start)
                .filter(|line| line.starts_with("Warning:") || line.contains(": Warning:"))
                .collect();
            if expects_hint {
                assert_eq!(
                    warnings.len(),
                    1,
                    "{stem} {}: {warnings:?}",
                    invocation.tool
                );
                assert!(warnings[0].contains("for shiftadd optimization"));
                assert!(warnings[0].contains("was ignored to avoid high resource usage"));
            } else {
                assert!(
                    warnings.is_empty(),
                    "{stem} {}: {warnings:?}",
                    invocation.tool
                );
                assert!(logs
                    .iter()
                    .any(|log| log.contains("shiftadd pattern in window")));
            }
            assert!(invocation.success, "{invocation:?}");
        }
    }
}
