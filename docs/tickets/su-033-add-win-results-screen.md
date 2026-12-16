# SU-033: Add win results screen

**Milestone:** Menu and game flow  
**Depends on:** [SU-023](./su-023-detect-and-show-a-win.md), [SU-029](./su-029-display-game-header.md), [SU-030](./su-030-add-game-timer-and-pause.md)  
**Spec:** [features.md §6](../features.md)  
**Rust concepts:** Moving values between states without cloning.

## Goal

Show completion time and hints used after winning.

## Done when

Test verifies the result screen receives the completed game's values.
