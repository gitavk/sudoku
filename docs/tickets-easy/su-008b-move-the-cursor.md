# SU-008b: Move the cursor

**Slice:** C. Cursor  
**Depends on:** [SU-008a](./su-008a-show-the-cursor.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** Enums, `match`, clamping with `saturating_sub` and `min`.

## Goal

Arrows and `hjkl` move the cursor and it stops at the edges.

## You see

The highlighted cell moves and stops at the borders.

## Done when

Unit tests for movement and clamping at all four edges. `just ci` is green.

## Solution

Input and state change together, because `Action::Move` must be created and handled at the same time. A step may not compile on its own. Run the checkpoint after the last step, not before.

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

   In `src/app.rs`, update: import `Direction`, add `step` to `Cursor` and handle the action.

   ```rust
   use crate::input::{Action, Direction};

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

   // App::update: add the arm
   Action::Move(direction) => self.cursor.step(direction),
   ```

2. Tests.

   In `src/input.rs`, in the `tests` module:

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

   In `src/app.rs`, in the `tests` module:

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

   Checkpoint: `just test input`, `just test app`, `just ci`, then `just run`. Move with arrows and `hjkl`: the highlight moves and stops at all four borders, and `q` still quits.
