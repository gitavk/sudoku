# SU-034: Save the game in progress and Continue it

**Slice:** K. Persistence  
**Depends on:** [SU-033](./su-033-load-and-save-json.md), [SU-031](./su-031-confirm-before-leaving-and-multi-game.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** Restoring state from data, `Option` combinators.

## Goal

Save the game on leaving (after the Esc confirmation), on quit and periodically. A win clears it. Add a Continue item to the menu, shown only when a save exists, that restores board, hints and elapsed time.

## You see

Close the app mid-game, reopen, Continue restores the exact state.

## Done when

Test: saved state restores equal. Manual: restart check. `just ci` is green.

## Solution

Four save points: leaving (after the confirmation), quit, a timer tick every 30 seconds, and a win (which clears the save instead). `App` keeps the loaded `SaveData` in memory and writes it through `storage`. In tests `save_path` is `None`, so no test touches the disk.

1. In `src/game/timer.rs`, update: a timer that starts paused at a given time.

   ```rust
   pub fn with_elapsed(elapsed: Duration) -> Self {
       Self { accumulated: elapsed, since: None }
   }
   ```

2. In `src/game/save.rs`, update: convert between a live `Game` and its saved form.

   ```rust
   use std::time::Instant;

   use super::{Game, timer::Timer};

   impl SavedGame {
       pub fn from_game(game: &Game, now: Instant) -> Self {
           Self {
               board: game.board.clone(),
               solution: game.solution.clone(),
               difficulty: game.difficulty,
               hints_left: game.hints_left,
               elapsed: game.timer.elapsed(now),
           }
       }

       // the timer comes back paused; `Play::new` starts it
       pub fn to_game(&self) -> Game {
           Game {
               board: self.board.clone(),
               solution: self.solution.clone(),
               difficulty: self.difficulty,
               hints_left: self.hints_left,
               timer: Timer::with_elapsed(self.elapsed),
           }
       }
   }
   ```

   Test:

   ```rust
   #[test]
   fn saved_game_restores_equal() {
       let t0 = Instant::now();
       let mut game = Game::new(PUZZLE.parse().unwrap(), SOLUTION.parse().unwrap(), Difficulty::Easy);
       game.board.set(0, 2, 9);
       game.use_hint(0, 3);
       game.timer.resume(t0);

       let restored = SavedGame::from_game(&game, t0 + Duration::from_secs(42)).to_game();
       assert_eq!(restored.board, game.board);
       assert_eq!(restored.hints_left, game.hints_left);
       assert_eq!(restored.timer.elapsed(t0 + Duration::from_secs(500)), Duration::from_secs(42));
   }
   ```

3. In `src/app.rs`, update `App`: the data, the path and a menu with an optional Continue item.

   ```rust
   // `Duration` is already imported since SU-030
   use std::path::PathBuf;

   use crate::{game::save::{SaveData, SavedGame}, storage};

   const AUTOSAVE_EVERY: Duration = Duration::from_secs(30);

   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum MenuItem {
       Continue,
       NewGame,
       Quit,
   }

   impl MenuItem {
       pub fn label(self) -> &'static str {
           match self {
               MenuItem::Continue => "Continue",
               MenuItem::NewGame => "New game",
               MenuItem::Quit => "Quit",
           }
       }
   }

   // App: add the fields (and delete the MENU_ITEMS const)
   pub data: SaveData,
   pub save_path: Option<PathBuf>,
   last_autosave: Option<Instant>,

   impl App {
       pub fn with_save(save_path: Option<PathBuf>, data: SaveData) -> Self {
           Self { save_path, data, ..Self::default() }
       }

       // Continue exists only when there is something to continue
       pub fn menu_items(&self) -> Vec<MenuItem> {
           let mut items = Vec::new();
           if self.data.game.is_some() {
               items.push(MenuItem::Continue);
           }
           items.push(MenuItem::NewGame);
           items.push(MenuItem::Quit);
           items
       }

       fn persist(&mut self) {
           let Some(path) = &self.save_path else {
               return;
           };
           if storage::save(path, &self.data).is_err() {
               self.message = Some("Could not write the save file");
           }
       }

       // snapshot the game in progress (also while its Esc question is open)
       fn save_current(&mut self, now: Instant) {
           let game = match &self.screen {
               Screen::Playing(play) | Screen::Confirm { play, .. } => &play.game,
               _ => return,
           };
           self.data.game = Some(SavedGame::from_game(game, now));
           self.persist();
       }

       // called by the event loop on every iteration
       pub fn tick(&mut self, now: Instant) {
           let due = self.last_autosave.is_none_or(|t| now.saturating_duration_since(t) >= AUTOSAVE_EVERY);
           if !due {
               return;
           }
           self.last_autosave = Some(now);
           if matches!(self.screen, Screen::Playing(_)) {
               self.save_current(now);
           }
       }
   }
   ```

   In `update`, update the quit branch and the screen transitions:

   ```rust
   if action == Action::Quit {
       self.save_current(now);
       self.should_quit = true;
       return;
   }

   // Playing arm, inside `if play.game.is_complete() {` before building Results:
   self.data.game = None; // a won game is not continued
   self.persist();

   // Confirm arm: leaving keeps the game
   Action::Select if selected == 1 => {
       self.data.game = Some(SavedGame::from_game(&play.game, now));
       self.persist();
       Screen::Menu { selected: 0 }
   }
   ```

   `update_menu`: choose by item, not by index.

   ```rust
   let items = self.menu_items();
   match action {
       Action::Move(Direction::Up) => Screen::Menu { selected: selected.saturating_sub(1) },
       Action::Move(Direction::Down) => {
           Screen::Menu { selected: (selected + 1).min(items.len() - 1) }
       }
       Action::Select => match (items.get(selected), &self.data.game) {
           (Some(MenuItem::Continue), Some(saved)) => Screen::Playing(Play::new(saved.to_game(), now)),
           (Some(MenuItem::NewGame), _) => Screen::Picker { selected: 0 },
           (Some(MenuItem::Quit), _) => {
               self.should_quit = true;
               Screen::Menu { selected }
           }
           _ => Screen::Menu { selected },
       },
       _ => Screen::Menu { selected },
   }
   ```

4. In `src/ui/mod.rs`, update the menu arm of `draw`:

   ```rust
   Screen::Menu { selected } => {
       let labels: Vec<&str> = app.menu_items().iter().map(|item| item.label()).collect();
       menu::render(frame, inner, "Sudoku", &labels, *selected);
   }
   ```

5. In `src/main.rs`, update: load at startup, tick in the loop.

   ```rust
   use sudoku::storage;

   // main: replace `App::default()`
   let path = storage::default_path();
   let data = path.as_deref().map(storage::load).transpose()?.unwrap_or_default();
   let mut app = App::with_save(path, data);

   // run: first line inside the loop body, before the draw
   app.tick(Instant::now());
   ```

6. Tests in `app.rs`:

   ```rust
   #[test]
   fn leaving_a_game_saves_it_and_the_menu_offers_continue() {
       let now = Instant::now();
       let mut app = started_app(now); // helper from SU-031
       app.update(Action::Back, now);
       app.update(Action::Move(Direction::Down), now);
       app.update(Action::Select, now); // leave
       assert!(app.data.game.is_some());
       assert_eq!(app.menu_items()[0], MenuItem::Continue);

       app.update(Action::Select, now); // Continue
       let saved = app.data.game.clone().unwrap();
       assert_eq!(app.play().unwrap().game.board, saved.board);
   }

   #[test]
   fn tick_autosaves_a_running_game_every_30_seconds() {
       let t0 = Instant::now();
       let mut app = started_app(t0);
       app.tick(t0); // first tick saves and starts the interval
       app.data.game = None;
       app.tick(t0 + Duration::from_secs(10));
       assert!(app.data.game.is_none()); // too early
       app.tick(t0 + Duration::from_secs(31));
       assert!(app.data.game.is_some());
   }
   ```

   In the win test from SU-030, set `app.data.game` to `Some(...)` first (any saved game) and assert it is `None` after the win.

7. Check by hand: play a few moves, `Esc` and Leave, quit, run again, Continue shows the same board and time. `just ci`.
