# SU-010: Check board completion

**Milestone:** Core model  
**Depends on:** [SU-006](./su-006-define-cell-and-board-types.md), [SU-009](./su-009-find-board-conflicts.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** Iterator methods such as `all`.

## Goal

Implement completion checking: every cell filled and no conflicts. For a uniquely solvable puzzle this is the same as matching the solution.

## Done when

Tests cover incomplete, complete, and filled-but-invalid boards.
