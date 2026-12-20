# SU-026: Display the game header

**Slice:** I. Game info  
**Depends on:** [SU-025](./su-025-three-use-hints.md)  
**Spec:** [features.md §2](../features.md)  
**Rust concepts:** ratatui `Layout`, `Paragraph`.

## Goal

Add a header with the difficulty and hints left. Move the hint counter there if it was shown elsewhere.

## You see

A header above the board.

## Done when

A render test checks the header text. `just ci` is green.
