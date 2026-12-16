# SU-041a: Continue a saved game

**Milestone:** Persistence and dashboard  
**Depends on:** [SU-031](./su-031-add-main-menu-and-screen-states.md), [SU-040](./su-040-handle-missing-and-corrupt-saves.md), [SU-041](./su-041-save-game-in-progress.md)  
**Spec:** [features.md §6](../features.md), [features.md §7](../features.md)  
**Rust concepts:** `Option` combinators, building app state from loaded data.

## Goal

Load the save at startup, enable Continue when a game in progress exists, and restore it exactly.

## Done when

Temp-directory test confirms the restored game equals the saved one; with no or a corrupt save, Continue stays disabled.
