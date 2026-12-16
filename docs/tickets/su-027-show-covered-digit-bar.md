# SU-027: Show covered digit bar

**Milestone:** Gameplay features  
**Depends on:** [SU-011](./su-011-calculate-covered-digits.md), [SU-024](./su-024-generate-an-easy-game-in-the-app.md)  
**Spec:** [features.md §4](../features.md)  
**Rust concepts:** Array iteration, closures.

## Goal

Render digits 1-9 using `covered_digits(&board, &solution)` and dim digits with nine correct copies. The bar updates after every move and hint.

## Done when

Render test checks available and covered styles.
