pub mod board_view;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    widgets::{Block, Paragraph},
};

use crate::app::App;
use board_view::BoardView;

pub fn draw(frame: &mut Frame, app: &App) {
    let block = Block::bordered().title(" Sudoku ");
    // `inner` is the area inside the border: the grid is centered there
    let inner = block.inner(frame.area());
    frame.render_widget(block, frame.area());
    let [board_area, status_area] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
    frame.render_widget(
        BoardView {
            board: &app.game.board,
            cursor: app.cursor,
        },
        board_area,
    );
    if app.game.is_complete() {
        frame.render_widget(
            Paragraph::new("Solved! Press q to quit.").alignment(Alignment::Center),
            status_area,
        );
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;
    use crate::game::{Game, board::Board, puzzle::SOLUTION};

    #[test]
    fn solved_message_appears_on_a_complete_board() {
        let solution: Board = SOLUTION.parse().unwrap();
        let app = App::new(Game::new(solution.clone(), solution));
        let mut terminal = Terminal::new(TestBackend::new(60, 24)).unwrap();
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let buf = terminal.backend().buffer();
        let text: String = buf.content().iter().map(|c| c.symbol()).collect();
        assert!(text.contains("Solved!"));
    }
}
