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

Unit tests build empty and populated boards and tell given cells from entered ones. `Board` and `Cell` are reachable from the library, so `clippy -D warnings` stays quiet without `#[allow]`. `just ci` is green.

## Solution

The order is: write the types, see the problem, fix it. Between steps 2 and 3 `just ci` is red on purpose. Keep that state local and commit only after step 3 is green.

1. **What: create the types.**

   Create `src/game/mod.rs`:

   ```rust
   pub mod board;
   ```

   Create `src/game/board.rs`. Pure rules: no ratatui, no crossterm, no file I/O.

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

   In `src/main.rs`, update: add `mod game;` next to `mod app; mod input; mod ui;`.

   Checkpoint: `just test` passes.

2. **Why: run `just ci` and read the failure.**

   `fmt` and the tests pass, but clippy with `-D warnings` should report `dead_code` for `Cell`, `Board` and their fields.
   In a binary crate an item counts as used only if code reachable from `main` uses it, and nothing uses `Board` until SU-011.
   `#[allow(dead_code)]` would silence the warning, but it is a note to the compiler that you would have to remove again later. Let's look at another way.

3. **How: split into a library plus a thin binary.**

   Public items of a library are never "dead", because code outside the crate may use them.
   So move the modules into a library and keep `main.rs` as a small binary on top of it.
   This does not make `Board` used: nothing touches it until SU-011. It only changes the question the compiler asks, from "does `main` use it?" to "could anyone use it?".

   Create `src/lib.rs`:

   ```rust
   pub mod app;
   pub mod game;
   pub mod input;
   pub mod ui;
   ```

   In `src/main.rs`, update: delete the `mod app; mod input; mod ui; mod game;` lines and the `use crate::app::App;` line, and import from the library instead (use the package name from `Cargo.toml`, `sudoku` here):

   ```rust
   use sudoku::{app::App, input, ui};
   ```

   `TerminalGuard` and the panic hook stay in `main.rs`; they are only needed by the binary.

   Two things to keep in mind:

   - The path must be `pub` all the way: `pub mod game;` in `lib.rs`, `pub mod board;` in `game/mod.rs`, then `pub struct` with `pub` fields. One private link and the warning comes back.
   - `crate::` paths inside `app.rs` and `ui/` keep working, because `crate` now means the library. Only `main.rs` needs the `sudoku::` prefix.

4. **Check:** `just test board`, then `just ci` is green.
