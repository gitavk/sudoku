# SU-027: Add timer and pause

**Slice:** I. Game info  
**Depends on:** [SU-026](./su-026-display-game-header.md)  
**Spec:** [features.md §8](../features.md)  
**Rust concepts:** `std::time::{Instant, Duration}`, keeping time logic testable.

## Goal

Track elapsed play time and show it in the header. `P` pauses and resumes. Keep the time logic separate from the wall clock so tests do not sleep.

## You see

A clock that runs; `P` stops it.

## Done when

Tests advance a fake clock: running, paused, resumed. `just ci` is green.
