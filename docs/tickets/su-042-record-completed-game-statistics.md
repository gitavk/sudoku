# SU-042: Record completed game statistics

**Milestone:** Persistence and dashboard  
**Depends on:** [SU-033](./su-033-add-win-results-screen.md), [SU-035](./su-035-complete-multi-game-session-flow.md), [SU-039](./su-039-write-saves-atomically.md)  
**Spec:** [features.md §8](../features.md)  
**Rust concepts:** `HashMap`, `Option` combinators, the `chrono` crate.

## Goal

Add the `chrono` crate. Update games started (counted on New game, not Continue), games won, best time, average win time, hints used, and best date (`YYYY-MM-DD` from `chrono::Local`), and write them to the save. A tie does not replace the best time.

## Done when

Unit tests verify first win, faster win, slower win, tie, and non-winning game behavior.
