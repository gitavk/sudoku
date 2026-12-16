# SU-005: Draw blank screen and quit

**Milestone:** Project setup  
**Depends on:** [SU-004](./su-004-restore-terminal-on-panic.md)  
**Spec:** [architecture.md Event loop](../architecture.md)  
**Rust concepts:** `loop`, `match` on events.

## Goal

Add the event loop and empty frame; exit on `q`.

## Done when

`just run` displays a blank TUI and `q` exits cleanly.
