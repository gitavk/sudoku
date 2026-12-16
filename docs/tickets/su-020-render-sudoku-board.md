# SU-020: Render Sudoku board

**Milestone:** Basic TUI  
**Depends on:** [SU-019](./su-019-add-app-state-and-input-actions.md)  
**Spec:** [milestones.md M3](../milestones.md)  
**Rust concepts:** ratatui widgets, `Buffer`, `TestBackend`.

## Goal

Draw a 9x9 board with separators for 3x3 boxes.

## Done when

A Ratatui `TestBackend` test checks the board text and boundaries.
