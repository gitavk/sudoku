# SU-017: Define difficulty clue ranges

**Milestone:** Solver and generator  
**Depends on:** [SU-016](./su-016-remove-clues-while-preserving-uniqueness.md)  
**Spec:** [features.md §2](../features.md)  
**Rust concepts:** Enums, `match`, `RangeInclusive`.

## Goal

Add Easy, Normal, and Hard types with the specified clue count ranges (Easy 40-45, Normal 32-36, Hard 26-30).

## Done when

Tests verify the level-to-range mapping.
