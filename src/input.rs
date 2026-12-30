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
    Digit(u8),
    Clear,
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
        KeyCode::Char(c @ '1'..='9') => Some(Action::Digit(c as u8 - b'0')),
        KeyCode::Char('0') | KeyCode::Backspace | KeyCode::Delete => Some(Action::Clear),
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

    #[test]
    fn digit_and_clear_keys() {
        assert_eq!(
            from_key(KeyEvent::from(KeyCode::Char('7'))),
            Some(Action::Digit(7))
        );
        assert_eq!(
            from_key(KeyEvent::from(KeyCode::Char('9'))),
            Some(Action::Digit(9))
        );
        let clear = Some(Action::Clear);
        assert_eq!(from_key(KeyEvent::from(KeyCode::Char('0'))), clear);
        assert_eq!(from_key(KeyEvent::from(KeyCode::Backspace)), clear);
        assert_eq!(from_key(KeyEvent::from(KeyCode::Delete)), clear);
    }
}
