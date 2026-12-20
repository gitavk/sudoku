# SU-014: Show conflicts in red

**Slice:** F. The game knows the rules  
**Depends on:** [SU-013](./su-013-find-board-conflicts.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Style composition.

## Goal

Draw conflicting cells in an error color. Style priority from the architecture: cursor, conflict, same digit, peer, normal.

## You see

Two 5s in a row turn red.

## Done when

A `TestBackend` test checks the style of a conflicting cell. `just ci` is green.
