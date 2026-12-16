# SU-025: Highlight cursor row, column, and box

**Milestone:** Gameplay features  
**Depends on:** [SU-024](./su-024-generate-an-easy-game-in-the-app.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Style composition, iterator chains.

## Goal

Style the selected cell's row, column, and box, keeping the cursor style from SU-021 as the strongest.

## Done when

Render test verifies styles for each region and selected cell.
