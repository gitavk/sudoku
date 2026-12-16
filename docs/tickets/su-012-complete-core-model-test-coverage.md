# SU-012: Complete core model test coverage

**Milestone:** Core model  
**Depends on:** [SU-007](./su-007-parse-and-display-boards.md), [SU-008](./su-008-return-peer-cells.md), [SU-009](./su-009-find-board-conflicts.md), [SU-010](./su-010-check-board-completion.md), [SU-011](./su-011-calculate-covered-digits.md)  
**Spec:** [milestones.md M1](../milestones.md)  
**Rust concepts:** `#[cfg(test)]`, shared test helpers.

## Goal

Add edge-case tests for parsing, peers, conflicts, completion, and covered digits.

## Done when

`cargo test` passes for the core model module.
