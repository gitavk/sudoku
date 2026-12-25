use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Quit,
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
}
