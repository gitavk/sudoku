# SU-031: Add main menu and screen states

**Milestone:** Menu and game flow  
**Depends on:** [SU-024](./su-024-generate-an-easy-game-in-the-app.md)  
**Spec:** [features.md §6](../features.md)  
**Rust concepts:** A `Screen` enum, `match (screen, action)`.

## Goal

Add a `Screen` enum and menu options for Continue, New game, Dashboard, and Quit. Continue is disabled until SU-041a.

## Done when

Render and navigation tests cover available menu choices and the disabled Continue.
