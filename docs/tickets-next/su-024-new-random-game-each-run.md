# SU-024: Start a new random game each run

**Slice:** H. Real puzzles  
**Depends on:** [SU-023](./su-023-difficulty-levels-and-generation.md), [SU-019](./su-019-implement-backtracking-solver.md)  
**Spec:** [features.md §2](../features.md)  
**Rust concepts:** Wiring modules together, ownership of `App`.

## Goal

Build the game in `App` with the generator and drop the hardcoded puzzle and the temporary `S` key. Keep the hardcoded puzzle and solution as test fixtures.

## You see

A different Easy puzzle on every launch, playable to a win.

## Done when

A test checks that a generated game has a valid solution. Manual: solve one. `just ci` is green.
