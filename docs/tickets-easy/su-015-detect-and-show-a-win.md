# SU-015: Detect and show a win

**Slice:** F. The game knows the rules  
**Depends on:** [SU-014](./su-014-show-conflicts-in-red.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** Structs that own other structs, a constant solution.

## Goal

Add `Game { board, solution }` with the solution of the hardcoded puzzle. Add `is_complete` and show a solved message when the board is full and matches the solution.

## You see

Finish the puzzle and a message appears.

## Done when

Tests: complete board, one empty cell, one wrong digit. `just ci` is green.

## Solution

1. In `src/game/mod.rs`, update: add `Game`, which owns the board the player edits and the solution it is compared with.

   ```rust
   use board::Board;

   #[derive(Debug, Clone)]
   pub struct Game {
       pub board: Board,
       pub solution: Board,
   }

   impl Game {
       pub fn new(board: Board, solution: Board) -> Self {
           Self { board, solution }
       }

       // compare with the solution, not only "no conflicts": a full board
       // without conflicts is not necessarily the intended one
       pub fn is_complete(&self) -> bool {
           let mine = self.board.cells.iter().flatten();
           let theirs = self.solution.cells.iter().flatten();
           mine.zip(theirs)
               .all(|(a, b)| a.value.is_some() && a.value == b.value)
       }
   }

   #[cfg(test)]
   mod tests {
       use super::*;
       use puzzle::{PUZZLE, SOLUTION};

       // the puzzle with every empty cell filled from the solution
       fn solved_game() -> Game {
           let solution: Board = SOLUTION.parse().unwrap();
           let mut board: Board = PUZZLE.parse().unwrap();
           for row in 0..9 {
               for col in 0..9 {
                   // givens are locked and already correct, so `set` refusing them is fine
                   board.set(row, col, solution.cells[row][col].value.unwrap());
               }
           }
           Game::new(board, solution)
       }

       #[test]
       fn complete_board_is_detected() {
           assert!(solved_game().is_complete());
       }

       #[test]
       fn one_empty_cell_is_not_complete() {
           let mut game = solved_game();
           game.board.clear(0, 2); // (0, 2) is not a given
           assert!(!game.is_complete());
       }

       #[test]
       fn one_wrong_digit_is_not_complete() {
           let mut game = solved_game();
           game.board.set(0, 2, 9); // the solution has 4 there
           assert!(!game.is_complete());
       }
   }
   ```

2. In `src/app.rs`, update: `App` owns a `Game` instead of a `Board`.

   ```rust
   use crate::game::Game;

   // App: replace `pub board: Board` with
   pub game: Game,

   // App::new: replace the parameter and the field
   pub fn new(game: Game) -> Self {
       Self { should_quit: false, cursor: Cursor::default(), game }
   }

   // update: `self.board.set(...)` becomes `self.game.board.set(...)`, same for `clear`
   ```

   In the tests, `App::new(Board::default())` becomes `App::new(Game::new(Board::default(), Board::default()))`.

3. In `src/main.rs`, update `main`:

   ```rust
   use sudoku::game::{Game, board::Board, puzzle::{PUZZLE, SOLUTION}};

   let board: Board = PUZZLE.parse().map_err(io::Error::other)?;
   let solution: Board = SOLUTION.parse().map_err(io::Error::other)?;
   let mut app = App::new(Game::new(board, solution));
   ```

4. In `src/ui/mod.rs`, update `draw`: reserve one line under the board for a status message.

   ```rust
   use ratatui::{
       layout::{Alignment, Constraint, Layout},
       widgets::Paragraph,
   };

   // replace the two lines that render the board
   let [board_area, status_area] =
       Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
   frame.render_widget(
       BoardView { board: &app.game.board, cursor: app.cursor },
       board_area,
   );
   if app.game.is_complete() {
       frame.render_widget(
           Paragraph::new("Solved! Press q to quit.").alignment(Alignment::Center),
           status_area,
       );
   }
   ```

   Render test at the bottom of `src/ui/mod.rs`:

   ```rust
   #[cfg(test)]
   mod tests {
       use ratatui::{Terminal, backend::TestBackend};

       use super::*;
       use crate::game::{Game, board::Board, puzzle::SOLUTION};

       #[test]
       fn solved_message_appears_on_a_complete_board() {
           let solution: Board = SOLUTION.parse().unwrap();
           let app = App::new(Game::new(solution.clone(), solution));
           let mut terminal = Terminal::new(TestBackend::new(60, 24)).unwrap();
           terminal.draw(|frame| draw(frame, &app)).unwrap();
           let buf = terminal.backend().buffer();
           let text: String = buf.content().iter().map(|c| c.symbol()).collect();
           assert!(text.contains("Solved!"));
       }
   }
   ```

5. Check: `just run`, fill in the whole puzzle using the digits of `SOLUTION`; the message shows. `just ci`.
