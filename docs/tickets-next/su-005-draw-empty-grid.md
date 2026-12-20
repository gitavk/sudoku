# SU-005: Draw the empty 9x9 grid

**Slice:** B. Empty grid  
**Depends on:** [SU-004](./su-004-first-frame-and-quit.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** ratatui widgets, `Rect`, `Buffer`, `TestBackend`.

## Goal

Create `ui/board_view.rs` and draw a centered 9x9 grid with thicker lines between 3x3 boxes. No data yet.

## You see

A neat centered grid.

## Done when

A `TestBackend` test checks the box boundaries. `just ci` is green.
