# SU-008: Move the cursor

**Slice:** C. Cursor  
**Depends on:** [SU-007](./su-007-app-state-and-actions.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** Newtype or tuple state, clamping, `match` guards.

## Goal

Add a cursor to `App`. Arrows and `hjkl` move it and it stops at the edges. Draw the selected cell with a distinct style.

## You see

A highlighted cell that moves and stops at the borders.

## Done when

Unit tests for movement and clamping at all four edges. `just ci` is green.
