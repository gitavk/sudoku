# SU-022: Enter digits and clear editable cells

**Milestone:** Basic TUI  
**Depends on:** [SU-019](./su-019-add-app-state-and-input-actions.md), [SU-020](./su-020-render-sudoku-board.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** Match guards, `Option`.

## Goal

Handle digits 1-9 and clear keys (`0`, `Backspace`, `Delete`); do not modify given cells. Hinted cells are locked in SU-028.

## Done when

Tests verify entry, clear, and given-cell protection.
