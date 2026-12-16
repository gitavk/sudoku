# SU-028: Add three-use hint behavior

**Milestone:** Gameplay features  
**Depends on:** [SU-024](./su-024-generate-an-easy-game-in-the-app.md)  
**Spec:** [features.md §5](../features.md)  
**Rust concepts:** `&mut self`, enums for outcomes.

## Goal

On `H`, fill the selected editable cell from the solution, enforce the three-hint limit, mark hinted cells with their own color and lock them against editing and clearing. With no hints left, show a short message and do nothing. Run the win check after a hint.

## Done when

Unit tests cover spend, given, exhausted, correct-filled, wrong-value overwrite and hinted-cell locking; a render test checks the hinted color and the message.
