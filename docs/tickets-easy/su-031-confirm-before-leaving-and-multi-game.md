# SU-031: Confirm before leaving; play several games

**Slice:** J. Screens and flow  
**Depends on:** [SU-030](./su-030-add-win-results-screen.md)  
**Spec:** [features.md §6](../features.md)  
**Rust concepts:** A confirmation state, resetting state between games.

## Goal

`Esc` during a game asks for confirmation. Confirm returns to the menu, cancel stays. Until saving exists in SU-034, leaving discards the game. Play several games in a row without restarting.

## You see

`Esc` asks, then you are back at the menu; the next game starts fresh.

## Done when

Tests for the confirm and cancel paths and for starting a second game. `just ci` is green.

## Solution

`Esc` in a game moves the whole `Play` into a `Confirm` screen. Cancel moves it back, leave drops it. Starting another game always builds a fresh `Play`, so nothing leaks between games.

1. In `src/app.rs`, update: the new screen and the transitions.

   ```rust
   // Screen: add the variant; the game waits inside it, untouched
   Confirm { play: Play, selected: usize },

   pub const CONFIRM_ITEMS: [&str; 2] = ["Stay in the game", "Leave to the menu"];

   // update: Playing arm. Esc is handled here, before the play update
   Screen::Playing(mut play) => {
       if action == Action::Back {
           // pause while the question is open; cancelling resumes
           play.game.timer.pause(now);
           Screen::Confirm { play, selected: 0 }
       } else {
           self.message = play.update(action, now);
           if play.game.is_complete() {
               Screen::Results(Results::from_play(play, now))
           } else {
               Screen::Playing(play)
           }
       }
   }

   // update: add the arm
   Screen::Confirm { mut play, selected } => match action {
       Action::Move(Direction::Up) => Screen::Confirm { play, selected: 0 },
       Action::Move(Direction::Down) => Screen::Confirm { play, selected: 1 },
       Action::Select if selected == 1 => Screen::Menu { selected: 0 }, // `play` is dropped
       Action::Select | Action::Back => {
           play.game.timer.resume(now);
           Screen::Playing(play)
       }
       _ => Screen::Confirm { play, selected },
   },
   ```

   Until SU-034 adds saving, leaving discards the game. Tests:

   ```rust
   fn started_app(now: Instant) -> App {
       let mut app = App::default();
       app.update(Action::Select, now); // New game
       app.update(Action::Select, now); // Easy
       app
   }

   #[test]
   fn esc_asks_and_cancel_returns_to_the_same_game() {
       let now = Instant::now();
       let mut app = started_app(now);
       app.update(Action::Digit(1), now); // may be rejected on a given; harmless
       app.update(Action::Move(Direction::Right), now);
       app.update(Action::Back, now);
       assert!(matches!(app.screen, Screen::Confirm { .. }));
       app.update(Action::Back, now); // cancel
       assert_eq!(app.play().unwrap().cursor.col, 1); // same game, same cursor
   }

   #[test]
   fn confirm_leave_goes_to_the_menu_and_a_new_game_is_fresh() {
       let now = Instant::now();
       let mut app = started_app(now);
       app.update(Action::Move(Direction::Right), now);
       app.update(Action::Back, now);
       app.update(Action::Move(Direction::Down), now);
       app.update(Action::Select, now); // leave
       assert!(matches!(app.screen, Screen::Menu { .. }));

       app.update(Action::Select, now);
       app.update(Action::Select, now); // second game
       let play = app.play().unwrap();
       assert_eq!(play.cursor, Cursor::default());
       assert_eq!(play.game.hints_left, 3);
   }
   ```

2. In `src/ui/mod.rs`, update the `draw` match: reuse the list renderer.

   ```rust
   Screen::Confirm { selected, .. } => {
       menu::render(frame, inner, "Leave this game?", &CONFIRM_ITEMS, *selected);
   }
   ```

   Import `CONFIRM_ITEMS` from `crate::app`.

3. Check: `just run`, start a game, `Esc` asks, "Stay" brings the game back, "Leave" goes to the menu, a new game starts fresh. `just ci`.
