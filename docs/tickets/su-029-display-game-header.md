# SU-029: Display game header

**Milestone:** Gameplay features  
**Depends on:** [SU-028](./su-028-add-three-use-hint-behavior.md)  
**Spec:** [features.md §2](../features.md), [features.md §5](../features.md)  
**Rust concepts:** Layout, `format!`.

## Goal

Show the difficulty level and remaining hint count in the game header and update the count after a hint.

## Done when

Render test checks the level, and the count before and after a hint.
