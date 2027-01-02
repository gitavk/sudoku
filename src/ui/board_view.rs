use std::collections::HashSet;

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    widgets::{Paragraph, Widget},
};

use crate::{
    app::Cursor,
    game::{
        board::{Board, Cell},
        rules::{conflicts, peers},
    },
};

pub struct BoardView<'a> {
    pub board: &'a Board,
    pub cursor: Cursor,
}

#[derive(Clone, Copy, Default)]
struct Marks {
    cursor: bool,
    conflict: bool,
    peer: bool,
    same_digit: bool,
}

pub const GRID_WIDTH: u16 = 37;
pub const GRID_HEIGHT: u16 = 19;

fn render_too_small(area: Rect, buf: &mut Buffer) {
    // one row in the middle; `intersection` clips it to `area`,
    // so even a 1x1 area stays in bounds
    let row = Rect::new(area.x, area.y + area.height / 2, area.width, 1).intersection(area);
    Paragraph::new("Window too small")
        .alignment(Alignment::Center)
        .render(row, buf);
}

// top-left of the 3-character text area of a cell
fn cell_pos(grid: Rect, row: usize, col: usize) -> (u16, u16) {
    (grid.x + 4 * col as u16 + 1, grid.y + 2 * row as u16 + 1)
}

// a widget is a value that knows how to paint itself into a buffer
impl Widget for BoardView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // never draw a grid that does not fit
        if area.width < GRID_WIDTH || area.height < GRID_HEIGHT {
            render_too_small(area, buf);
            return;
        }
        let grid = centered(area, GRID_WIDTH, GRID_HEIGHT);
        draw_lines(buf, grid);
        let conflicts = conflicts(self.board);
        let peers: HashSet<(usize, usize)> = peers(self.cursor.row, self.cursor.col).collect();
        let selected = self.board.cells[self.cursor.row][self.cursor.col].value;
        for row in 0..9 {
            for col in 0..9 {
                let cell = self.board.cells[row][col];
                let marks = Marks {
                    cursor: (row, col) == (self.cursor.row, self.cursor.col),
                    conflict: conflicts.contains(&(row, col)),
                    peer: peers.contains(&(row, col)),
                    same_digit: selected.is_some() && cell.value == selected,
                };
                let text = match cell.value {
                    Some(d) => format!(" {d} "),
                    None => "   ".to_string(),
                };
                let (x, y) = cell_pos(grid, row, col);
                buf.set_string(x, y, text, cell_style(cell, marks));
            }
        }
    }
}

// one function decides the look of a cell; later tickets add rules here
fn cell_style(cell: Cell, marks: Marks) -> Style {
    let mut style = Style::new();
    if cell.given {
        style = style.add_modifier(Modifier::BOLD);
    } else if cell.value.is_some() {
        style = style.fg(Color::Blue);
    }

    if marks.cursor {
        style = style.add_modifier(Modifier::REVERSED);
    } else if marks.conflict {
        style = style.fg(Color::Red);
    } else if marks.same_digit {
        style = style.bg(Color::Yellow).fg(Color::Black);
    } else if marks.peer {
        style = style.bg(Color::DarkGray);
    }
    style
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
    let (h, v) = (i.is_multiple_of(3), j.is_multiple_of(3));
    match (i, j) {
        (0, 0) => '┏',
        (0, 9) => '┓',
        (9, 0) => '┗',
        (9, 9) => '┛',
        (0, _) => {
            if v {
                '┳'
            } else {
                '┯'
            }
        }
        (9, _) => {
            if v {
                '┻'
            } else {
                '┷'
            }
        }
        (_, 0) => {
            if h {
                '┣'
            } else {
                '┠'
            }
        }
        (_, 9) => {
            if h {
                '┫'
            } else {
                '┨'
            }
        }
        _ => match (h, v) {
            (true, true) => '╋',
            (true, false) => '┿',
            (false, true) => '╂',
            (false, false) => '┼',
        },
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;

    fn render(width: u16, height: u16) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let board = Board::default();
        terminal
            .draw(|frame| {
                frame.render_widget(
                    BoardView {
                        board: &board,
                        cursor: Cursor::default(),
                    },
                    frame.area(),
                )
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }

    #[test]
    fn entered_digits_are_blue_and_givens_are_not() {
        let given = Cell {
            value: Some(5),
            given: true,
        };
        let entered = Cell {
            value: Some(5),
            given: false,
        };
        let empty = Cell {
            value: None,
            given: false,
        };

        assert_eq!(cell_style(entered, Marks::default()).fg, Some(Color::Blue));
        assert_eq!(cell_style(given, Marks::default()).fg, None);
        assert_eq!(cell_style(empty, Marks::default()).fg, None);
    }

    #[test]
    fn conflicting_cells_are_red() {
        use crate::game::puzzle::PUZZLE;
        let mut board: Board = PUZZLE.parse().unwrap();
        board.set(0, 2, 5); // empty cell next to the given 5 at (0, 0)
        let cursor = Cursor { row: 8, col: 8 };
        let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, GRID_HEIGHT)).unwrap();
        terminal
            .draw(|f| {
                f.render_widget(
                    BoardView {
                        board: &board,
                        cursor,
                    },
                    f.area(),
                )
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        assert_eq!(buf[(10, 1)].style().fg, Some(Color::Red)); // the new 5 at (0, 2)
        assert_eq!(buf[(2, 1)].style().fg, Some(Color::Red)); // the given 5 at (0, 0)
        assert_ne!(buf[(6, 1)].style().fg, Some(Color::Red)); // the 3 at (0, 1)
    }

    #[test]
    fn cursor_wins_over_conflict() {
        let cell = Cell {
            value: Some(5),
            given: false,
        };
        let style = cell_style(
            cell,
            Marks {
                cursor: true,
                conflict: true,
                peer: true,
                same_digit: true,
            },
        );
        assert!(style.add_modifier.contains(Modifier::REVERSED));
        assert_ne!(style.fg, Some(Color::Red));
    }

    #[test]
    fn cells_with_the_selected_digit_are_highlighted() {
        use crate::game::puzzle::PUZZLE;
        let board: Board = PUZZLE.parse().unwrap();
        let cursor = Cursor { row: 0, col: 0 };
        let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, GRID_HEIGHT)).unwrap();
        terminal
            .draw(|f| {
                f.render_widget(
                    BoardView {
                        board: &board,
                        cursor,
                    },
                    f.area(),
                )
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        // (1, 5): x = 4*5+1+1 = 22, y = 2*1+1 = 3
        assert_eq!(buf[(22, 3)].style().bg, Some(Color::Yellow));
        // (1, 0) holds a 6 and is a peer: peer color, not the digit color
        assert_eq!(buf[(2, 3)].style().bg, Some(Color::DarkGray));
    }

    #[test]
    fn cursor_cell_is_reversed() {
        let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, GRID_HEIGHT)).unwrap();
        let cursor = Cursor { row: 1, col: 2 };
        let board = Board::default();
        terminal
            .draw(|frame| {
                frame.render_widget(
                    BoardView {
                        board: &board,
                        cursor,
                    },
                    frame.area(),
                )
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        // cell (1, 2) text starts at x = 4*2+1, y = 2*1+1
        assert!(
            buf[(9, 3)]
                .style()
                .add_modifier
                .contains(Modifier::REVERSED)
        );
        assert!(
            !buf[(1, 1)]
                .style()
                .add_modifier
                .contains(Modifier::REVERSED)
        );
    }

    #[test]
    fn peers_are_highlighted() {
        use crate::game::puzzle::PUZZLE;
        let board: Board = PUZZLE.parse().unwrap();
        let cursor = Cursor { row: 4, col: 4 };
        let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, GRID_HEIGHT)).unwrap();
        terminal
            .draw(|f| {
                f.render_widget(
                    BoardView {
                        board: &board,
                        cursor,
                    },
                    f.area(),
                )
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        // cell (row, col) has its text at x = 4*col+1.., y = 2*row+1
        assert_eq!(buf[(2, 9)].style().bg, Some(Color::DarkGray)); // row: (4, 0)
        assert_eq!(buf[(18, 1)].style().bg, Some(Color::DarkGray)); // column: (0, 4)
        assert_eq!(buf[(14, 7)].style().bg, Some(Color::DarkGray)); // box: (3, 3)
        assert!(
            buf[(18, 9)]
                .style()
                .add_modifier
                .contains(Modifier::REVERSED)
        ); // cursor
        assert_eq!(buf[(2, 1)].style().bg, Some(Color::Reset)); // (0, 0) is outside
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

    #[test]
    fn digits_are_drawn_and_givens_are_bold() {
        use crate::game::puzzle::PUZZLE;
        let board: Board = PUZZLE.parse().unwrap();
        // cursor far away, so it does not change the style under test
        let cursor = Cursor { row: 8, col: 8 };
        let mut terminal = Terminal::new(TestBackend::new(GRID_WIDTH, GRID_HEIGHT)).unwrap();
        terminal
            .draw(|f| {
                f.render_widget(
                    BoardView {
                        board: &board,
                        cursor,
                    },
                    f.area(),
                )
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        // cell (0,0) holds a 5: text " 5 " starts at x=1, the digit is at x=2
        assert_eq!(buf[(2, 1)].symbol(), "5");
        assert!(buf[(2, 1)].style().add_modifier.contains(Modifier::BOLD));
        // cell (0,2) is empty: no digit, no bold
        assert_eq!(buf[(10, 1)].symbol(), " ");
        assert!(!buf[(10, 1)].style().add_modifier.contains(Modifier::BOLD));
    }
}
