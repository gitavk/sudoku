# SU-016: Remove clues while preserving uniqueness

**Milestone:** Solver and generator  
**Depends on:** [SU-014](./su-014-count-solutions-up-to-two.md), [SU-015](./su-015-generate-a-complete-grid.md)  
**Spec:** [architecture.md Generation](../architecture.md)  
**Rust concepts:** Borrowing vs cloning, `&mut impl Rng`.

## Goal

Remove values from a full grid in random order, keeping a removal only if the puzzle stays uniquely solvable, until a target clue count is reached or no more cells can be removed. Takes `&mut impl Rng` and the target.

## Done when

A seeded test confirms the puzzle has one solution and the clue count is the target (or the best reachable).
