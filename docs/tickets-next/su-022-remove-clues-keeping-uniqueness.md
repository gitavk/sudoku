# SU-022: Remove clues keeping uniqueness

**Slice:** H. Real puzzles  
**Depends on:** [SU-021](./su-021-generate-a-complete-grid.md)  
**Spec:** [architecture.md Generation](../architecture.md)  
**Rust concepts:** Shuffled iteration, ownership when trying a change.

## Goal

Visit cells in random order and remove each one only if the puzzle still has exactly one solution. Stop at a target clue count.

## You see

Nothing yet. SU-023 uses it.

## Done when

Seeded tests: result has one solution and the requested clue count. `just ci` is green.
