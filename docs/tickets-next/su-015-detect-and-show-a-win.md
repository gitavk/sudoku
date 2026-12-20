# SU-015: Detect and show a win

**Slice:** F. The game knows the rules  
**Depends on:** [SU-014](./su-014-show-conflicts-in-red.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** Structs that own other structs, a constant solution.

## Goal

Add `Game { board, solution }` with the solution of the hardcoded puzzle. Add `is_complete` and show a solved message when the board is full and matches the solution.

## You see

Finish the puzzle and a message appears.

## Done when

Tests: complete board, one empty cell, one wrong digit. `just ci` is green.
