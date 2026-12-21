# SU-006: Survive resize and tiny windows

**Slice:** B. Empty grid  
**Depends on:** [SU-005](./su-005-draw-empty-grid.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Layout arithmetic, `Rect` intersection, avoiding out-of-bounds drawing.

## Goal

The grid is redrawn and re-centered on resize. When the area is too small, show a short message instead of the grid. Drawing never goes outside the area.

## You see

Resize the window freely; a tiny window shows a message instead of a broken grid.

## Done when

Tests render into a very small `TestBackend` without panicking and check the message. `just ci` is green.

## Solution

Redrawing on resize already works: `run` redraws after every event, and a resize is an event. `centered` recomputes the position each time. What is missing is the small-window case.

1. In `src/ui/board_view.rs`, update the imports and the `render` method of `BoardView`:

   ```rust
   use ratatui::{
       buffer::Buffer,
       layout::{Alignment, Rect},
       widgets::{Paragraph, Widget},
   };

   impl Widget for BoardView {
       fn render(self, area: Rect, buf: &mut Buffer) {
           // never draw a grid that does not fit
           if area.width < GRID_WIDTH || area.height < GRID_HEIGHT {
               render_too_small(area, buf);
               return;
           }
           let grid = centered(area, GRID_WIDTH, GRID_HEIGHT);
           draw_lines(buf, grid);
       }
   }
   ```

2. Add the message function:

   ```rust
   fn render_too_small(area: Rect, buf: &mut Buffer) {
       // one row in the middle; `intersection` clips it to `area`,
       // so even a 1x1 area stays in bounds
       let row = Rect::new(area.x, area.y + area.height / 2, area.width, 1).intersection(area);
       Paragraph::new("Window too small")
           .alignment(Alignment::Center)
           .render(row, buf);
   }
   ```

3. Add tests in the `tests` module (the `render` helper is from SU-005):

   ```rust
   fn row_text(buf: &Buffer, y: u16) -> String {
       (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
   }

   #[test]
   fn small_area_shows_message() {
       let buf = render(30, 5);
       assert!(row_text(&buf, 2).contains("Window too small"));
       assert_eq!(buf[(0, 0)].symbol(), " "); // no grid fragments
   }

   #[test]
   fn tiny_areas_do_not_panic() {
       for (w, h) in [(1, 1), (3, 2), (10, 3), (36, 18)] {
           render(w, h);
       }
   }

   #[test]
   fn bigger_area_recenters_the_grid() {
       let buf = render(GRID_WIDTH + 4, GRID_HEIGHT + 2);
       assert_eq!(buf[(2, 1)].symbol(), "┏");
   }
   ```

4. Check: `just run`, resize the window across the 39x21 limit (the border takes 2 columns and 2 rows). `just ci`.
