# SU-002: Create game and UI module skeletons

**Milestone:** Project setup  
**Depends on:** [SU-001](./su-001-add-ratatui-and-crossterm-dependencies.md)  
**Spec:** [architecture.md Module layout](../architecture.md)  
**Rust concepts:** Modules, `mod`, `pub`.

## Goal

Create `src/game/` and `src/ui/` modules and declare them from the crate root.

## Done when

`cargo check` succeeds with both modules present.
