# SU-025: Add three-use hints

**Slice:** I. Game info  
**Depends on:** [SU-024](./su-024-new-random-game-each-run.md)  
**Spec:** [features.md §5](../features.md)  
**Rust concepts:** Pattern matching with guards, small pure functions.

## Goal

Each game starts with 3 hints. `H` fills the selected cell from the solution, marks it, and locks it. No hint is spent on a given or an already correct cell. A wrong digit is overwritten. With 0 left, show a short message. Show the counter.

## You see

Press `H`: the cell fills, the counter drops.

## Done when

Unit tests for each rule: spends one, none on givens, none at 0, overwrites a wrong value. `just ci` is green.

## Solution

Key choice: `H` (Shift+h) is the hint. Lowercase `h` already moves the cursor left.

1. In `src/game/board.rs`, update `Cell`: a hinted cell is marked and locked, like a given.

   ```rust
   // Cell: add the field
   pub hinted: bool,

   // Cell::is_locked: given or hinted
   self.given || self.hinted
   ```

   Fix the struct literals that no longer compile. In `from_str` use `Cell { value, given: value.is_some(), ..Cell::default() }`; in tests use `..Cell::default()` as well. (`..` copies the remaining fields from a default value.)

2. In `src/game/mod.rs`, update: add the result type, the counter and `use_hint`.

   ```rust
   pub const HINTS: u8 = 3;

   // what happened, so the UI can show a message without the rules knowing about UI
   #[derive(Debug, PartialEq, Eq)]
   pub enum HintResult {
       Used,
       Locked,         // a given or an earlier hint
       AlreadyCorrect, // nothing to reveal
       NoHintsLeft,
   }

   // Game: add the field, and set it in `new`: `hints_left: HINTS`
   pub hints_left: u8,

   impl Game {
       pub fn use_hint(&mut self, row: usize, col: usize) -> HintResult {
           let answer = self.solution.cells[row][col].value;
           // guards are checked top to bottom; the first match wins, so the order is the rule order
           match self.board.cells[row][col] {
               cell if cell.is_locked() => HintResult::Locked,
               cell if cell.value == answer => HintResult::AlreadyCorrect,
               _ if self.hints_left == 0 => HintResult::NoHintsLeft,
               _ => {
                   // also reached for a wrong digit: it is simply overwritten
                   let cell = &mut self.board.cells[row][col];
                   cell.value = answer;
                   cell.hinted = true;
                   self.hints_left -= 1;
                   HintResult::Used
               }
           }
       }
   }
   ```

   Tests in the `tests` module (`new_game()` builds a `Game` from `PUZZLE` and `SOLUTION`; cell (0, 2) is empty and its answer is 4):

   ```rust
   fn new_game() -> Game {
       Game::new(PUZZLE.parse().unwrap(), SOLUTION.parse().unwrap(), Difficulty::Easy)
   }

   #[test]
   fn hint_spends_one_and_locks_the_cell() {
       let mut game = new_game();
       assert_eq!(game.use_hint(0, 2), HintResult::Used);
       assert_eq!(game.hints_left, 2);
       assert_eq!(game.board.cells[0][2].value, Some(4));
       assert!(!game.board.set(0, 2, 9)); // locked now
   }

   #[test]
   fn hint_is_not_spent_on_givens_or_correct_cells() {
       let mut game = new_game();
       assert_eq!(game.use_hint(0, 0), HintResult::Locked);
       game.board.set(0, 2, 4);
       assert_eq!(game.use_hint(0, 2), HintResult::AlreadyCorrect);
       assert_eq!(game.hints_left, 3);
   }

   #[test]
   fn no_hint_at_zero() {
       let mut game = new_game();
       game.hints_left = 0;
       assert_eq!(game.use_hint(0, 2), HintResult::NoHintsLeft);
       assert_eq!(game.board.cells[0][2].value, None);
   }

   #[test]
   fn hint_overwrites_a_wrong_digit() {
       let mut game = new_game();
       game.board.set(0, 2, 9);
       assert_eq!(game.use_hint(0, 2), HintResult::Used);
       assert_eq!(game.board.cells[0][2].value, Some(4));
   }
   ```

3. In `src/input.rs`, update: add `Hint` to `Action` and the arm `KeyCode::Char('H') => Some(Action::Hint),` in `from_key`. Characters are case sensitive, so `'H'` and the `'h'` of the cursor keys do not clash.

4. In `src/app.rs`, update: a one-line message for the status row.

   ```rust
   use crate::game::HintResult;

   // App: add the field, `message: None` in `new`
   pub message: Option<&'static str>,

   // update: first line, an old message disappears on the next key
   self.message = None;

   // update: add the arm
   Action::Hint => {
       if self.game.use_hint(self.cursor.row, self.cursor.col) == HintResult::NoHintsLeft {
           self.message = Some("No hints left");
       }
   }
   ```

   Test: with the cursor on the empty cell (0, 2) of a `PUZZLE` game, `Action::Hint` fills it and `app.game.hints_left == 2`; with `hints_left = 0` it sets `app.message`.

5. In `src/ui/board_view.rs`, update `cell_style`: a hinted cell gets its own color. Insert before the `else if cell.value.is_some()` branch:

   ```rust
   } else if cell.hinted {
       style = style.fg(Color::Green);
   ```

6. In `src/ui/mod.rs`, update the status row: show the counter and the message (SU-026 moves the counter to a header).

   ```rust
   let status = if app.game.is_complete() {
       "Solved! Press q to quit.".to_string()
   } else {
       format!("Hints: {}  {}", app.game.hints_left, app.message.unwrap_or(""))
   };
   frame.render_widget(Paragraph::new(status).alignment(Alignment::Center), status_area);
   ```

   This replaces the `if app.game.is_complete() { ... }` block.

7. Check: `just run`, press `H` on an empty cell, the digit appears in green, the counter drops; on the fourth try you see the message. `just ci`.
