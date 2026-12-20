# SU-037: Add the dashboard screen

**Slice:** K. Persistence  
**Depends on:** [SU-036](./su-036-record-completed-game-statistics.md)  
**Spec:** [features.md §8](../features.md)  
**Rust concepts:** Tables in ratatui, empty states.

## Goal

Add a Dashboard menu item and a screen listing results per difficulty, with "No games yet" for a level with no wins.

## You see

Win a game and see it on the dashboard, even after a restart.

## Done when

Render tests for the empty and the filled states. `just ci` is green.
