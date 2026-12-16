# SU-019: Add app state and input actions

**Milestone:** Basic TUI  
**Depends on:** [SU-012](./su-012-complete-core-model-test-coverage.md), [SU-018](./su-018-generate-puzzles-by-difficulty.md)  
**Spec:** [architecture.md Event loop](../architecture.md)  
**Rust concepts:** Enums that carry data, `&self` vs `&mut self`.

## Goal

Define the app state: `App`, the selected cell, `Game { board, solution, difficulty, hints_left: 3, elapsed: 0 }` in `game/`, and the input `Action` type with the key-to-action mapping.

## Done when

Unit tests verify the initial state and the key mapping.
