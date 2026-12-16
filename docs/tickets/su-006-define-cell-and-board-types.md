# SU-006: Define cell and board types

**Milestone:** Core model  
**Depends on:** [SU-005](./su-005-draw-blank-screen-and-quit.md)  
**Spec:** [architecture.md Data model](../architecture.md)  
**Rust concepts:** Structs, `Option<u8>`, fixed-size arrays, derive macros.

## Goal

Represent the 81 cells with fixed-size data structures. A `Cell` holds `value: Option<u8>` plus `given` and `hinted` flags; a `Board` holds `[[Cell; 9]; 9]`. The `notes` field from the architecture is added only if notes mode is built.

## Done when

Unit tests construct empty and populated boards and tell given cells from entered ones.
