# SU-020: Count solutions up to two

**Slice:** H. Real puzzles  
**Depends on:** [SU-019](./su-019-implement-backtracking-solver.md)  
**Spec:** [architecture.md Generation](../architecture.md)  
**Rust concepts:** Early exit from recursion, limits.

## Goal

Add a counter that stops as soon as it finds two solutions. It is the uniqueness check for the generator.

## You see

Nothing yet. SU-022 uses it.

## Done when

Tests: a board with 0, 1 and 2+ solutions. `just ci` is green.
