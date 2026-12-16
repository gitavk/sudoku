# SU-021: Move board cursor

**Milestone:** Basic TUI  
**Depends on:** [SU-019](./su-019-add-app-state-and-input-actions.md), [SU-020](./su-020-render-sudoku-board.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** `match` on key events, bounds checks, `Style`.

## Goal

Handle arrow keys and `h j k l`, keeping selection within the board. Draw the selected cell in reverse video so the cursor is visible.

## Done when

Tests cover all directions and board edges, and a render test checks the cursor cell's style.
