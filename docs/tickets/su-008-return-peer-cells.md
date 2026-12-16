# SU-008: Return peer cells

**Milestone:** Core model  
**Depends on:** [SU-006](./su-006-define-cell-and-board-types.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Iterators, `impl Iterator`.

## Goal

Implement row, column, and box peers without duplicates or the selected cell. Every cell has 20 peers (21 counting itself).

## Done when

Tests cover corner, edge, and center positions; each result has 20 peers.
