# SU-009: Define `Cell` and `Board` types

**Slice:** D. A real puzzle on screen  
**Depends on:** [SU-008b](./su-008b-move-the-cursor.md)  
**Spec:** [architecture.md Data model](../architecture.md)  
**Rust concepts:** Structs, `Option<u8>`, fixed-size arrays, derive macros.

## Goal

In `game/board.rs`, add `Cell { value: Option<u8>, given: bool }` and `Board { cells: [[Cell; 9]; 9] }`. Keep `hinted` and `notes` out until a ticket needs them. `game/` must not import ratatui or crossterm.

## You see

Nothing yet. SU-010 uses it.

## Done when

Unit tests build empty and populated boards and tell given cells from entered ones. `just ci` is green.

## Solution

1. Dead-code problem first. `Board` is not used by the program until SU-011, and in a binary crate `clippy -D warnings` rejects unused items. `#[allow]` is forbidden by the project rules, so use the standard fix: split into a library plus a thin binary. Public items of a library are never "dead".

   Create `src/lib.rs`:

   ```rust
   pub mod app;
   pub mod game;
   pub mod input;
   pub mod ui;
   ```

   In `src/main.rs`, update: delete the `mod app; mod input; mod ui;` lines and import from the library instead (use the package name from `Cargo.toml`, `sudoku` here):

   ```rust
   use sudoku::{app::App, input, ui};
   ```

   `TerminalGuard` and the panic hook stay in `main.rs`; they are only needed by the binary.

2. Create `src/game/mod.rs` (skip if it exists, just add the line):

   ```rust
   pub mod board;
   ```

3. Create `src/game/board.rs`. Pure rules: no ratatui, no crossterm, no file I/O.

   ```rust
   // Copy: a Cell is tiny, so passing it around by value is simpler than references
   #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
   pub struct Cell {
       // None = empty
       pub value: Option<u8>,
       // true = part of the puzzle, the player must not change it
       pub given: bool,
   }

   // [[Cell; 9]; 9]: sizes are part of the type, so a board can never be 8x10
   #[derive(Debug, Clone, Default, PartialEq, Eq)]
   pub struct Board {
       pub cells: [[Cell; 9]; 9],
   }

   #[cfg(test)]
   mod tests {
       use super::*;

       #[test]
       fn default_board_is_empty() {
           let board = Board::default();
           assert!(board.cells.iter().flatten().all(|c| c.value.is_none() && !c.given));
       }

       #[test]
       fn given_and_entered_cells_differ() {
           let mut board = Board::default();
           board.cells[0][0] = Cell { value: Some(5), given: true };
           board.cells[0][1] = Cell { value: Some(3), given: false };
           assert!(board.cells[0][0].given);
           assert!(!board.cells[0][1].given);
           assert_eq!(board.cells[0][1].value, Some(3));
           assert_eq!(board.cells[0][2].value, None);
       }
   }
   ```

4. Check: `just test board`, then `just ci`.
