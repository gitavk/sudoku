# SU-035: Complete multi-game session flow

**Milestone:** Menu and game flow  
**Depends on:** [SU-031](./su-031-add-main-menu-and-screen-states.md), [SU-032](./su-032-add-difficulty-picker-and-new-game.md), [SU-033](./su-033-add-win-results-screen.md), [SU-034](./su-034-confirm-before-returning-to-menu.md)  
**Spec:** [features.md §6](../features.md)  
**Rust concepts:** Integration of the screen state machine.

## Goal

Connect menu, new game, win screen, and return to menu without restarting.

## Done when

Manual checkpoint: play two sessions in one process.
