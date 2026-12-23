use ratatui::{Frame, widgets::Block};

// moved here from main.rs
pub fn draw(frame: &mut Frame) {
    let block = Block::bordered().title(" Sudoku ");
    frame.render_widget(block, frame.area());
}
