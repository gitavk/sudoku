# SU-018: Show the covered digit bar

**Slice:** G. Board helpers  
**Depends on:** [SU-017](./su-017-highlight-matching-digits.md)  
**Spec:** [features.md §4](../features.md)  
**Rust concepts:** Arrays of `bool`, counting with iterators.

## Goal

Add `covered_digits(&Board, &Solution) -> [bool; 9]` and a digit bar. A digit is covered only when all nine placements match the solution.

## You see

A bar 1-9 where finished digits dim.

## Done when

Tests: a wrong digit does not cover, clearing a cell uncovers, givens count. `just ci` is green.

## Solution

"Solution" in the ticket is the solved `Board` that `Game` already holds (`game.solution`), so no new type is needed.

1. In `src/game/rules.rs`, add the function. It starts from "all covered" and switches a digit off at the first cell that does not match the solution.

   ```rust
   // index 0 is digit 1, index 8 is digit 9
   pub fn covered_digits(board: &Board, solution: &Board) -> [bool; 9] {
       let mut covered = [true; 9];
       let pairs = board.cells.iter().flatten().zip(solution.cells.iter().flatten());
       for (mine, correct) in pairs {
           let Some(digit) = correct.value else {
               continue;
           };
           if mine.value != Some(digit) {
               covered[usize::from(digit) - 1] = false;
           }
       }
       covered
   }
   ```

   Tests (they need `use super::super::puzzle::{PUZZLE, SOLUTION};` or the full `crate::game::puzzle` path):

   ```rust
   fn parsed(text: &str) -> Board {
       text.parse().unwrap()
   }

   // the puzzle with every empty cell filled from the solution
   fn filled() -> Board {
       let solution = parsed(SOLUTION);
       let mut board = parsed(PUZZLE);
       for row in 0..9 {
           for col in 0..9 {
               board.set(row, col, solution.cells[row][col].value.unwrap());
           }
       }
       board
   }

   #[test]
   fn givens_alone_cover_nothing_but_a_full_board_covers_all() {
       let solution = parsed(SOLUTION);
       assert_eq!(covered_digits(&parsed(PUZZLE), &solution), [false; 9]);
       assert_eq!(covered_digits(&filled(), &solution), [true; 9]);
   }

   #[test]
   fn a_wrong_digit_does_not_cover() {
       let mut board = filled();
       board.set(0, 2, 9); // the solution has a 4 there
       let covered = covered_digits(&board, &parsed(SOLUTION));
       assert!(!covered[3]); // digit 4 lost a placement
       assert!(covered[8]); // the extra 9 does not uncover 9: all its own cells still match
   }

   #[test]
   fn clearing_a_cell_uncovers() {
       let mut board = filled();
       board.clear(0, 2);
       assert!(!covered_digits(&board, &parsed(SOLUTION))[3]);
   }
   ```

2. Create `src/ui/digit_bar.rs` and add `pub mod digit_bar;` to `src/ui/mod.rs`. In `board_view.rs`, make `centered` public: `pub fn centered(...)`. The bar uses it so its digits line up with the grid columns.

   ```rust
   use ratatui::{buffer::Buffer, layout::Rect, style::{Color, Style}, widgets::Widget};

   use super::board_view::{GRID_WIDTH, centered};

   pub struct DigitBar {
       pub covered: [bool; 9],
   }

   impl Widget for DigitBar {
       fn render(self, area: Rect, buf: &mut Buffer) {
           let x0 = centered(area, GRID_WIDTH, 1).x;
           for (i, covered) in self.covered.iter().enumerate() {
               // a finished digit is dimmed
               let style = if *covered { Style::new().fg(Color::DarkGray) } else { Style::new() };
               // 4 columns per digit: it sits under the middle of a grid column
               buf.set_string(x0 + 4 * i as u16 + 2, area.y, (i + 1).to_string(), style);
           }
       }
   }

   #[cfg(test)]
   mod tests {
       use ratatui::{Terminal, backend::TestBackend};

       use super::*;

       #[test]
       fn covered_digits_are_dimmed() {
           let covered = [true, false, false, false, false, false, false, false, false];
           let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, 1)).unwrap();
           terminal
               .draw(|f| f.render_widget(DigitBar { covered }, f.area()))
               .unwrap();
           let buf = terminal.backend().buffer();
           assert_eq!(buf[(2, 0)].symbol(), "1");
           assert_eq!(buf[(2, 0)].style().fg, Some(Color::DarkGray));
           assert_eq!(buf[(6, 0)].style().fg, None);
       }
   }
   ```

3. In `src/ui/mod.rs`, update `draw`: add a row for the bar and render it.

   ```rust
   use crate::game::rules::covered_digits;
   use digit_bar::DigitBar;

   let [board_area, bar_area, status_area] = Layout::vertical([
       Constraint::Min(0),
       Constraint::Length(1),
       Constraint::Length(1),
   ])
   .areas(inner);
   // after the BoardView line
   let covered = covered_digits(&app.game.board, &app.game.solution);
   frame.render_widget(DigitBar { covered }, bar_area);
   ```

   The window now needs 2 more rows (bar and status): 23 rows in total.

4. Check: `just run`, fill all nine placements of a digit correctly; it dims. `just ci`.
