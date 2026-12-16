# SU-034: Confirm before returning to menu

**Milestone:** Menu and game flow  
**Depends on:** [SU-031](./su-031-add-main-menu-and-screen-states.md), [SU-033](./su-033-add-win-results-screen.md)  
**Spec:** [features.md §6](../features.md)  
**Rust concepts:** State machine, a modal confirm state.

## Goal

`Esc` during a game asks for confirmation before returning to the menu; cancel returns to the game. Before SU-041 exists, confirm just returns to the menu and SU-041 adds the save. `Esc` on the win screen returns without a prompt.

## Done when

Tests cover confirm, cancel, and `Esc` on the win screen.
