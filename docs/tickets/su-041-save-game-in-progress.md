# SU-041: Save game in progress

**Milestone:** Persistence and dashboard  
**Depends on:** [SU-034](./su-034-confirm-before-returning-to-menu.md), [SU-038](./su-038-load-and-save-json-data.md), [SU-039](./su-039-write-saves-atomically.md)  
**Spec:** [features.md §7](../features.md), [features.md §6](../features.md)  
**Rust concepts:** Serializing app state, timers (`Instant` vs `Duration`).

## Goal

Persist the board, solution, input, difficulty, hints left, and elapsed time on confirmed `Esc`, on quit, and every N seconds while playing. Clear the saved game on a win.

## Done when

Temp-directory tests confirm the saved game matches the live one and is cleared after a win.
