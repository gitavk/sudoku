# SU-011: Calculate covered digits

**Milestone:** Core model  
**Depends on:** [SU-006](./su-006-define-cell-and-board-types.md)  
**Spec:** [features.md §4](../features.md)  
**Rust concepts:** Type aliases, `[bool; 9]`, closures.

## Goal

Add a `Solution` type alias and `covered_digits(&Board, &Solution) -> [bool; 9]`. A digit is covered when nine cells hold it and match the solution; wrong entries do not count and given digits do.

## Done when

Tests cover all nine digits, missing copies, wrong entries not counting, and a digit becoming available again after a cell is cleared.
