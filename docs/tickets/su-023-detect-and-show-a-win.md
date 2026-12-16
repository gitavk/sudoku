# SU-023: Detect and show a win

**Milestone:** Basic TUI  
**Depends on:** [SU-021](./su-021-move-board-cursor.md), [SU-022](./su-022-enter-digits-and-clear-editable-cells.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** Small pure functions, borrowing.

## Goal

Check player input against the solution from one place that runs after every board change (SU-028 reuses it for hints), and show a solved message at completion.

## Done when

A test completes a puzzle and observes win state; incomplete input does not win.
