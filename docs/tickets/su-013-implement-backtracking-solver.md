# SU-013: Implement backtracking solver

**Milestone:** Solver and generator  
**Depends on:** [SU-012](./su-012-complete-core-model-test-coverage.md)  
**Spec:** [milestones.md M2](../milestones.md)  
**Rust concepts:** Recursion, `&mut Board` vs clone, `Option`.

## Goal

Add a solver that fills a valid partial board or reports no solution. At each step pick the empty cell with the fewest candidates, so later uniqueness checks stay fast in debug builds.

## Done when

Tests solve a known puzzle and reject an impossible board.
