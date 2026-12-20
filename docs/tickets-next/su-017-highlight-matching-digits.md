# SU-017: Highlight cells with the same digit

**Slice:** G. Board helpers  
**Depends on:** [SU-016](./su-016-highlight-row-column-and-box.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Closures, style priority.

## Goal

Cells that hold the same digit as the selected cell get their own highlight, below the cursor and conflict styles.

## You see

Same digits light up.

## Done when

A render test checks the style of a matching cell. `just ci` is green.
