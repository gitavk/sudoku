# SU-039: Add a help overlay

**Slice:** L. Polish  
**Depends on:** [SU-038](./su-038-add-accessible-colors.md)  
**Spec:** [features.md §6](../features.md)  
**Rust concepts:** Popups, `Clear` widget.

## Goal

`?` opens an overlay that lists the keys; it closes again.

## You see

The key list over the board.

## Done when

Test: the overlay opens and closes. `just ci` is green.
