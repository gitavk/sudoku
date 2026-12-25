# SU-012: Enter and clear digits

**Slice:** E. Play by hand  
**Depends on:** [SU-011](./su-011-show-a-hardcoded-puzzle.md), [SU-008b](./su-008b-move-the-cursor.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** `&mut self` methods, returning `bool` or `Result` for rejected moves.

## Goal

Digits 1-9 fill the selected cell. `0`, Backspace and Delete clear it. Given cells cannot be changed.

## You see

You can type into the board; givens refuse to change.

## Done when

Unit tests: set, clear, locked given. `just ci` is green.

## Solution

1. In `src/game/board.rs`, update: the board decides what may change. A method returns `false` when the move is rejected, so the caller can ignore or react.

   ```rust
   impl Cell {
       // one place for "can the player edit this?"; SU-025 adds hinted cells here
       pub fn is_locked(&self) -> bool {
           self.given
       }
   }

   impl Board {
       pub fn set(&mut self, row: usize, col: usize, digit: u8) -> bool {
           let cell = &mut self.cells[row][col];
           if cell.is_locked() || !(1..=9).contains(&digit) {
               return false;
           }
           cell.value = Some(digit);
           true
       }

       pub fn clear(&mut self, row: usize, col: usize) -> bool {
           let cell = &mut self.cells[row][col];
           if cell.is_locked() {
               return false;
           }
           cell.value = None;
           true
       }
   }
   ```

   Tests:

   ```rust
   #[test]
   fn set_and_clear_an_empty_cell() {
       let mut board = Board::default();
       assert!(board.set(4, 4, 7));
       assert_eq!(board.cells[4][4].value, Some(7));
       assert!(board.clear(4, 4));
       assert_eq!(board.cells[4][4].value, None);
   }

   #[test]
   fn givens_cannot_change() {
       let mut board: Board = SAMPLE.parse().unwrap();
       assert!(!board.set(0, 0, 9));
       assert!(!board.clear(0, 0));
       assert_eq!(board.cells[0][0].value, Some(5));
   }

   #[test]
   fn digit_out_of_range_is_rejected() {
       let mut board = Board::default();
       assert!(!board.set(0, 0, 0));
       assert!(!board.set(0, 0, 10));
   }
   ```

2. In `src/input.rs`, update: two new actions and keys.

   ```rust
   // Action: add
   Digit(u8),
   Clear,

   // from_key: add the arms
   // `c @ '1'..='9'` binds the matched char to `c`
   KeyCode::Char(c @ '1'..='9') => Some(Action::Digit(c as u8 - b'0')),
   KeyCode::Char('0') | KeyCode::Backspace | KeyCode::Delete => Some(Action::Clear),
   ```

   Test: `from_key(KeyEvent::from(KeyCode::Char('7')))` equals `Some(Action::Digit(7))`, and `KeyCode::Backspace` gives `Some(Action::Clear)`.

3. In `src/app.rs`, update `update`: the app only forwards the cursor position; the rules stay in `game/`.

   ```rust
   // the bool result (accepted or not) is not needed here
   Action::Digit(d) => {
       self.board.set(self.cursor.row, self.cursor.col, d);
   }
   Action::Clear => {
       self.board.clear(self.cursor.row, self.cursor.col);
   }
   ```

   Test: build an app from `SAMPLE`-like puzzle (`PUZZLE.parse()`), move the cursor to the empty cell (0, 2) with two `Right` moves, `Digit(4)`, check the value; then move to the given (0, 1) and check `Digit(9)` does not change it.

4. In `src/ui/board_view.rs`, update `cell_style`: make the player's own digits look different from the clues.

   ```rust
   use ratatui::style::Color;

   // replace the `if cell.given { ... }` block
   if cell.given {
       style = style.add_modifier(Modifier::BOLD);
   } else if cell.value.is_some() {
       style = style.fg(Color::Blue);
   }
   ```

   (SU-038 revisits all colors in one place.)

5. Check: `just run`, type digits, clear them, try to change a bold clue. `just ci`.
