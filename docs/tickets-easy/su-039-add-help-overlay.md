# SU-039: Add a help overlay

**Slice:** L. Polish  
**Depends on:** [SU-038](./su-038-add-accessible-colors.md)  
**Spec:** [features.md §6](../features.md)  
**Rust concepts:** Popups, `Clear` widget.

## Goal

`?` opens an overlay that lists the keys; it closes again.

## You see

The key list over the board.

## Done when

Test: the overlay opens and closes. `just ci` is green.

## Solution

1. In `src/input.rs`, update: add `ToggleHelp` to `Action` and the arm `KeyCode::Char('?') => Some(Action::ToggleHelp),`. Test that `'?'` maps to it.

2. In `src/app.rs`, update: a flag on `App` and a check at the top of `update`, right after the quit branch. While the overlay is open, it swallows every action except the ones that close it.

   ```rust
   // App: add the field (it defaults to false)
   pub show_help: bool,

   // update: after the Quit branch
   if self.show_help {
       if matches!(action, Action::ToggleHelp | Action::Back) {
           self.show_help = false;
       }
       return;
   }
   if action == Action::ToggleHelp {
       self.show_help = true;
       return;
   }
   ```

   Tests:

   ```rust
   #[test]
   fn help_opens_and_closes() {
       let now = Instant::now();
       let mut app = App::default();
       app.update(Action::ToggleHelp, now);
       assert!(app.show_help);
       app.update(Action::ToggleHelp, now);
       assert!(!app.show_help);

       app.update(Action::ToggleHelp, now);
       app.update(Action::Back, now); // Esc closes it too
       assert!(!app.show_help);
   }

   #[test]
   fn open_help_blocks_the_menu() {
       let now = Instant::now();
       let mut app = App::default();
       app.update(Action::ToggleHelp, now);
       app.update(Action::Select, now); // would start a game
       assert!(matches!(app.screen, Screen::Menu { .. }));
   }
   ```

3. Create `src/ui/help.rs` and add `pub mod help;` to `src/ui/mod.rs`:

   ```rust
   use ratatui::{
       Frame,
       layout::Rect,
       text::Line,
       widgets::{Block, Clear, Paragraph},
   };

   use super::board_view::centered;

   const KEYS: [(&str, &str); 8] = [
       ("Arrows / h j k l", "Move the cursor"),
       ("1-9", "Enter a digit"),
       ("0 / Backspace / Del", "Clear the cell"),
       ("H", "Hint (3 per game)"),
       ("P", "Pause or resume"),
       ("Esc", "Back / leave the game"),
       ("?", "Show or hide this help"),
       ("q", "Quit"),
   ];

   pub fn render(frame: &mut Frame, area: Rect) {
       let lines: Vec<Line> = KEYS
           .iter()
           .map(|(key, what)| Line::from(format!("{key:<22}{what}")))
           .collect();
       let rect = centered(area, 50, lines.len() as u16 + 2).intersection(area);
       // Clear erases the cells under the popup, otherwise the board shows through the gaps
       frame.render_widget(Clear, rect);
       frame.render_widget(
           Paragraph::new(lines).block(Block::bordered().title(" Keys ")),
           rect,
       );
   }
   ```

4. In `src/ui/mod.rs`, update `draw`: last, after everything else, so it lies on top.

   ```rust
   if app.show_help {
       help::render(frame, frame.area());
   }
   ```

   Render test: draw an app with `show_help = true` and check the text contains `Move the cursor`; with `show_help = false` it does not.

5. Check: `just run`, press `?` on the menu and in a game; `?` or `Esc` closes it. `just ci`.
