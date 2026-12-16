# SU-040: Handle missing and corrupt saves

**Milestone:** Persistence and dashboard  
**Depends on:** [SU-031](./su-031-add-main-menu-and-screen-states.md), [SU-038](./su-038-load-and-save-json-data.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** `match` on `Result` and `io::ErrorKind`.

## Goal

Treat missing data as fresh state. Rename corrupt data to `save.json.bak`, start fresh, and show a warning on the menu.

## Done when

Tests verify fresh state and `.bak` recovery without crashing; a render test checks the warning.
