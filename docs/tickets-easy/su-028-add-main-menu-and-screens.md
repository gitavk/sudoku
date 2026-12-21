# SU-028: Add the main menu and screen states

**Slice:** J. Screens and flow  
**Depends on:** [SU-027](./su-027-add-timer-and-pause.md)  
**Spec:** [architecture.md Event loop](../architecture.md)  
**Rust concepts:** Enums that carry data, a screen state machine.

## Goal

Add a `Screen` enum and a main menu with New game and Quit. `update` matches on screen and action.

## You see

The app starts on a menu.

## Done when

Tests for the transitions menu to game and menu to quit. `just ci` is green.

## Solution

This ticket restructures `App`. The game state (`game` and `cursor`) moves into a `Play` struct that exists only on the game screen, and `App` holds a `Screen` enum. Rule from now on: **a transition takes the old screen by value and returns the new one**, so values move between screens without cloning.

1. In `src/input.rs`, update: add `Select` to `Action` and the arm `KeyCode::Enter => Some(Action::Select),`. Menus use the existing `Move(Up | Down)` for navigation.

2. In `src/app.rs`, update: `Play`, `Screen`, and the new `update`. The `Cursor` type and its tests stay unchanged.

   ```rust
   use std::time::Instant;

   use crate::game::{Difficulty, Game, HintResult, generator::generate};
   use crate::input::{Action, Direction};

   // all state that exists only while a game is on screen
   pub struct Play {
       pub game: Game,
       pub cursor: Cursor,
   }

   impl Play {
       pub fn new(mut game: Game, now: Instant) -> Self {
           game.timer.resume(now);
           Self { game, cursor: Cursor::default() }
       }

       // the old `App::update` body for gameplay; returns a message to show, if any
       pub fn update(&mut self, action: Action, now: Instant) -> Option<&'static str> {
           match action {
               Action::TogglePause => self.game.timer.toggle(now),
               _ if !self.game.timer.is_running() => {}
               Action::Move(direction) => self.cursor.step(direction),
               Action::Digit(d) => {
                   self.game.board.set(self.cursor.row, self.cursor.col, d);
               }
               Action::Clear => {
                   self.game.board.clear(self.cursor.row, self.cursor.col);
               }
               Action::Hint => {
                   if self.game.use_hint(self.cursor.row, self.cursor.col) == HintResult::NoHintsLeft {
                       return Some("No hints left");
                   }
               }
               _ => {}
           }
           None
       }
   }

   // an enum whose variants carry their own data: a menu has a selection, a game has a board
   pub enum Screen {
       Menu { selected: usize },
       Playing(Play),
   }

   // `mem::take` below needs a default screen to leave behind
   impl Default for Screen {
       fn default() -> Self {
           Screen::Menu { selected: 0 }
       }
   }

   pub const MENU_ITEMS: [&str; 2] = ["New game", "Quit"];

   #[derive(Default)]
   pub struct App {
       pub should_quit: bool,
       pub screen: Screen,
       pub message: Option<&'static str>,
   }

   impl App {
       // an app that starts straight in a game: used by tests
       pub fn playing(game: Game, now: Instant) -> Self {
           Self { screen: Screen::Playing(Play::new(game, now)), ..Self::default() }
       }

       // the current game, if the game screen is showing
       pub fn play(&self) -> Option<&Play> {
           match &self.screen {
               Screen::Playing(play) => Some(play),
               _ => None,
           }
       }

       pub fn update(&mut self, action: Action, now: Instant) {
           self.message = None;
           if action == Action::Quit {
               self.should_quit = true;
               return;
           }
           // take the old screen out (leaving the default), then put the new one in
           let screen = std::mem::take(&mut self.screen);
           self.screen = match screen {
               Screen::Menu { selected } => self.update_menu(selected, action, now),
               Screen::Playing(mut play) => {
                   self.message = play.update(action, now);
                   Screen::Playing(play)
               }
           };
       }

       fn update_menu(&mut self, selected: usize, action: Action, now: Instant) -> Screen {
           match action {
               Action::Move(Direction::Up) => Screen::Menu { selected: selected.saturating_sub(1) },
               Action::Move(Direction::Down) => {
                   Screen::Menu { selected: (selected + 1).min(MENU_ITEMS.len() - 1) }
               }
               Action::Select if selected == 0 => {
                   // SU-029 asks for the level; Easy for now
                   let game = generate(Difficulty::Easy, &mut rand::rng());
                   Screen::Playing(Play::new(game, now))
               }
               Action::Select => {
                   self.should_quit = true;
                   Screen::Menu { selected }
               }
               _ => Screen::Menu { selected },
           }
       }
   }
   ```

   Existing tests: build apps with `App::playing(game, Instant::now())`, and read `app.cursor` / `app.game` through `app.play().unwrap()`.

3. New tests in `app.rs`:

   ```rust
   #[test]
   fn menu_new_game_opens_a_game() {
       let mut app = App::default();
       app.update(Action::Select, Instant::now());
       assert!(app.play().is_some());
   }

   #[test]
   fn menu_quit_quits() {
       let mut app = App::default();
       app.update(Action::Move(Direction::Down), Instant::now());
       app.update(Action::Select, Instant::now());
       assert!(app.should_quit);
   }

   #[test]
   fn menu_selection_stops_at_the_ends() {
       let mut app = App::default();
       app.update(Action::Move(Direction::Up), Instant::now());
       assert!(matches!(app.screen, Screen::Menu { selected: 0 }));
   }
   ```

4. Create `src/ui/menu.rs` (and `pub mod menu;` in `ui/mod.rs`): one renderer for every list screen, reused by SU-029 and SU-031.

   ```rust
   use ratatui::{
       Frame,
       layout::{Alignment, Rect},
       style::{Modifier, Style},
       text::Line,
       widgets::Paragraph,
   };

   use super::board_view::centered;

   pub fn render(frame: &mut Frame, area: Rect, title: &str, items: &[&str], selected: usize) {
       let mut lines = vec![Line::styled(title.to_string(), Style::new().add_modifier(Modifier::BOLD)), Line::raw("")];
       for (i, item) in items.iter().enumerate() {
           let style = if i == selected {
               Style::new().add_modifier(Modifier::REVERSED)
           } else {
               Style::new()
           };
           lines.push(Line::styled(format!(" {item} "), style));
       }
       // `intersection`: never draw outside a small area
       let rect = centered(area, 30, lines.len() as u16).intersection(area);
       frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), rect);
   }
   ```

5. In `src/ui/mod.rs`, update `draw`: dispatch on the screen. The old body becomes `draw_play`.

   ```rust
   use crate::app::{App, MENU_ITEMS, Play, Screen};

   pub fn draw(frame: &mut Frame, app: &App, now: Instant) {
       let block = Block::bordered().title(" Sudoku ");
       let inner = block.inner(frame.area());
       frame.render_widget(block, frame.area());
       match &app.screen {
           Screen::Menu { selected } => menu::render(frame, inner, "Sudoku", &MENU_ITEMS, *selected),
           Screen::Playing(play) => draw_play(frame, inner, play, app.message, now),
       }
   }

   // everything `draw` did before the border: layout, header, board, bar, status
   // `app.game` becomes `play.game`, `app.cursor` becomes `play.cursor`, `app.message` becomes `message`
   fn draw_play(frame: &mut Frame, area: Rect, play: &Play, message: Option<&str>, now: Instant) {
       // let [header_area, ...] = ... .areas(area);
   }
   ```

   In the `ui` tests, build the app with `App::playing(game, now)`.

6. In `src/main.rs`, update `main`: start on the menu.

   ```rust
   let mut app = App::default();
   ```

   Remove the `generate` and `Difficulty` imports there.

7. Check: `just run` opens the menu; arrows move, Enter starts a game, `q` still quits. `just ci`.
