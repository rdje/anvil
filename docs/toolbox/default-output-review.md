# Default-output review

Audit the shifts in two flat generated SystemVerilog artifacts from the same
seed and configuration. Run the command from the repository root with Yosys
on `PATH`.

```bash
python3 scripts/default_output_review.py .cache/scratch/review/before.sv .cache/scratch/review/after.sv
python3 scripts/default_output_review.py --self-test
```

Each artifact gets its own list of direct shift assignments. The tool reads the
destination width from the elaborated graph and frees flip-flop outputs before
asking Yosys whether each destination is zero for every assignment. Emitted
wire names belong to their own artifact. Compare the counts across revisions
and use each artifact's list for inspection.

The JSON report lists the assignment, width and verdict for each shift. A
`zero` verdict is an exhaustive combinational proof under the free-state
model. `nonzero` means the solver found an assignment with a nonzero result.
`timeout` and `error` leave an audit incomplete. The exit status is `0` for
a complete audit, `1` for an incomplete audit and `2` for an input or tool
preparation failure. `--sat-timeout` sets the per-query solver limit in seconds.

The self-test checks a shift that can be nonzero with free state, an overshift
that always returns zero, and destination renumbering. Transcript controls
check a real timeout marker, an echoed option and a failed process with a
success message. Temporary tool inputs and outputs stay under the ignored
`.cache/scratch/default-output-review/` directory.

This audit covers direct shifts in flat concrete modules. A whole-output
equivalence claim needs additional evidence about the interface and state
over time. [Non-Triviality and Dependency Tracking](../../book/src/non-triviality.md)
describes the historical review.
