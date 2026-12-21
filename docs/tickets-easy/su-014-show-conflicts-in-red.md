# SU-014: Show conflicts in red

**Slice:** F. The game knows the rules  
**Depends on:** [SU-013](./su-013-find-board-conflicts.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Style composition.

## Goal

Draw conflicting cells in an error color. Style priority from the architecture: cursor, conflict, same digit, peer, normal.

## You see

Two 5s in a row turn red.

## Done when

A `TestBackend` test checks the style of a conflicting cell. `just ci` is green.

## Solution

All changes are in `src/ui/board_view.rs`. Instead of more `bool` arguments, `cell_style` takes one `Marks` value. Later tickets add fields to it.

1. Add `Marks` and update `cell_style` (the checks run from highest to lowest priority):

   ```rust
   // why a cell is special; priority: cursor, conflict, (same digit, peer later), normal
   #[derive(Clone, Copy, Default)]
   struct Marks {
       cursor: bool,
       conflict: bool,
   }

   fn cell_style(cell: Cell, marks: Marks) -> Style {
       // base look from the kind of cell (SU-011, SU-012)
       let mut style = Style::new();
       if cell.given {
           style = style.add_modifier(Modifier::BOLD);
       } else if cell.value.is_some() {
           style = style.fg(Color::Blue);
       }
       // `else if`: only the highest-priority mark wins
       if marks.cursor {
           style.add_modifier(Modifier::REVERSED)
       } else if marks.conflict {
           style.fg(Color::Red)
       } else {
           style
       }
   }
   ```

2. In `render`, update the cell loop: compute the conflicts once, before the loops, not per cell.

   ```rust
   use crate::game::rules::conflicts;

   let conflicts = conflicts(self.board);

   // inside the loops
   let marks = Marks {
       cursor: (row, col) == (self.cursor.row, self.cursor.col),
       conflict: conflicts.contains(&(row, col)),
   };
   buf.set_string(x, y, text, cell_style(cell, marks));
   ```

3. Test. The puzzle's first row already has a 5, so a second 5 in that row conflicts:

   ```rust
   #[test]
   fn conflicting_cells_are_red() {
       use crate::game::puzzle::PUZZLE;
       let mut board: Board = PUZZLE.parse().unwrap();
       board.set(0, 2, 5); // empty cell next to the given 5 at (0, 0)
       let cursor = Cursor { row: 8, col: 8 };
       let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, GRID_HEIGHT)).unwrap();
       terminal
           .draw(|f| f.render_widget(BoardView { board: &board, cursor }, f.area()))
           .unwrap();
       let buf = terminal.backend().buffer();
       assert_eq!(buf[(10, 1)].style().fg, Some(Color::Red)); // the new 5
       assert_eq!(buf[(2, 1)].style().fg, Some(Color::Red)); // the given 5
       assert_eq!(buf[(6, 1)].style().fg, None); // the 3 next to it
   }
   ```

4. Check: `just run`, put a 5 next to the 5 in the first row: both turn red; clear it, they go back. `just ci`.
