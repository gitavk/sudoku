# SU-007: Add `App` state and `Action`

**Slice:** C. Cursor  
**Depends on:** [SU-006](./su-006-survive-resize-and-tiny-windows.md)  
**Spec:** [architecture.md Event loop](../architecture.md)  
**Rust concepts:** Enums, `match`, `&self` vs `&mut self`, separating state from drawing.

## Goal

Add `app.rs` and `input.rs`: an `App` struct, an `Action` enum, a key-to-action mapping and `App::update`. Drawing reads `&App`. Quit goes through `update`.

## You see

Same as before. This ticket exists for SU-008.

## Done when

Unit tests for the key mapping and for quit. Behavior of `just run` is unchanged. `just ci` is green.

## Solution

Data flow from now on: event, then `Action` (what the user wants), then `App::update` (the only place that changes state), then `ui::draw` (reads state only).

1. Create `src/input.rs`: it turns raw terminal events into actions and knows nothing about the app.

   ```rust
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
           assert_eq!(from_key(KeyEvent::from(KeyCode::Char('q'))), Some(Action::Quit));
           assert_eq!(from_key(KeyEvent::from(KeyCode::Char('x'))), None);
       }
   }
   ```

   Declare it in `src/main.rs` now (`mod input;`, next to `mod ui;`). rust-analyzer ignores files no `mod` declares, so without it go-to-definition fails. Dead-code warnings are expected until step 4 uses the module.

2. Create `src/app.rs`:

   ```rust
   use crate::input::Action;

   // `Default` gives `App::default()` and satisfies clippy's `new_without_default`
   #[derive(Debug, Default)]
   pub struct App {
       pub should_quit: bool,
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
   ```

   Declare it in `src/main.rs` too (`mod app;`). Now `use crate::input::Action;` resolves.

3. In `src/ui/mod.rs`, update `draw`: it takes `&App` (read-only). The name starts with `_` because it is not used yet; SU-008 uses it.

   ```rust
   use crate::app::App;

   pub fn draw(frame: &mut Frame, _app: &App) {
       // body unchanged
   }
   ```

4. In `src/main.rs`, update: import `app::App` and replace `run`:

   ```rust
   fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> io::Result<()> {
       while !app.should_quit {
           terminal.draw(|frame| ui::draw(frame, app))?;
           if let Some(action) = input::from_event(event::read()?) {
               app.update(action);
           }
       }
       Ok(())
   }
   ```

   In `main`, replace the last line with:

   ```rust
   let mut app = App::default();
   run(&mut terminal, &mut app)
   ```

   Remove the now unused `KeyCode`, `KeyEventKind` and `Event` imports from `main.rs`.

5. Check: `just run` behaves as before, `q` quits. Run `just fmt` first so rustfmt sorts the imports (`crate::app::App` goes before `board_view::BoardView`), then `just ci`.
