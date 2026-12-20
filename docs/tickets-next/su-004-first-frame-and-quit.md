# SU-004: Draw a first frame and quit on `q`

**Slice:** A. The program opens  
**Depends on:** [SU-003](./su-003-restore-terminal-on-panic.md)  
**Spec:** [architecture.md Event loop](../architecture.md)  
**Rust concepts:** `loop`, `match` on events, ratatui `Terminal` and `Frame`.

## Goal

Add `ratatui`. Replace the temporary key wait with the event loop, draw a bordered block with a title, and exit on `q`.

## You see

A bordered, titled window; `q` exits cleanly.

## Done when

`just run` shows the window and `q` exits with the terminal intact. `just ci` is green.
