# SU-006: Survive resize and tiny windows

**Slice:** B. Empty grid  
**Depends on:** [SU-005](./su-005-draw-empty-grid.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Layout arithmetic, `Rect` intersection, avoiding out-of-bounds drawing.

## Goal

The grid is redrawn and re-centered on resize. When the area is too small, show a short message instead of the grid. Drawing never goes outside the area.

## You see

Resize the window freely; a tiny window shows a message instead of a broken grid.

## Done when

Tests render into a very small `TestBackend` without panicking and check the message. `just ci` is green.
