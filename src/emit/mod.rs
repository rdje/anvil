//! SystemVerilog emitter. IR → text.

pub mod sv;

/// Relative name of the companion header used by DUT assignment macros.
pub const OUTPUT_ASSIGNMENT_HEADER: &str = "anvil_dut_assign.svh";
/// Repository-authored definitions shared by inline and included emission.
pub const OUTPUT_ASSIGNMENT_HEADER_SOURCE: &str = include_str!("anvil_dut_assign.svh");

/// Whether the emitted source references the companion assignment header.
pub(crate) fn references_output_assignment_header(source: &str) -> bool {
    source.lines().any(|line| {
        line.strip_prefix("`include \"")
            .and_then(|name| name.strip_suffix('"'))
            == Some(OUTPUT_ASSIGNMENT_HEADER)
    })
}

/// Write the companion header into an artifact's include directory.
pub fn write_output_assignment_header(dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::write(
        dir.join(OUTPUT_ASSIGNMENT_HEADER),
        OUTPUT_ASSIGNMENT_HEADER_SOURCE,
    )
}

pub use sv::{
    to_sv, to_sv_design, to_sv_design_versioned, to_sv_in_design, to_sv_in_design_versioned,
    to_sv_versioned, write_sv_design_versioned,
};
