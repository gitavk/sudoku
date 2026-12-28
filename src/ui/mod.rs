pub mod board_view;

use ratatui::{Frame, widgets::Block};

use crate::app::App;
use board_view::BoardView;

pub fn draw(frame: &mut Frame, app: &App) {
    let block = Block::bordered().title(" Sudoku ");
    // `inner` is the area inside the border: the grid is centered there
    let inner = block.inner(frame.area());
    frame.render_widget(block, frame.area());
    frame.render_widget(
        BoardView {
            board: &app.board,
            cursor: app.cursor,
        },
        inner,
    );
}
