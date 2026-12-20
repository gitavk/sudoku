# SU-028: Add the main menu and screen states

**Slice:** J. Screens and flow  
**Depends on:** [SU-027](./su-027-add-timer-and-pause.md)  
**Spec:** [architecture.md Event loop](../architecture.md)  
**Rust concepts:** Enums that carry data, a screen state machine.

## Goal

Add a `Screen` enum and a main menu with New game and Quit. `update` matches on screen and action.

## You see

The app starts on a menu.

## Done when

Tests for the transitions menu to game and menu to quit. `just ci` is green.
