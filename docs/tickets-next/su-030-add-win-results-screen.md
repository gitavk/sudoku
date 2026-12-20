# SU-030: Add the win results screen

**Slice:** J. Screens and flow  
**Depends on:** [SU-029](./su-029-add-difficulty-picker.md), [SU-027](./su-027-add-timer-and-pause.md)  
**Spec:** [features.md §6](../features.md)  
**Rust concepts:** State transitions that consume the old state.

## Goal

On a win, show the time and hints used. `Esc` returns to the menu without a prompt.

## You see

A results screen after winning.

## Done when

Test: win produces the results screen with the right numbers. `just ci` is green.
