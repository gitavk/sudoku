# SU-029: Add the difficulty picker

**Slice:** J. Screens and flow  
**Depends on:** [SU-028](./su-028-add-main-menu-and-screens.md)  
**Spec:** [features.md §2](../features.md)  
**Rust concepts:** Moving values between states without cloning.

## Goal

New game opens a picker with Easy, Normal and Hard, then generates a puzzle of that level.

## You see

Choose a level and play it.

## Done when

Tests: picker selection leads to a game of that difficulty. `just ci` is green.

## Solution

1. In `src/input.rs`, update: add `Back` to `Action` and the arm `KeyCode::Esc => Some(Action::Back),`.

2. In `src/game/mod.rs`, update `impl Difficulty`: a list of all levels, in picker order.

   ```rust
   pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];
   ```

3. In `src/app.rs`, update: a new screen and its transitions.

   ```rust
   // Screen: add the variant
   Picker { selected: usize },

   // update: add the arm to the screen match
   Screen::Picker { selected } => self.update_picker(selected, action, now),

   // update_menu: "New game" opens the picker instead of generating
   Action::Select if selected == 0 => Screen::Picker { selected: 0 },

   fn update_picker(&mut self, selected: usize, action: Action, now: Instant) -> Screen {
       match action {
           Action::Move(Direction::Up) => Screen::Picker { selected: selected.saturating_sub(1) },
           Action::Move(Direction::Down) => {
               Screen::Picker { selected: (selected + 1).min(Difficulty::ALL.len() - 1) }
           }
           Action::Select => {
               // the picker is consumed: only the chosen level survives into the game
               let game = generate(Difficulty::ALL[selected], &mut rand::rng());
               Screen::Playing(Play::new(game, now))
           }
           Action::Back => Screen::Menu { selected: 0 },
           _ => Screen::Picker { selected },
       }
   }
   ```

   Test:

   ```rust
   #[test]
   fn picker_selection_starts_a_game_of_that_level() {
       let mut app = App::default();
       let now = Instant::now();
       app.update(Action::Select, now); // New game, opens the picker
       app.update(Action::Move(Direction::Down), now); // Normal
       app.update(Action::Select, now);
       let play = app.play().unwrap();
       assert_eq!(play.game.difficulty, Difficulty::Normal);
   }

   #[test]
   fn picker_back_returns_to_the_menu() {
       let mut app = App::default();
       app.update(Action::Select, Instant::now());
       app.update(Action::Back, Instant::now());
       assert!(matches!(app.screen, Screen::Menu { .. }));
   }
   ```

4. In `src/ui/mod.rs`, update the `draw` match:

   ```rust
   Screen::Picker { selected } => {
       let items = Difficulty::ALL.map(Difficulty::label);
       menu::render(frame, inner, "Choose a level", &items, *selected);
   }
   ```

5. Check: `just run`, New game, pick Hard, the header says Hard; `Esc` goes back. `just ci`.
