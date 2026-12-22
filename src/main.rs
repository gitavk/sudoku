use std::io::{self, stdout};

use crossterm::{
    event::{self, Event},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};

// `io::Result<()>` lets `?` return any terminal error straight from main
fn main() -> io::Result<()> {
    // raw mode: keys arrive one by one, with no echo and no Enter needed
    enable_raw_mode()?;
    // alternate screen: a separate buffer, so the shell output survives
    execute!(stdout(), EnterAlternateScreen)?;

    // block until any key is pressed
    loop {
        if let Event::Key(_) = event::read()? {
            break;
        }
    }

    // undo in reverse order
    execute!(stdout(), LeaveAlternateScreen)?;
    disable_raw_mode()
}
