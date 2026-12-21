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

1. Add the crate:

   ```sh
   cargo add ratatui
   ```

   ratatui re-exports crossterm. Using `ratatui::crossterm` avoids two versions of crossterm in the build. In `src/main.rs`, change the imports from `crossterm::` to `ratatui::crossterm::`. Then `cargo remove crossterm`, or keep it if `cargo tree -d` shows only one version.

2. In `src/main.rs`, add imports and the drawing function:

   ```rust
   use ratatui::{
       Frame, Terminal,
       backend::CrosstermBackend,
       crossterm::event::{self, Event, KeyCode, KeyEventKind},
       widgets::Block,
   };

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
               Event::Key(key) if key.kind == KeyEventKind::Press => {
                   if key.code == KeyCode::Char('q') {
                       return Ok(());
                   }
               }
               _ => {}
           }
       }
   }
   ```

4. In `main`, update the end: replace the temporary key wait with:

   ```rust
   let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
   run(&mut terminal)
   ```

   The guard still owns raw mode and the alternate screen; the `Terminal` only draws.

5. Check: `just run` shows the bordered window, `q` exits cleanly. Then `just ci`.
