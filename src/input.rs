use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Quit,
    Move(Direction),
}

pub fn from_event(event: Event) -> Option<Action> {
    match event {
        // ignore key releases and repeats; only the press counts
        Event::Key(key) if key.kind == KeyEventKind::Press => from_key(key),
        _ => None,
    }
}

pub fn from_key(key: KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Char('q') => Some(Action::Quit),
        KeyCode::Up | KeyCode::Char('k') => Some(Action::Move(Direction::Up)),
        KeyCode::Down | KeyCode::Char('j') => Some(Action::Move(Direction::Down)),
        KeyCode::Left | KeyCode::Char('h') => Some(Action::Move(Direction::Left)),
        KeyCode::Right | KeyCode::Char('l') => Some(Action::Move(Direction::Right)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q_quits_and_other_keys_do_nothing() {
        assert_eq!(
            from_key(KeyEvent::from(KeyCode::Char('q'))),
            Some(Action::Quit)
        );
        assert_eq!(from_key(KeyEvent::from(KeyCode::Char('x'))), None);
    }

    #[test]
    fn arrows_and_vim_keys_move() {
        let up = Some(Action::Move(Direction::Up));
        assert_eq!(from_key(KeyEvent::from(KeyCode::Up)), up);
        assert_eq!(from_key(KeyEvent::from(KeyCode::Char('k'))), up);
        let right = Some(Action::Move(Direction::Right));
        assert_eq!(from_key(KeyEvent::from(KeyCode::Char('l'))), right);
    }
}
