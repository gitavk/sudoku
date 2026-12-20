# SU-029: Add the difficulty picker

**Slice:** J. Screens and flow  
**Depends on:** [SU-028](./su-028-add-main-menu-and-screens.md)  
**Spec:** [features.md §2](../features.md)  
**Rust concepts:** Moving values between states without cloning.

## Goal

New game opens a picker with Easy, Normal and Hard, then generates a puzzle of that level.

## You see

Choose a level and play it.

## Done when

Tests: picker selection leads to a game of that difficulty. `just ci` is green.
