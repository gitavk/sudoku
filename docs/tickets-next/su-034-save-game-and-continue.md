# SU-034: Save the game in progress and Continue it

**Slice:** K. Persistence  
**Depends on:** [SU-033](./su-033-load-and-save-json.md), [SU-031](./su-031-confirm-before-leaving-and-multi-game.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** Restoring state from data, `Option` combinators.

## Goal

Save the game on leaving (after the Esc confirmation), on quit and periodically. A win clears it. Add a Continue item to the menu, shown only when a save exists, that restores board, hints and elapsed time.

## You see

Close the app mid-game, reopen, Continue restores the exact state.

## Done when

Test: saved state restores equal. Manual: restart check. `just ci` is green.
