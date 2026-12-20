# SU-016: Highlight the cursor's row, column and box

**Slice:** G. Board helpers  
**Depends on:** [SU-015](./su-015-detect-and-show-a-win.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Iterator chains, `impl Iterator`.

## Goal

Add `peers(row, col)` returning the 20 peer cells and highlight them around the cursor.

## You see

A cross-shaped highlight that follows the cursor.

## Done when

Tests: 20 peers at a corner, an edge and the center. Render test: styles differ for row, column, box and cursor. `just ci` is green.
