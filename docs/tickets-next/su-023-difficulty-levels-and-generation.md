# SU-023: Add difficulty levels and generate by level

**Slice:** H. Real puzzles  
**Depends on:** [SU-022](./su-022-remove-clues-keeping-uniqueness.md)  
**Spec:** [features.md §2](../features.md)  
**Rust concepts:** Enums with methods, ranges, retry loops.

## Goal

Add `Difficulty { Easy, Normal, Hard }` with clue ranges 40-45, 32-36 and 26-30, and `generate(difficulty, &mut rng) -> Game`. If a target cannot be reached, keep the best result or retry.

## You see

Nothing yet. SU-024 uses it.

## Done when

A seeded test generates 100 puzzles per level: clue count within the range and exactly one solution. `just ci` is green.
