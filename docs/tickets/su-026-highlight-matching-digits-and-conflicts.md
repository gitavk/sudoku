# SU-026: Highlight matching digits and conflicts

**Milestone:** Gameplay features  
**Depends on:** [SU-025](./su-025-highlight-cursor-row-column-and-box.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** `HashSet`, style priority (cursor, conflict, same digit, peer, normal).

## Goal

Style same-value cells distinctly and mark duplicate values as errors.

## Done when

Render tests cover matching digits and row, column, and box conflicts.
