# SU-015: Generate a complete grid

**Milestone:** Solver and generator  
**Depends on:** [SU-013](./su-013-implement-backtracking-solver.md)  
**Spec:** [architecture.md Generation](../architecture.md)  
**Rust concepts:** The `rand` crate, `Rng`, `SeedableRng`, shuffling slices.

## Goal

Add the `rand` crate. Use randomized valid choices to produce a complete Sudoku solution. The function takes `&mut impl Rng` so tests can pass a seeded RNG.

## Done when

A seeded test verifies rows, columns, and boxes each contain 1-9.
