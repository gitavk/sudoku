# SU-030: Add the win results screen

**Slice:** J. Screens and flow  
**Depends on:** [SU-029](./su-029-add-difficulty-picker.md), [SU-027](./su-027-add-timer-and-pause.md)  
**Spec:** [features.md §6](../features.md)  
**Rust concepts:** State transitions that consume the old state.

## Goal

On a win, show the time and hints used. `Esc` returns to the menu without a prompt.

## You see

A results screen after winning.

## Done when

Test: win produces the results screen with the right numbers. `just ci` is green.

## Solution

The win check moves from the status line to a screen transition: when a move completes the board, the `Play` is consumed and turned into `Results`. The numbers are computed once, at that moment, so the clock does not matter afterwards.

1. In `src/app.rs`, update: add the data type, the screen and the transitions.

   ```rust
   use std::time::Duration;

   use crate::game::HINTS;

   pub struct Results {
       pub difficulty: Difficulty,
       pub time: Duration,
       pub hints_used: u8,
   }

   impl Results {
       // takes `Play` by value: after a win the game is not needed any more
       fn from_play(play: Play, now: Instant) -> Self {
           Self {
               difficulty: play.game.difficulty,
               time: play.game.timer.elapsed(now),
               hints_used: HINTS - play.game.hints_left,
           }
       }
   }

   // Screen: add the variant
   Results(Results),

   // update: the Playing arm checks for a win after each action
   Screen::Playing(mut play) => {
       self.message = play.update(action, now);
       if play.game.is_complete() {
           Screen::Results(Results::from_play(play, now))
       } else {
           Screen::Playing(play)
       }
   }
   // update: add the arm; Esc leaves without a prompt
   Screen::Results(results) => match action {
       Action::Back => Screen::Menu { selected: 0 },
       _ => Screen::Results(results),
   },
   ```

   Test: the almost complete game (the puzzle with only cell (0, 2) empty) is finished by one digit:

   ```rust
   #[test]
   fn a_win_shows_results_with_time_and_hints() {
       use crate::game::puzzle::{PUZZLE, SOLUTION};

       let solution: Board = SOLUTION.parse().unwrap();
       let mut board: Board = PUZZLE.parse().unwrap();
       for row in 0..9 {
           for col in 0..9 {
               if (row, col) != (0, 2) {
                   board.set(row, col, solution.cells[row][col].value.unwrap());
               }
           }
       }
       let game = Game::new(board, solution, Difficulty::Easy);
       let t0 = Instant::now();
       let mut app = App::playing(game, t0);
       app.update(Action::Move(Direction::Right), t0);
       app.update(Action::Move(Direction::Right), t0);
       app.update(Action::Digit(4), t0 + Duration::from_secs(90));

       let Screen::Results(results) = &app.screen else {
           panic!("expected the results screen");
       };
       assert_eq!(results.time, Duration::from_secs(90));
       assert_eq!(results.hints_used, 0);
       assert_eq!(results.difficulty, Difficulty::Easy);

       app.update(Action::Back, t0);
       assert!(matches!(app.screen, Screen::Menu { .. }));
   }
   ```

   (`panic!` is fine in test code.)

2. Create `src/ui/results.rs` (and `pub mod results;` in `ui/mod.rs`):

   ```rust
   use ratatui::{Frame, layout::{Alignment, Rect}, text::Line, widgets::Paragraph};

   use super::{board_view::centered, format_time};
   use crate::app::Results;

   pub fn render(frame: &mut Frame, area: Rect, results: &Results) {
       let lines = vec![
           Line::from("Solved!"),
           Line::raw(""),
           Line::from(format!("Level:  {}", results.difficulty.label())),
           Line::from(format!("Time:   {}", format_time(results.time))),
           Line::from(format!("Hints:  {}", results.hints_used)),
           Line::raw(""),
           Line::from("Esc: back to the menu"),
       ];
       let rect = centered(area, 30, lines.len() as u16).intersection(area);
       frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), rect);
   }
   ```

3. In `src/ui/mod.rs`, update:
   - `draw`: add `Screen::Results(results) => results::render(frame, inner, results),`.
   - `draw_play`: delete the `"Solved! Press q to quit."` branch of the status text (the game screen is never shown complete now). The status row just shows `message`.
   - Remove the old test `solved_message_appears_on_a_complete_board`, which tested that branch. Replace it with a render test of the results screen: build an app on `Screen::Results(Results { difficulty: Difficulty::Easy, time: Duration::from_secs(65), hints_used: 2 })` and assert the text contains `01:05` and `Hints:  2`. Removing it is allowed here because the behavior it covered no longer exists, and the new test covers the replacement.
   - `format_time` must be `pub(crate)` (or `pub`) so `results.rs` can use it.

4. Check: `just run`, solve a puzzle with `H` and the solution digits, the results screen appears. `just ci`.
