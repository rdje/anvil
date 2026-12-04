# Default-output review

Review an always-zero shift fold in two flat generated SystemVerilog
artifacts from the same seed and configuration. Run from the repository
root with `yosys`, `iverilog` and `vvp` on `PATH`.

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
`timeout` and `error` leave the audit incomplete. `--sat-timeout` sets the
per-query solver limit in seconds.

The two elaborated port interfaces must agree. The replay uses the scalar
`clk` and active-low `rst_n` of the default profile, then samples every
output after reset under the same full-width inputs. The defaults are
`--cycles 4000 --seed 0`. The report gives defined-sample and mismatch
counts, whether each output changed, and the first mismatch if one occurs.
When the main replay agrees, the tool inverts one continuous candidate
output drive and requires a defined difference on that output. The control
reports the defined sample count for the selected output separately.

`simulation.sample_scope` counts output samples on the paired replay. Each
sample compares one entire output word at one cycle. `defined_samples`
requires both words to contain only `0` and `1`. `unresolved_samples` covers
any word with an unknown bit. `defined_differences` counts unequal words
among the defined samples. An empty output interface is an input error.
Cycles and outputs share a single stimulus trace, so the counts describe
coverage of that trace.

Exit `0` means the SAT audit is complete, every replayed output is defined,
changes and agrees, and the inversion is caught. Exit `1` reports an
incomplete audit or a failed replay or control verdict in JSON. Exit `2`
reports an input or tool execution failure. Per-shift proofs cover the
free-state combinational model. The paired replay covers the sampled input
sequence. Review the shift counts and assignments when assessing the fold.

The self-test checks a shift that can be nonzero with free state, an overshift
that always returns zero, and destination renumbering. It also checks a
130-bit input, real output inversion, and trace verdicts on mismatching,
unknown and constant samples. Transcript controls check a real timeout
marker, an echoed option and a failed process with a success message.
Temporary tool inputs and outputs stay under the ignored
`.cache/scratch/default-output-review/` directory.

[Non-Triviality and Dependency Tracking](../../book/src/non-triviality.md)
describes the historical review.
