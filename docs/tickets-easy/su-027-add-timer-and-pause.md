# SU-027: Add timer and pause

**Slice:** I. Game info  
**Depends on:** [SU-026](./su-026-display-game-header.md)  
**Spec:** [features.md §8](../features.md)  
**Rust concepts:** `std::time::{Instant, Duration}`, keeping time logic testable.

## Goal

Track elapsed play time and show it in the header. `P` pauses and resumes. Keep the time logic separate from the wall clock so tests do not sleep.

## You see

A clock that runs; `P` stops it.

## Done when

Tests advance a fake clock: running, paused, resumed. `just ci` is green.

## Solution

Testable time: the timer never reads the clock itself. Every method receives `now: Instant` from the caller, so a test can pass `start + Duration::from_secs(5)` and never sleeps.

1. Create `src/game/timer.rs` and add `pub mod timer;` to `src/game/mod.rs`:

   ```rust
   use std::time::{Duration, Instant};

   // time already counted, plus the moment the current run started (None = paused)
   #[derive(Debug, Clone, Copy, Default)]
   pub struct Timer {
       accumulated: Duration,
       since: Option<Instant>,
   }

   impl Timer {
       pub fn is_running(&self) -> bool {
           self.since.is_some()
       }

       pub fn elapsed(&self, now: Instant) -> Duration {
           let current = self.since.map_or(Duration::ZERO, |s| now.saturating_duration_since(s));
           self.accumulated + current
       }

       pub fn resume(&mut self, now: Instant) {
           if self.since.is_none() {
               self.since = Some(now);
           }
       }

       pub fn pause(&mut self, now: Instant) {
           // `take` leaves None behind: that is the "paused" state
           if let Some(start) = self.since.take() {
               self.accumulated += now.saturating_duration_since(start);
           }
       }

       pub fn toggle(&mut self, now: Instant) {
           if self.is_running() {
               self.pause(now);
           } else {
               self.resume(now);
           }
       }
   }

   #[cfg(test)]
   mod tests {
       use super::*;

       #[test]
       fn counts_only_while_running() {
           let t0 = Instant::now();
           let secs = Duration::from_secs;
           let mut timer = Timer::default();
           assert_eq!(timer.elapsed(t0), secs(0)); // not started

           timer.resume(t0);
           assert_eq!(timer.elapsed(t0 + secs(5)), secs(5));

           timer.pause(t0 + secs(5));
           assert_eq!(timer.elapsed(t0 + secs(100)), secs(5)); // frozen

           timer.resume(t0 + secs(100));
           assert_eq!(timer.elapsed(t0 + secs(103)), secs(8));
       }
   }
   ```

2. In `src/game/mod.rs`, update `Game`: add the field `pub timer: Timer,` (use `timer::Timer`) and `timer: Timer::default()` in `new`.

3. In `src/app.rs`, update: `new` starts the clock, `update` receives the time.

   ```rust
   use std::time::Instant;

   // a new App means the game starts now
   pub fn new(mut game: Game, now: Instant) -> Self {
       game.timer.resume(now);
       Self { should_quit: false, cursor: Cursor::default(), game, message: None }
   }

   pub fn update(&mut self, action: Action, now: Instant) {
       self.message = None;
       match action {
           Action::Quit => self.should_quit = true,
           Action::TogglePause => self.game.timer.toggle(now),
           // paused: the board is hidden, so ignore everything that plays the game
           _ if !self.game.timer.is_running() => {}
           // ... the other arms stay as they are
       }
   }
   ```

   In the tests: `App::new(game)` becomes `App::new(game, Instant::now())` and `app.update(action)` becomes `app.update(action, Instant::now())`. Add a test: after `Action::TogglePause`, `Action::Digit(4)` on an empty cell changes nothing; after a second `TogglePause` it works.

4. In `src/input.rs`, update: add `TogglePause` to `Action` and the arm `KeyCode::Char('p' | 'P') => Some(Action::TogglePause),`.

5. In `src/main.rs`, update `run`: the screen must redraw while no key is pressed, so wait for events with a timeout.

   ```rust
   use std::time::{Duration, Instant};

   const TICK: Duration = Duration::from_millis(250);

   fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> io::Result<()> {
       while !app.should_quit {
           terminal.draw(|frame| ui::draw(frame, app, Instant::now()))?;
           // no event within TICK: loop again, which redraws the clock
           if !event::poll(TICK)? {
               continue;
           }
           if let Some(action) = input::from_event(event::read()?) {
               app.update(action, Instant::now());
           }
       }
       Ok(())
   }
   ```

   In `main`: `App::new(generate(...), Instant::now())`.

6. In `src/ui/mod.rs`, update: `draw` takes `now`, the header shows the time, and a paused game hides the board.

   ```rust
   use std::time::{Duration, Instant};

   pub fn draw(frame: &mut Frame, app: &App, now: Instant) {
       // ... as before, with these changes:
       // header
       Paragraph::new(header_text(&app.game, now))

       // board: replace the BoardView line
       if app.game.timer.is_running() {
           frame.render_widget(BoardView { board: &app.game.board, cursor: app.cursor }, board_area);
       } else {
           // hiding the board stops "pause and think"
           let middle = Rect::new(board_area.x, board_area.y + board_area.height / 2, board_area.width, 1);
           frame.render_widget(
               Paragraph::new("Paused. Press P to continue.").alignment(Alignment::Center),
               middle,
           );
       }
   }

   fn header_text(game: &Game, now: Instant) -> String {
       format!(
           "{}   Hints: {}   {}",
           game.difficulty.label(),
           game.hints_left,
           format_time(game.timer.elapsed(now)),
       )
   }

   fn format_time(elapsed: Duration) -> String {
       let secs = elapsed.as_secs();
       format!("{:02}:{:02}", secs / 60, secs % 60)
   }
   ```

   Tests (import `Rect` from `ratatui::layout`): `format_time(Duration::from_secs(65)) == "01:05"`; and render the `draw` of an app created at `t0` with `now = t0 + 65 s`, then check the header text contains `01:05`. Update the older `draw` calls in tests with `Instant::now()` as the third argument.

7. Check: `just run`, the clock runs, `P` freezes it and hides the board. `just ci`.
