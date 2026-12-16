# SU-018: Generate puzzles by difficulty

**Milestone:** Solver and generator  
**Depends on:** [SU-016](./su-016-remove-clues-while-preserving-uniqueness.md), [SU-017](./su-017-define-difficulty-clue-ranges.md)  
**Spec:** [features.md §2](../features.md)  
**Rust concepts:** Structs as return values, retry loops.

## Goal

Generate a `Puzzle { board, solution }` within each level's clue range, with a retry loop when a target cannot be reached (Hard may need it).

## Done when

Seeded tests generate 100 puzzles per level and verify clue counts and uniqueness.
