# SU-030: Add game timer and pause

**Milestone:** Gameplay features  
**Depends on:** [SU-024](./su-024-generate-an-easy-game-in-the-app.md), [SU-029](./su-029-display-game-header.md)  
**Spec:** [features.md §8](../features.md)  
**Rust concepts:** `Duration`, injecting time instead of calling `Instant::now()`.

## Goal

Track elapsed play time through `tick(dt)` so tests need no sleeping. Count only while the game is being played, stop while paused (`P`), and show the time in the header.

## Done when

Unit tests verify elapsed time and pause/resume behavior; a render test checks the displayed time.
