# Summary

[Introduction](introduction.md)

# Using anvil

- [Getting Started](getting-started.md)
- [Tutorial](tutorial.md)
- [Recipes](recipes.md)

# How It Works

- [The Core Idea](core-idea.md)
- [Why Not a Grammar?](why-not-grammar.md)
- [The Fanin Cone Algorithm](algorithm.md)
- [Construction Strategies](construction-strategies.md)
- [The Circuit IR](ir.md)
- [The Factorization Pipeline](factorization.md)
- [Structured Emission Surfaces](structured-emission.md)

# Correctness Guarantees

- [Generation by Construction](by-construction.md)
- [Structural Rules (catalog)](structural-rules.md)
- [Synthesizability as a Subset Constraint](synthesizability.md)
- [What ANVIL Emits, Construct by Construct](construct-inventory.md)
- [Non-Triviality and Dependency Tracking](non-triviality.md)

# Motif Catalogue

- [Sequential Logic: Flops and Cone Boundaries](sequential.md)
- [Signal Sharing: Trees Become DAGs](sharing.md)
- [Hierarchy: Modules of Modules](hierarchy.md)

# Artifact Lanes

- [The Microdesign Lane: Oracle-Backed Const-Expr Artifacts](microdesign-lane.md)
- [The Frontend Lane: Elaboration-Accept Hierarchies](frontend-lane.md)

# Reference

- [Knobs and Reproducibility](knobs.md)
- [Driving anvil from an AI Agent (Introspection + MCP)](agent-mcp.md)
  - [API Reference: Overview & Protocol](api-reference.md)
  - [API Reference: Tools](api-tools.md)
  - [API Reference: Resources & Prompts](api-resources-prompts.md)
  - [API Reference: Introspection & Analysis Schemas](api-introspection.md)
- [FAQ](faq.md)
- [Architecture of the Rust Implementation](architecture.md)
- [What We Explicitly Do Not Do](non-goals.md)
