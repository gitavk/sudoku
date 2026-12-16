# SU-044: Handle resize and small terminals

**Milestone:** Polish and release  
**Depends on:** [SU-024](./su-024-generate-an-easy-game-in-the-app.md)  
**Spec:** [milestones.md M7](../milestones.md)  
**Rust concepts:** `Rect`, `Event::Resize`.

## Goal

Redraw on resize and show a readable message when the terminal is too small.

## Done when

A `TestBackend` test renders at a tiny size and finds the message. Manual checkpoint: resize during play and use a terminal below minimum size.
