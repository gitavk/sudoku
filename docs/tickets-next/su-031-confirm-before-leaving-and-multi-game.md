# SU-031: Confirm before leaving; play several games

**Slice:** J. Screens and flow  
**Depends on:** [SU-030](./su-030-add-win-results-screen.md)  
**Spec:** [features.md §6](../features.md)  
**Rust concepts:** A confirmation state, resetting state between games.

## Goal

`Esc` during a game asks for confirmation. Confirm returns to the menu, cancel stays. Until saving exists in SU-034, leaving discards the game. Play several games in a row without restarting.

## You see

`Esc` asks, then you are back at the menu; the next game starts fresh.

## Done when

Tests for the confirm and cancel paths and for starting a second game. `just ci` is green.
