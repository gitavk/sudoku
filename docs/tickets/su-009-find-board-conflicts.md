# SU-009: Find board conflicts

**Milestone:** Core model  
**Depends on:** [SU-006](./su-006-define-cell-and-board-types.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** `HashSet`, iterator chains.

## Goal

Report duplicate digits sharing a row, column, or box.

## Done when

Tests cover each conflict type and a conflict-free board.
