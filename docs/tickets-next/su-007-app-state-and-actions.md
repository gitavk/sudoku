# SU-007: Add `App` state and `Action`

**Slice:** C. Cursor  
**Depends on:** [SU-006](./su-006-survive-resize-and-tiny-windows.md)  
**Spec:** [architecture.md Event loop](../architecture.md)  
**Rust concepts:** Enums, `match`, `&self` vs `&mut self`, separating state from drawing.

## Goal

Add `app.rs` and `input.rs`: an `App` struct, an `Action` enum, a key-to-action mapping and `App::update`. Drawing reads `&App`. Quit goes through `update`.

## You see

Same as before. This ticket exists for SU-008.

## Done when

Unit tests for the key mapping and for quit. Behavior of `just run` is unchanged. `just ci` is green.
