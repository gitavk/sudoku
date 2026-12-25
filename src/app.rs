use crate::input::Action;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cursor {
    pub row: usize,
    pub col: usize,
}

// `Default` gives `App::default()` and satisfies clippy's `new_without_default`
#[derive(Debug, Default)]
pub struct App {
    pub should_quit: bool,
    pub cursor: Cursor,
}

impl App {
    // &mut self: the one method allowed to change the state
    pub fn update(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quit_action_sets_the_flag() {
        let mut app = App::default();
        assert!(!app.should_quit);
        app.update(Action::Quit);
        assert!(app.should_quit);
    }
}
