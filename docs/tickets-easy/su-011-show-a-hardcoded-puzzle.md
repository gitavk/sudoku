# SU-011: Show a hardcoded puzzle

**Slice:** D. A real puzzle on screen  
**Depends on:** [SU-010](./su-010-parse-and-display-boards.md), [SU-005](./su-005-draw-empty-grid.md)  
**Spec:** [features.md §1](../features.md)  
**Rust concepts:** Constants, `&'static str`, ratatui `Style`.

## Goal

Store one puzzle as a constant string in `game/`, parse it into `App`, and draw the digits. Given digits get a different style from empty cells.

## You see

A real Sudoku on screen.

## Done when

A `TestBackend` test checks digit text and the given-cell style. `just ci` is green.

## Solution

1. Create `src/game/puzzle.rs` and add `pub mod puzzle;` to `src/game/mod.rs`. A well-known puzzle with a unique solution; the solution is used from SU-015 on.

   ```rust
   // '0' = empty cell, row by row
   pub const PUZZLE: &str =
       "530070000600195000098000060800060003400803001700020006060000280000419005000080079";

   pub const SOLUTION: &str =
       "534678912672195348198342567859761423426853791713924856961537284287419635345286179";
   ```

2. In `src/app.rs`, update: `App` now owns the board. `Default` goes away because a board has no sensible default for the game, so use a constructor.

   ```rust
   use crate::game::board::Board;

   // remove `Default` from the derive list of `App`
   // App: add the field
   pub board: Board,

   impl App {
       pub fn new(board: Board) -> Self {
           Self { should_quit: false, cursor: Cursor::default(), board }
       }
       // update() unchanged
   }
   ```

   In the tests of `app.rs`, replace `App::default()` with `App::new(Board::default())`.

3. In `src/main.rs`, update `main`: parse the puzzle at setup and turn a parse error into an `io::Error`, so no `unwrap` is needed in non-test code.

   ```rust
   use sudoku::game::{board::Board, puzzle::PUZZLE};

   // replace `let mut app = App::default();`
   let board: Board = PUZZLE.parse().map_err(io::Error::other)?;
   let mut app = App::new(board);
   ```

4. In `src/ui/board_view.rs`, update: the widget borrows the board (`'a` says "the board must live at least as long as the widget") and paints digits.

   ```rust
   use ratatui::style::Modifier;

   use crate::game::board::{Board, Cell};

   pub struct BoardView<'a> {
       pub board: &'a Board,
       pub cursor: Cursor,
   }

   // `'_`: the impl does not need to name the lifetime
   impl Widget for BoardView<'_> {
       // render: replace the cell loop from SU-008a with
       for row in 0..9 {
           for col in 0..9 {
               let cell = self.board.cells[row][col];
               let is_cursor = (row, col) == (self.cursor.row, self.cursor.col);
               let text = match cell.value {
                   Some(d) => format!(" {d} "),
                   None => "   ".to_string(),
               };
               let (x, y) = cell_pos(grid, row, col);
               buf.set_string(x, y, text, cell_style(cell, is_cursor));
           }
       }
   }

   // one function decides the look of a cell; later tickets add rules here
   fn cell_style(cell: Cell, is_cursor: bool) -> Style {
       let mut style = Style::new();
       if cell.given {
           style = style.add_modifier(Modifier::BOLD);
       }
       if is_cursor {
           style = style.add_modifier(Modifier::REVERSED);
       }
       style
   }
   ```

   In `src/ui/mod.rs`, update `draw`:

   ```rust
   frame.render_widget(BoardView { board: &app.board, cursor: app.cursor }, inner);
   ```

5. Tests in `board_view.rs`. First fix the existing ones: where they build `BoardView { cursor }`, add a board, e.g. `let board = Board::default();` and `BoardView { board: &board, cursor }`. Then add:

   ```rust
   #[test]
   fn digits_are_drawn_and_givens_are_bold() {
       use crate::game::puzzle::PUZZLE;
       let board: Board = PUZZLE.parse().unwrap();
       // cursor far away, so it does not change the style under test
       let cursor = Cursor { row: 8, col: 8 };
       let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, GRID_HEIGHT)).unwrap();
       terminal
           .draw(|f| f.render_widget(BoardView { board: &board, cursor }, f.area()))
           .unwrap();
       let buf = terminal.backend().buffer();
       // cell (0,0) holds a 5: text " 5 " starts at x=1, the digit is at x=2
       assert_eq!(buf[(2, 1)].symbol(), "5");
       assert!(buf[(2, 1)].style().add_modifier.contains(Modifier::BOLD));
       // cell (0,2) is empty: no digit, no bold
       assert_eq!(buf[(10, 1)].symbol(), " ");
       assert!(!buf[(10, 1)].style().add_modifier.contains(Modifier::BOLD));
   }
   ```

6. Check: `just run` shows a real Sudoku with bold clues. `just ci`.
