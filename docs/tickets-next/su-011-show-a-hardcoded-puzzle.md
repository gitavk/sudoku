# SU-011: Show a hardcoded puzzle

**Slice:** D. A real puzzle on screen  
**Depends on:** [SU-010](./su-010-parse-and-display-boards.md), [SU-005](./su-005-draw-empty-grid.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** Constants, `&'static str`, ratatui `Style`.

## Goal

Store one puzzle as a constant string in `game/`, parse it into `App`, and draw the digits. Given digits get a different style from empty cells.

## You see

A real Sudoku on screen.

## Done when

A `TestBackend` test checks digit text and the given-cell style. `just ci` is green.
