# SU-035: Handle corrupt saves

**Slice:** K. Persistence  
**Depends on:** [SU-034](./su-034-save-game-and-continue.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** Error handling at a boundary, `fs::rename`.

## Goal

A save that fails to parse is renamed to `save.json.bak`, a fresh state is created, and a warning is shown on screen.

## You see

Break the file by hand: the app starts and shows a warning.

## Done when

Test: corrupt input does not crash and leaves a `.bak` file. `just ci` is green.
