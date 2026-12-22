use std::io::{self, stdout};

use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    crossterm::{
        event::{self, Event, KeyCode, KeyEventKind},
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
    widgets::Block,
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

fn draw(frame: &mut Frame) {
    // the frame knows the screen size; the widget fills the whole area
    frame.render_widget(Block::bordered().title(" Sudoku "), frame.area());
}

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    loop {
        // redraw every iteration: simple, and fast enough for a TUI
        terminal.draw(draw)?;
        match event::read()? {
            // Press only: some terminals also send Release events
            Event::Key(key)
                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') =>
            {
                return Ok(());
            }
            _ => {}
        }
    }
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
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    // no `;` and no `Ok(())`: the Result of `run` is the Result of `main`
    run(&mut terminal)
} // `_guard` drops here: on `q`, on any `?` return, and (via the hook) on panic
