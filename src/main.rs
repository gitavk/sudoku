use std::io::{self, stdout};

use crossterm::{
    event::{self, Event},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};

fn restore_terminal() {
    let _ = execute!(stdout(), LeaveAlternateScreen);
    let _ = disable_raw_mode();
}

fn install_panic_hook() {
    // keep the default hook: it prints the message and the backtrace hint
    let original = std::panic::take_hook();
    // `move` gives the closure ownership of `original`
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        original(info);
    }));
}

struct TerminalGuard;

impl TerminalGuard {
    // setup lives in the constructor, so "guard exists" means "terminal is in game mode"
    fn new() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(stdout(), EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

// `io::Result<()>` lets `?` return any terminal error straight from main
fn main() -> io::Result<()> {
    install_panic_hook();
    // bind to `_guard`, not `_`: plain `_` drops the value at once
    let _guard = TerminalGuard::new()?;

    // temporary, remove after the check:
    // return Err(io::Error::other("forced error"));

    loop {
        if let Event::Key(_) = event::read()? {
            break;
        }
    }

    Ok(())
} // `_guard` drops here and on every early `?` return
