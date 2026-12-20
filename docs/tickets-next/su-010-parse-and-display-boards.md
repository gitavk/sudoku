# SU-010: Parse and display boards

**Slice:** D. A real puzzle on screen  
**Depends on:** [SU-009](./su-009-define-cell-and-board-types.md)  
**Spec:** [architecture.md Module layout](../architecture.md)  
**Rust concepts:** Traits `FromStr` and `Display`, custom error type.

## Goal

Parse a board from an 81-character string (`0` or `.` for empty) and print it back.

## You see

Nothing yet. SU-011 uses it.

## Done when

Tests: round trip, wrong length, bad character. `just ci` is green.
