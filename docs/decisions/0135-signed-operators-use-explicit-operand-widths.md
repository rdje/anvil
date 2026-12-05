---
id: signed-operators-use-explicit-operand-widths
title: Signed operators use explicit operand widths
answers:
  - "how will anvil represent signed expressions and casts"
  - "how will signed arithmetic interact with unsigned proofs"
date: 2026-12-05
status: accepted
tags: [capability, signed, width, ir, emission]
evidence: docs/tasks/CAPABILITY-BREADTH-EXPANSION.md (.7b.1) and tests/fixtures/signed_scalar_contract.sv
reverify: 'mkdir -p .cache/scratch && scratch=$(mktemp -d .cache/scratch/signed-contract-check-XXXXXX) && TMPDIR="$PWD/$scratch" iverilog -g2012 -DANVIL_SIGNED_CONTRACT_TEST -s signed_scalar_contract_tb -o "$scratch/reference.vvp" tests/fixtures/signed_scalar_contract.sv && TMPDIR="$PWD/$scratch" vvp "$scratch/reference.vvp"'
---

# 0135 — Signed operators use explicit operand widths

- Date: `2026-12-05`
- Status: accepted design
- Owning leaf: `CAPABILITY-BREADTH-EXPANSION.7b.1`

## Context

ANVIL's DUT graph carries sized bit vectors. Its arithmetic and ordered
comparisons use unsigned interpretation. The interval pass uses unsigned
bounds, and the gate and module identity proofs evaluate bounded bit
vectors. Signed operations need an explicit interpretation so that a
parent expression cannot change a child's shift, comparison, or extension.

## Decision

The operator carries signed interpretation and the graph still carries
fixed-width bit vectors. The validator checks each signed operator's
arity and widths before emission. Generation uses the same width
requirements when choosing operands.

| Operation | Operand contract | Result |
| --- | --- | --- |
| Signed resize | One `W`-bit vector interpreted as two's complement | At width `T`, repeat the sign bit when `T > W` and retain the low bits when `T < W`. |
| Signed comparison | Two equally wide two's-complement vectors | One bit from signed ordering. An unsigned value entering the comparison is zero-extended before its signed interpretation. |
| Signed arithmetic and unary minus | Each operand has the result width and uses two's-complement interpretation | Low `W` result bits, including wrap at the minimum negative value. |
| Arithmetic shift | A `W`-bit value and an unsigned shift amount | `W` bits. Left shift fills zero. Right shift fills the sign bit. Amounts at least `W` yield all fill bits. |

Every stored result exposes its ordinary bit vector. For example,
`4'h8` interpreted as signed widens to `5'h18`. The same bits widen
as an unsigned quantity to `5'h08`, which is positive in five-bit
signed arithmetic. Mixed operands get their own extensions before the
comparison. The shared width must fit the signed operand and leave one
extra bit above the unsigned operand. Signed local declarations, sized
casts and signed literals stay inside the signed expression. An unsigned
cast at its result boundary preserves the bits in an unsigned expression.
The emitter uses the resolved width of a parameterized declaration
where a cast depends on that width.

Each signed form has an explicit operator identity. The bounded gate and
whole-module evaluators compare the result bit vectors. Signed comparisons
order equal-width bit patterns after reversing the sign bit's order.
Signed resize and arithmetic right shift derive their fill from the
source sign bit. An unsigned interval or known-bit analysis may use a
sound transfer for the resulting bits. Until such a transfer is checked,
it treats the result as unknown at its declared width.

## Consequences

Signed generation is opt-in. The existing unsigned operators and their
width rules remain the default. The implementation leaves will exercise
emission, width adaptation and analysis using this contract, followed by
generation in each strategy and signed-form metrics. The authored
reference covers width and expression semantics in isolation.

The language references are IEEE 1800-2023 §§5.7.1, 6.11, 6.24, 11.4.10
and 20.5. [IEEE SystemVerilog standard](https://ieeexplore.ieee.org/document/10458102)
