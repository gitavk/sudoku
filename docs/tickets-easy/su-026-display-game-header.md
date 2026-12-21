# SU-026: Display the game header

**Slice:** I. Game info  
**Depends on:** [SU-025](./su-025-three-use-hints.md)  
**Spec:** [features.md §2](../features.md)  
**Rust concepts:** ratatui `Layout`, `Paragraph`.

## Goal

Add a header with the difficulty and hints left. Move the hint counter there if it was shown elsewhere.

## You see

A header above the board.

## Done when

A render test checks the header text. `just ci` is green.

## Solution

1. In `src/game/mod.rs`, update `impl Difficulty`: a display name.

   ```rust
   pub fn label(self) -> &'static str {
       match self {
           Difficulty::Easy => "Easy",
           Difficulty::Normal => "Normal",
           Difficulty::Hard => "Hard",
       }
   }
   ```

2. In `src/ui/mod.rs`, update `draw`: a fourth row on top, and the counter leaves the status row.

   ```rust
   use crate::game::Game;

   let [header_area, board_area, bar_area, status_area] = Layout::vertical([
       Constraint::Length(1),
       Constraint::Min(0),
       Constraint::Length(1),
       Constraint::Length(1),
   ])
   .areas(inner);

   frame.render_widget(
       Paragraph::new(header_text(&app.game)).alignment(Alignment::Center),
       header_area,
   );

   // status row: replace the `format!("Hints: ...")` branch with
   app.message.unwrap_or("").to_string()
   ```

   Add the text function, separate from drawing so it is easy to test and to extend:

   ```rust
   fn header_text(game: &Game) -> String {
       format!("{}   Hints: {}", game.difficulty.label(), game.hints_left)
   }
   ```

3. Render test in the `tests` module of `ui/mod.rs`. `PUZZLE` and `SOLUTION` give a ready game:

   ```rust
   #[test]
   fn header_shows_difficulty_and_hints() {
       use crate::game::puzzle::{PUZZLE, SOLUTION};

       let game = Game::new(PUZZLE.parse().unwrap(), SOLUTION.parse().unwrap(), Difficulty::Hard);
       let app = App::new(game);
       let mut terminal = Terminal::new(TestBackend::new(60, 26)).unwrap();
       terminal.draw(|frame| draw(frame, &app)).unwrap();
       let buf = terminal.backend().buffer();
       let text: String = buf.content().iter().map(|c| c.symbol()).collect();
       assert!(text.contains("Hard"));
       assert!(text.contains("Hints: 3"));
   }
   ```

   (Import `Difficulty` in the test module.) The window now needs 24 rows: border, header, 19 for the grid, bar, status.

4. Check: `just run`, the header shows the level and the hints; `H` lowers the number. `just ci`.
