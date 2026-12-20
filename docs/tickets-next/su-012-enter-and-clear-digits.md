# SU-012: Enter and clear digits

**Slice:** E. Play by hand  
**Depends on:** [SU-011](./su-011-show-a-hardcoded-puzzle.md), [SU-008](./su-008-move-the-cursor.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** `&mut self` methods, returning `bool` or `Result` for rejected moves.

## Goal

Digits 1-9 fill the selected cell. `0`, Backspace and Delete clear it. Given cells cannot be changed.

## You see

You can type into the board; givens refuse to change.

## Done when

Unit tests: set, clear, locked given. `just ci` is green.
