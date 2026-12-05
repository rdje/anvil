---
id: memory-port-timing-and-write-contracts
title: Define timing and write contracts for additional memory forms
answers:
  - "how will anvil handle simultaneous true dual port writes to the same address"
  - "what do asynchronous memory reads and partial writes mean in anvil"
date: 2026-12-05
status: accepted
tags: [memory, ir, emission, synthesis]
evidence: docs/tasks/CAPABILITY-BREADTH-EXPANSION.md (.7d.1) and tests/fixtures/memory_forms_contract.sv
reverify: 'mkdir -p .cache/scratch && scratch=$(mktemp -d .cache/scratch/memory-forms-check-XXXXXX) && TMPDIR="$PWD/$scratch" iverilog -g2012 -DANVIL_MEMORY_FORMS_TEST -s memory_forms_contract_tb -o "$scratch/reference.vvp" tests/fixtures/memory_forms_contract.sv && TMPDIR="$PWD/$scratch" vvp "$scratch/reference.vvp"'
---

# 0138 — Define timing and write contracts for additional memory forms

## Decision

The three forms share the module clock for writes. Stored words start
undefined. The existing single-port and simple-dual-port forms keep their
current timing and output under the existing configuration.

- **Asynchronous read.** A write updates its addressed word at the declared
  clock edge when enabled. The read continuously selects the word at its own
  address. Changing that address can change the output between edges. The
  read address therefore participates in combinational dependencies and
  cycle checks. The stored word remains state owned by its memory instance.
- **Byte-masked write.** One synchronous write port accepts one enable per
  byte and an overall write enable. A mask bit affects its corresponding
  byte only, starting at the least significant byte for bit zero. This
  form requires a data width of at least two whole bytes. The separately
  addressed registered read samples the old word at the clock edge.
- **True dual port.** Ports A and B have their own address, write enable,
  input word and registered read result. Both writes can take effect in
  one cycle at distinct addresses. Suppress A's write when B is also
  enabled at the same address. Both reads sample the old word on that edge.
  The IR distinguishes the two read endpoints within the same memory.

## Evidence

The authored fixture initializes all four words through the write interfaces,
then enumerates 256 control combinations. Icarus and Verilator agree on 16
same-address collisions, 48 simultaneous writes to distinct addresses,
and 16 asynchronous address changes. All four byte masks occur 32 times
with the write enable asserted. Clocking the asynchronous read, replacing
byte enables with a full-word write, or giving A collision priority each
fails the same reference test.

Yosys 0.68+post retains one `$mem_v2` per module after `memory -nomap`.
The asynchronous form has one clocked write and one unclocked read. The
byte-masked form has one clocked port in each direction and two write-enable
groups of eight bits. The dual-port form has two clocked read and two
clocked write ports. The registered reads have zero transparency masks.
All three pass both ANVIL synthesis plans and Verilator lint.

## Scope

These are shared-clock, read-first contracts for the registered reads.
The evidence covers generic memory inference and the defined behavior of
the templates after initialization through ordinary writes.
