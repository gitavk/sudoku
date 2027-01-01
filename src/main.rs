use std::io::{self, stdout};

use sudoku::{
    app::App,
    game::{
        Game,
        board::Board,
        puzzle::{PUZZLE, SOLUTION},
    },
    input, ui,
};

use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::{
        event, execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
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

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> io::Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, app))?;
        if let Some(action) = input::from_event(event::read()?) {
            app.update(action);
        }
    }
    Ok(())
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
    let board: Board = PUZZLE.parse().map_err(io::Error::other)?;
    let solution: Board = SOLUTION.parse().map_err(io::Error::other)?;
    let mut app = App::new(Game::new(board, solution));
    run(&mut terminal, &mut app)
} // `_guard` drops here: on `q`, on any `?` return, and (via the hook) on panic
