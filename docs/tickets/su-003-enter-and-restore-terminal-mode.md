# SU-003: Enter and restore terminal mode

**Milestone:** Project setup  
**Depends on:** [SU-002](./su-002-create-game-and-ui-module-skeletons.md)  
**Spec:** [features.md §9](../features.md)  
**Rust concepts:** `Result` in `main`, restoring state on every exit path (a drop guard is one option).

## Goal

Initialize raw mode and alternate screen, restoring both on normal return and returned errors.

## Done when

Running the app and exiting returns the terminal to normal mode.
