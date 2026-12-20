# SU-009: Define `Cell` and `Board` types

**Slice:** D. A real puzzle on screen  
**Depends on:** [SU-008](./su-008-move-the-cursor.md)  
**Spec:** [architecture.md Data model](../architecture.md)  
**Rust concepts:** Structs, `Option<u8>`, fixed-size arrays, derive macros.

## Goal

In `game/board.rs`, add `Cell { value: Option<u8>, given: bool }` and `Board { cells: [[Cell; 9]; 9] }`. Keep `hinted` and `notes` out until a ticket needs them. `game/` must not import ratatui or crossterm.

## You see

Nothing yet. SU-010 uses it.

## Done when

Unit tests build empty and populated boards and tell given cells from entered ones. `just ci` is green.
