# SU-016: Highlight the cursor's row, column and box

**Slice:** G. Board helpers  
**Depends on:** [SU-015](./su-015-detect-and-show-a-win.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Iterator chains, `impl Iterator`.

## Goal

Add `peers(row, col)` returning the 20 peer cells and highlight them around the cursor.

## You see

A cross-shaped highlight that follows the cursor.

## Done when

Tests: 20 peers at a corner, an edge and the center. Render test: styles differ for row, column, box and cursor. `just ci` is green.

## Solution

1. In `src/game/rules.rs`, add `peers`: every other cell in the same row, column or box. Walking all 81 cells and filtering is the simplest way to get exactly 20 cells without duplicates.

   ```rust
   // `impl Iterator`: return a lazy iterator without naming its long type
   // `move`: the closure keeps its own copy of row and col
   pub fn peers(row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> {
       (0..81)
           .map(|i| (i / 9, i % 9))
           .filter(move |&(r, c)| {
               (r, c) != (row, col)
                   && (r == row || c == col || (r / 3 == row / 3 && c / 3 == col / 3))
           })
   }
   ```

   Tests (in the `tests` module):

   ```rust
   #[test]
   fn every_cell_has_twenty_peers() {
       // corner, edge, center
       for (row, col) in [(0, 0), (0, 4), (4, 4)] {
           assert_eq!(peers(row, col).count(), 20);
           assert!(!peers(row, col).any(|p| p == (row, col)));
       }
   }
   ```

2. In `src/ui/board_view.rs`, update `Marks`, `cell_style` and `render`:

   ```rust
   use std::collections::HashSet;

   use crate::game::rules::{conflicts, peers};

   // Marks: add the field
   peer: bool,

   // cell_style: add the branch after `else if marks.conflict { ... }`
   } else if marks.peer {
       style.bg(Color::DarkGray)
   } else {

   // render: next to `let conflicts = ...`
   let peers: HashSet<(usize, usize)> = peers(self.cursor.row, self.cursor.col).collect();

   // render: in the `Marks { ... }` literal
   peer: peers.contains(&(row, col)),
   ```

   (The grey is a placeholder; SU-038 chooses the final palette.)

3. Render test. Cursor in the middle, one cell from the row, the column and the box, and one cell outside:

   ```rust
   #[test]
   fn peers_are_highlighted() {
       use crate::game::puzzle::PUZZLE;
       let board: Board = PUZZLE.parse().unwrap();
       let cursor = Cursor { row: 4, col: 4 };
       let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, GRID_HEIGHT)).unwrap();
       terminal
           .draw(|f| f.render_widget(BoardView { board: &board, cursor }, f.area()))
           .unwrap();
       let buf = terminal.backend().buffer();
       // cell (row, col) has its text at x = 4*col+1.., y = 2*row+1
       assert_eq!(buf[(2, 9)].style().bg, Some(Color::DarkGray)); // row: (4, 0)
       assert_eq!(buf[(18, 1)].style().bg, Some(Color::DarkGray)); // column: (0, 4)
       assert_eq!(buf[(14, 7)].style().bg, Some(Color::DarkGray)); // box: (3, 3)
       assert!(buf[(18, 9)].style().add_modifier.contains(Modifier::REVERSED)); // cursor
       assert_eq!(buf[(2, 1)].style().bg, None); // (0, 0) is outside
   }
   ```

4. Check: `just run`, the cross and the box follow the cursor. `just ci`.
