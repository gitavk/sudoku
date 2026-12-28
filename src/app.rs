use crate::{
    game::board::Board,
    input::{Action, Direction},
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cursor {
    pub row: usize,
    pub col: usize,
}

impl Cursor {
    // saturating_sub stops at 0, `min(8)` stops at the last index: no wrap, no underflow
    pub fn step(&mut self, direction: Direction) {
        match direction {
            Direction::Up => self.row = self.row.saturating_sub(1),
            Direction::Down => self.row = (self.row + 1).min(8),
            Direction::Left => self.col = self.col.saturating_sub(1),
            Direction::Right => self.col = (self.col + 1).min(8),
        }
    }
}

#[derive(Debug)]
pub struct App {
    pub should_quit: bool,
    pub cursor: Cursor,
    pub board: Board,
}

impl App {
    pub fn new(board: Board) -> Self {
        Self {
            should_quit: false,
            cursor: Cursor::default(),
            board,
        }
    }
    // &mut self: the one method allowed to change the state
    pub fn update(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,
            Action::Move(direction) => self.cursor.step(direction),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quit_action_sets_the_flag() {
        let mut app = App::new(Board::default());
        assert!(!app.should_quit);
        app.update(Action::Quit);
        assert!(app.should_quit);
    }
    #[test]
    fn cursor_stops_at_all_four_edges() {
        let mut cursor = Cursor::default(); // (0, 0)
        cursor.step(Direction::Up);
        cursor.step(Direction::Left);
        assert_eq!(cursor, Cursor { row: 0, col: 0 });

        for _ in 0..20 {
            cursor.step(Direction::Down);
            cursor.step(Direction::Right);
        }
        assert_eq!(cursor, Cursor { row: 8, col: 8 });
    }

    #[test]
    fn move_action_moves_the_cursor() {
        let mut app = App::new(Board::default());
        app.update(Action::Move(Direction::Down));
        app.update(Action::Move(Direction::Right));
        assert_eq!(app.cursor, Cursor { row: 1, col: 1 });
    }
}
