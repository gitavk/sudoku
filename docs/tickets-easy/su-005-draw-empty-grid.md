# SU-005: Draw the empty 9x9 grid

**Slice:** B. Empty grid  
**Depends on:** [SU-004](./su-004-first-frame-and-quit.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** ratatui widgets, `Rect`, `Buffer`, `TestBackend`.

## Goal

Create `ui/board_view.rs` and draw a centered 9x9 grid with thicker lines between 3x3 boxes. No data yet.

## You see

A neat centered grid.

## Done when

A `TestBackend` test checks the box boundaries. `just ci` is green.

## Solution

Layout: each cell is 3 characters wide and 1 row high. Lines sit between cells, so the grid is 37 wide (9 * 3 + 10 lines, each column step is 4) and 19 high (each row step is 2). Lines on index 0, 3, 6, 9 are heavy; they frame the 3x3 boxes.

1. Create `src/ui/mod.rs`:

   ```rust
   pub mod board_view;

   use ratatui::{Frame, widgets::Block};

   use board_view::BoardView;

   // moved here from main.rs
   pub fn draw(frame: &mut Frame) {
       let block = Block::bordered().title(" Sudoku ");
       // `inner` is the area inside the border: the grid is centered there
       let inner = block.inner(frame.area());
       frame.render_widget(block, frame.area());
       frame.render_widget(BoardView, inner);
   }
   ```

2. Create `src/ui/board_view.rs`:

   ```rust
   use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

   pub const GRID_WIDTH: u16 = 37;
   pub const GRID_HEIGHT: u16 = 19;

   // a widget is a value that knows how to paint itself into a buffer
   pub struct BoardView;

   impl Widget for BoardView {
       fn render(self, area: Rect, buf: &mut Buffer) {
           let grid = centered(area, GRID_WIDTH, GRID_HEIGHT);
           draw_lines(buf, grid);
       }
   }

   // saturating_sub: no u16 underflow when the area is smaller than the grid
   fn centered(area: Rect, width: u16, height: u16) -> Rect {
       Rect {
           x: area.x + area.width.saturating_sub(width) / 2,
           y: area.y + area.height.saturating_sub(height) / 2,
           width,
           height,
       }
   }

   // `cell_mut` returns None outside the buffer, so a bad position cannot panic
   fn put(buf: &mut Buffer, x: u16, y: u16, ch: char) {
       if let Some(cell) = buf.cell_mut((x, y)) {
           cell.set_char(ch);
       }
   }

   fn draw_lines(buf: &mut Buffer, grid: Rect) {
       // 10 horizontal and 10 vertical lines: i is the row line, j the column line
       for i in 0..=9u16 {
           let y = grid.y + 2 * i;
           for j in 0..=9u16 {
               let x = grid.x + 4 * j;
               put(buf, x, y, junction(i, j));
               if j < 9 {
                   // 3 dashes between two junctions
                   let dash = if i % 3 == 0 { '━' } else { '─' };
                   for k in 1..4 {
                       put(buf, x + k, y, dash);
                   }
               }
               if i < 9 {
                   let bar = if j % 3 == 0 { '┃' } else { '│' };
                   put(buf, x, y + 1, bar);
               }
           }
       }
   }

   // the crossing character depends on whether each of the two lines is heavy
   fn junction(i: u16, j: u16) -> char {
       let (h, v) = (i % 3 == 0, j % 3 == 0);
       match (i, j) {
           (0, 0) => '┏',
           (0, 9) => '┓',
           (9, 0) => '┗',
           (9, 9) => '┛',
           (0, _) => if v { '┳' } else { '┯' },
           (9, _) => if v { '┻' } else { '┷' },
           (_, 0) => if h { '┣' } else { '┠' },
           (_, 9) => if h { '┫' } else { '┨' },
           _ => match (h, v) {
               (true, true) => '╋',
               (true, false) => '┿',
               (false, true) => '╂',
               (false, false) => '┼',
           },
       }
   }
   ```

3. Add the test at the bottom of `board_view.rs`. `TestBackend` draws into memory, so a test can read single cells:

   ```rust
   #[cfg(test)]
   mod tests {
       use ratatui::{Terminal, backend::TestBackend};

       use super::*;

       fn render(width: u16, height: u16) -> Buffer {
           let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
           terminal
               .draw(|frame| frame.render_widget(BoardView, frame.area()))
               .unwrap();
           terminal.backend().buffer().clone()
       }

       #[test]
       fn box_boundaries_are_heavy() {
           let buf = render(GRID_WIDTH, GRID_HEIGHT);
           assert_eq!(buf[(0, 0)].symbol(), "┏");
           assert_eq!(buf[(36, 18)].symbol(), "┛");
           // heavy box line vs light cell line, vertical and horizontal
           assert_eq!(buf[(12, 1)].symbol(), "┃");
           assert_eq!(buf[(4, 1)].symbol(), "│");
           assert_eq!(buf[(1, 6)].symbol(), "━");
           assert_eq!(buf[(1, 2)].symbol(), "─");
           // crossings
           assert_eq!(buf[(12, 6)].symbol(), "╋");
           assert_eq!(buf[(4, 2)].symbol(), "┼");
       }
   }
   ```

4. In `src/main.rs`, update: add `mod ui;`, delete the old `draw` function and its `Block` import, and call `terminal.draw(ui::draw)?;` in `run`.

5. Check: `just run` shows the framed grid, centered. `just ci`.
