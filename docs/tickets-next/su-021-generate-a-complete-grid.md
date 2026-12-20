# SU-021: Generate a complete grid

**Slice:** H. Real puzzles  
**Depends on:** [SU-020](./su-020-count-solutions-up-to-two.md)  
**Spec:** [architecture.md Generation](../architecture.md)  
**Rust concepts:** The `rand` crate, seeding, shuffling.

## Goal

Add `rand`. Fill an empty grid with randomized backtracking, taking the RNG as a parameter so tests can seed it.

## You see

Nothing yet. SU-022 uses it.

## Done when

Tests with a seeded RNG: grid is full, has no conflicts, and the same seed gives the same grid. `just ci` is green.
