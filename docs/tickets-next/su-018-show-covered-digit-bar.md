# SU-018: Show the covered digit bar

**Slice:** G. Board helpers  
**Depends on:** [SU-017](./su-017-highlight-matching-digits.md)  
**Spec:** [features.md §4](../features.md)  
**Rust concepts:** Arrays of `bool`, counting with iterators.

## Goal

Add `covered_digits(&Board, &Solution) -> [bool; 9]` and a digit bar. A digit is covered only when all nine placements match the solution.

## You see

A bar 1-9 where finished digits dim.

## Done when

Tests: a wrong digit does not cover, clearing a cell uncovers, givens count. `just ci` is green.
