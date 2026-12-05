---
id: reset-defined-self-hold-flop-identity
title: Exact reset-defined self-hold flops can merge
answers:
  - "can self-holding flops merge"
  - "what sequential coinductive flop class does ANVIL support"
  - "does ANVIL merge resetless self-hold flops"
  - "does ANVIL merge resetless flops with the same D"
  - "why does exact D equals own Q prove flop equality"
date: 2026-12-05
status: current
tags: [identity, sequential, factorization, coinduction]
evidence: src/ir/compact.rs; book/src/factorization.md; book/src/sequential.md; DEVELOPMENT_NOTES.md
---

ANVIL merges exact reset-defined self-hold flops only when they have the
same width, reset kind, reset value, and `Module::flop_domain`, and each
D input is exactly its own Q. Reset establishes equality; `D == Q`
preserves it on every clock. The exact pass keeps resetless flops
independent, including pairs with the same D input. Such a pair can start
with different Q values before the first active edge. Matching reset,
domain and width are required when the pass merges reset-defined state.

The mutually-recursive-register / swapped-feedback class is no longer an
absolute boundary: the **opt-in** bounded bisimulation pass
([[bisimulation-flop-merge]], default-off) can merge it under
node-id / e-graph. The exact pass here still keeps such flops apart (it
keys each D-cone by its concrete `FlopQ` endpoints). The bisimulation pass
also keeps resetless flops independent because the equality proof needs
a reset base case.
