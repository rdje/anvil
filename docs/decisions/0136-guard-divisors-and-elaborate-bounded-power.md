---
id: guard-divisors-and-elaborate-bounded-power
title: Guard zero divisors and elaborate bounded constant powers
answers:
  - "how will anvil prevent division by zero in generated rtl"
  - "how will anvil synthesize a constant exponent"
date: 2026-12-05
status: accepted
tags: [capability, arithmetic, ir, emission, synthesis]
evidence: docs/tasks/CAPABILITY-BREADTH-EXPANSION.md (.7c.1) and tests/fixtures/guarded_arithmetic_contract.sv
reverify: 'mkdir -p .cache/scratch && scratch=$(mktemp -d .cache/scratch/guarded-contract-check-XXXXXX) && TMPDIR="$PWD/$scratch" iverilog -g2012 -DANVIL_GUARDED_ARITHMETIC_TEST -s guarded_arithmetic_contract_tb -o "$scratch/reference.vvp" tests/fixtures/guarded_arithmetic_contract.sv && TMPDIR="$PWD/$scratch" vvp "$scratch/reference.vvp"'
---

# 0136 — Guard zero divisors and elaborate bounded constant powers

## Context

SystemVerilog integer division truncates toward zero. A zero divisor
makes the quotient and remainder unknown. Operand and assignment widths
participate in sizing, while a power's exponent has its own width.
[IEEE 1800-2023 §§11.4.3 and 11.6.1](https://standards.ieee.org/ieee/1800/7743/)

## Decision

Division and remainder take two unsigned operands of the result width
`W`, with `W` positive. Each operator uses this divisor:

```systemverilog
candidate | W'(candidate == '0)
```

For a defined operand, zero becomes one and every nonzero value is
preserved. Division returns the integer quotient. Remainder returns
`a - quotient * divisor` at width `W`. Source unknowns follow
SystemVerilog's four-state behavior. The IR operator carries the guard
semantics so authored operations, generated operations and bounded
proofs use the same divisor.

Power has an unsigned base and result of the same width, from one to
eight bits. The operation carries exponent two or three and exposes one
base operand. Its result is the low `W` bits of the mathematical power.
Evaluate the `**` expressions at elaboration to build one constant
table per width and exponent used. Select its result with the base
bits. The largest table has 256 eight-bit entries. The bounded proof
can compute the same modular power directly.

## Consequences

The authored reference passed 256 input pairs at width four and 65,536
at width eight in Icarus and Verilator. Removing the guard, forcing
every divisor odd and selecting the wrong exponent each fails the
independent reference. The odd-forcing control demonstrates lost even
divisors.

Yosys 0.68+post leaves two `$pow` cells after both synthesis plans
when the variable base is used directly with `** 2'd2` and `** 2'd3`.
The SAT check reports no model for those cells. With elaborated power
tables, both plans map the width-four and width-eight fixtures with
no remaining `$pow`. Both plans prove the width-four combinational
design against its RTL.

The initial generated division and remainder cases will also use
widths up to eight, with their solver costs measured on generated
designs in the owning task tree. The fixture establishes the arithmetic
and synthesis contract. The IR, emission and default-off generator
setting land in subsequent leaves.
