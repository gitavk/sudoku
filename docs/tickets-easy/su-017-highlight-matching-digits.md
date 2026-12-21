# SU-017: Highlight cells with the same digit

**Slice:** G. Board helpers  
**Depends on:** [SU-016](./su-016-highlight-row-column-and-box.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Closures, style priority.

## Goal

Cells that hold the same digit as the selected cell get their own highlight, below the cursor and conflict styles.

## You see

Same digits light up.

## Done when

A render test checks the style of a matching cell. `just ci` is green.

## Solution

All changes are in `src/ui/board_view.rs`. The priority list is now complete: cursor, conflict, same digit, peer, normal.

1. In `render`, find the digit under the cursor once, before the loops:

   ```rust
   let selected = self.board.cells[self.cursor.row][self.cursor.col].value;
   ```

2. Update `Marks`, `cell_style` and the `Marks { .. }` literal:

   ```rust
   // Marks: add the field
   same_digit: bool,

   // cell_style: add the branch between `conflict` and `peer`
   } else if marks.same_digit {
       style.bg(Color::Yellow).fg(Color::Black)
   } else if marks.peer {

   // Marks literal in render: an empty cursor cell highlights nothing,
   // so check `is_some()` before comparing
   same_digit: selected.is_some() && cell.value == selected,
   ```

3. Test: the cursor is on the 5 at (0, 0); the other 5 in the puzzle, at (1, 5), is not its peer, so only the new rule can color it:

   ```rust
   #[test]
   fn cells_with_the_selected_digit_are_highlighted() {
       use crate::game::puzzle::PUZZLE;
       let board: Board = PUZZLE.parse().unwrap();
       let cursor = Cursor { row: 0, col: 0 };
       let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, GRID_HEIGHT)).unwrap();
       terminal
           .draw(|f| f.render_widget(BoardView { board: &board, cursor }, f.area()))
           .unwrap();
       let buf = terminal.backend().buffer();
       // (1, 5): x = 4*5+1+1 = 22, y = 2*1+1 = 3
       assert_eq!(buf[(22, 3)].style().bg, Some(Color::Yellow));
       // (1, 0) holds a 6 and is a peer: peer color, not the digit color
       assert_eq!(buf[(2, 3)].style().bg, Some(Color::DarkGray));
   }
   ```

4. Check: `just run`, move onto a digit, all equal digits light up. `just ci`.
