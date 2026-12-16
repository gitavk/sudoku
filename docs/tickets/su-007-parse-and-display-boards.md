# SU-007: Parse and display boards

**Milestone:** Core model  
**Depends on:** [SU-006](./su-006-define-cell-and-board-types.md)  
**Spec:** [milestones.md M1](../milestones.md)  
**Rust concepts:** `FromStr`, `Display`, error enums.

## Goal

Implement 81-character parsing and stable text formatting. Digits `1`-`9` become given cells; `.` and `0` mean empty. `Display` prints empty cells as `.`.

## Done when

Tests cover valid input, invalid length/characters, and round-trip formatting.
