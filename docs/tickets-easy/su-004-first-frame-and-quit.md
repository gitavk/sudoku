# SU-004: Draw a first frame and quit on `q`

**Slice:** A. The program opens  
**Depends on:** [SU-003](./su-003-restore-terminal-on-panic.md)  
**Spec:** [architecture.md Event loop](../architecture.md)  
**Rust concepts:** `loop`, `match` on events, ratatui `Terminal` and `Frame`.

## Goal

Add `ratatui`. Replace the temporary key wait with the event loop, draw a bordered block with a title, and exit on `q`.

## You see

A bordered, titled window; `q` exits cleanly.

## Done when

`just run` shows the window and `q` exits with the terminal intact. `just ci` is green.

## Solution

Only the imports, `main` and two new functions change.

1. Add the crate:

   ```sh
   cargo add ratatui
   ```

   ratatui re-exports crossterm. Using `ratatui::crossterm` avoids two versions of crossterm in the build.
   Replace the `crossterm` import below it with this. It moves every crossterm import from SU-003 under `ratatui::crossterm` and adds the new ones:

   ```rust
   use ratatui::{
       Frame, Terminal,
       backend::CrosstermBackend,
       crossterm::{
           event::{self, Event, KeyCode, KeyEventKind},
           execute,
           terminal::{
               EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
           },
       },
       widgets::Block,
   };
   ```

   `restore_terminal` and `TerminalGuard` still use `execute!`, `enable_raw_mode` and the rest, so do not drop them. Then `cargo remove crossterm`, or keep it if `cargo tree -d` shows only one version.

2. Add the drawing function (the imports from step 1 already cover it):

   ```rust
   fn draw(frame: &mut Frame) {
       // the frame knows the screen size; the widget fills the whole area
       frame.render_widget(Block::bordered().title(" Sudoku "), frame.area());
   }
   ```

3. Add the event loop:

   ```rust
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
   ```

4. Rewrite `main`. Remove the temporary key wait: the `loop { if let Event::Key(_) = event::read()? { break; } }`, the trailing `Ok(())` and the commented-out forced-error lines. Keep `install_panic_hook();` and `let _guard = TerminalGuard::new()?;`, in that order. The result:

   ```rust
   fn main() -> io::Result<()> {
       install_panic_hook();
       // bind to `_guard`, not `_`: plain `_` drops the value at once
       let _guard = TerminalGuard::new()?;
       let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
       // no `;` and no `Ok(())`: the Result of `run` is the Result of `main`
       run(&mut terminal)
   } // `_guard` drops here: on `q`, on any `?` return, and (via the hook) on panic
   ```

   The guard still owns raw mode and the alternate screen; the `Terminal` only draws.

   Why the terminal is still restored:

   - `q`: `run` returns `Ok(())`, `main` returns, `_guard` drops, `Drop` calls `restore_terminal()`.
   - An error from `?` in `run` or in `Terminal::new`: `main` returns early, and `Drop` runs the same way.
   - A panic: the hook calls `restore_terminal()` first, then prints the message on the normal screen.

5. Check: `just run` shows the bordered window, `q` exits cleanly. Then `just ci`.
