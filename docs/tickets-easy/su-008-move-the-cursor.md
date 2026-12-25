# SU-008: Move the cursor

**Slice:** C. Cursor  
**Depends on:** [SU-007](./su-007-app-state-and-actions.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** Newtype or tuple state, clamping, `match` guards.

## Goal

Add a cursor to `App`. Arrows and `hjkl` move it and it stops at the edges. Draw the selected cell with a distinct style.

## You see

A highlighted cell that moves and stops at the borders.

## Done when

Unit tests for movement and clamping at all four edges. `just ci` is green.

## Solution

Two parts. Part A is the code only: you check it by hand with `just run`. Part B adds the tests: you check them with `just test` and `just ci`. The files in Part A depend on each other, so the crate compiles at two checkpoints only: after step 2 and after step 4. Do not expect `just ci` to pass after step 1 or step 3.

### Part A. Code

1. In `src/input.rs`, update: add `Direction`, a new `Action` variant and the key arms.

   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum Direction {
       Up,
       Down,
       Left,
       Right,
   }

   // Action: add the variant
   Move(Direction),

   // from_key: add the arms before `_ => None`
   KeyCode::Up | KeyCode::Char('k') => Some(Action::Move(Direction::Up)),
   KeyCode::Down | KeyCode::Char('j') => Some(Action::Move(Direction::Down)),
   KeyCode::Left | KeyCode::Char('h') => Some(Action::Move(Direction::Left)),
   KeyCode::Right | KeyCode::Char('l') => Some(Action::Move(Direction::Right)),
   ```

2. In `src/app.rs`, update: add `Cursor` and put it into `App`.

   ```rust
   use crate::input::{Action, Direction};

   #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
   pub struct Cursor {
       pub row: usize,
       pub col: usize,
   }

   impl Cursor {
       // saturating_sub stops at 0, `min(8)` stops at the last index: no wrap, no underflow
       pub fn step(&mut self, direction: Direction) {
           match direction {
               Direction::Up => self.row = self.row.saturating_sub(1),
               Direction::Down => self.row = (self.row + 1).min(8),
               Direction::Left => self.col = self.col.saturating_sub(1),
               Direction::Right => self.col = (self.col + 1).min(8),
           }
       }
   }

   // App: add the field
   pub cursor: Cursor,

   // App::update: add the arm
   Action::Move(direction) => self.cursor.step(direction),
   ```

   Checkpoint: `just ci` and `just run`.
   Nothing new is visible yet, so `just run` only checks that the grid still draws and `q` still quits.

3. In `src/ui/board_view.rs`, update: the widget gets the cursor and paints every cell.

   ```rust
   use ratatui::style::{Modifier, Style};

   use crate::app::Cursor;

   pub struct BoardView {
       pub cursor: Cursor,
   }

   // in render, after `draw_lines(buf, grid);`
   for row in 0..9 {
       for col in 0..9 {
           // REVERSED swaps foreground and background: visible on any theme
           let style = if (row, col) == (self.cursor.row, self.cursor.col) {
               Style::new().add_modifier(Modifier::REVERSED)
           } else {
               Style::new()
           };
           let (x, y) = cell_pos(grid, row, col);
           // `set_string` clips to the buffer, so it never panics
           buf.set_string(x, y, "   ", style);
       }
   }

   // top-left of the 3-character text area of a cell
   fn cell_pos(grid: Rect, row: usize, col: usize) -> (u16, u16) {
       (grid.x + 4 * col as u16 + 1, grid.y + 2 * row as u16 + 1)
   }
   ```

4. In `src/ui/mod.rs`, update `draw`: rename `_app` to `app` and build the widget:

   ```rust
   frame.render_widget(BoardView { cursor: app.cursor }, inner);
   ```

5. Check by hand: `just run`, move with arrows and `hjkl`. The highlight stops at all four borders and `q` still quits.

### Part B. Tests

6. In `src/input.rs`, in the `tests` module:

   ```rust
   #[test]
   fn arrows_and_vim_keys_move() {
       let up = Some(Action::Move(Direction::Up));
       assert_eq!(from_key(KeyEvent::from(KeyCode::Up)), up);
       assert_eq!(from_key(KeyEvent::from(KeyCode::Char('k'))), up);
       let right = Some(Action::Move(Direction::Right));
       assert_eq!(from_key(KeyEvent::from(KeyCode::Char('l'))), right);
   }
   ```

7. In `src/app.rs`, in the `tests` module:

   ```rust
   #[test]
   fn cursor_stops_at_all_four_edges() {
       let mut cursor = Cursor::default(); // (0, 0)
       cursor.step(Direction::Up);
       cursor.step(Direction::Left);
       assert_eq!(cursor, Cursor { row: 0, col: 0 });

       for _ in 0..20 {
           cursor.step(Direction::Down);
           cursor.step(Direction::Right);
       }
       assert_eq!(cursor, Cursor { row: 8, col: 8 });
   }

   #[test]
   fn move_action_moves_the_cursor() {
       let mut app = App::default();
       app.update(Action::Move(Direction::Down));
       app.update(Action::Move(Direction::Right));
       assert_eq!(app.cursor, Cursor { row: 1, col: 1 });
   }
   ```

8. In `src/ui/board_view.rs`, in the `tests` module: update the `render` helper to `BoardView { cursor: Cursor::default() }`, then add a render test:

   ```rust
   #[test]
   fn cursor_cell_is_reversed() {
       let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, GRID_HEIGHT)).unwrap();
       let cursor = Cursor { row: 1, col: 2 };
       terminal
           .draw(|frame| frame.render_widget(BoardView { cursor }, frame.area()))
           .unwrap();
       let buf = terminal.backend().buffer();
       // cell (1, 2) text starts at x = 4*2+1, y = 2*1+1
       assert!(buf[(9, 3)].style().add_modifier.contains(Modifier::REVERSED));
       assert!(!buf[(1, 1)].style().add_modifier.contains(Modifier::REVERSED));
   }
   ```

9. Check: `just test input`, `just test app`, `just test board_view`, then `just ci`.
