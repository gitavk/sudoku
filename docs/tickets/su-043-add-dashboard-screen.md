# SU-043: Add dashboard screen

**Milestone:** Persistence and dashboard  
**Depends on:** [SU-031](./su-031-add-main-menu-and-screen-states.md), [SU-038](./su-038-load-and-save-json-data.md), [SU-042](./su-042-record-completed-game-statistics.md)  
**Spec:** [features.md §8](../features.md)  
**Rust concepts:** Table widgets, iterating a `HashMap` in a fixed order.

## Goal

List per-level results and show "No games yet" for levels without wins.

## Done when

Render test covers populated and empty levels; saved results persist on reload.
