# SU-008a: Show the cursor

**Slice:** C. Cursor  
**Depends on:** [SU-007](./su-007-app-state-and-actions.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** `Copy` structs, `Style` and `Modifier`, a widget that holds data.

## Goal

Add a cursor to `App` and draw the selected cell with a distinct style. It does not move yet: [SU-008b](./su-008b-move-the-cursor.md) adds the movement.

## You see

The top-left cell is highlighted. `q` still quits.

## Done when

A render test checks that the cursor cell is reversed and the others are not. `just ci` is green.

## Solution

Each step may not compile on its own because its files depend on each other. Run the checkpoint after the last step, not before.

1. In `src/app.rs`, update: add `Cursor` and put it into `App`.

   ```rust
   #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
   pub struct Cursor {
       pub row: usize,
       pub col: usize,
   }

   // App: add the field
   pub cursor: Cursor,
   ```

2. Draw it. These two files change together, because `BoardView` now needs a cursor.

   In `src/ui/board_view.rs`, update: the widget gets the cursor and paints every cell.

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

   In `src/ui/mod.rs`, update `draw`: rename `_app` to `app` and build the widget:

   ```rust
   frame.render_widget(BoardView { cursor: app.cursor }, inner);
   ```

3. In `src/ui/board_view.rs`, in the `tests` module: update the `render` helper to `BoardView { cursor: Cursor::default() }`, then add a render test:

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

   Checkpoint: `just test board_view`, `just ci`, then `just run`. The top-left cell is highlighted and does not move yet. `q` still quits.
