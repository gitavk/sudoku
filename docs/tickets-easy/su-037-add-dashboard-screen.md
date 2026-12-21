# SU-037: Add the dashboard screen

**Slice:** K. Persistence  
**Depends on:** [SU-036](./su-036-record-completed-game-statistics.md)  
**Spec:** [features.md §8](../features.md)  
**Rust concepts:** Tables in ratatui, empty states.

## Goal

Add a Dashboard menu item and a screen listing results per difficulty, with "No games yet" for a level with no wins.

## You see

Win a game and see it on the dashboard, even after a restart.

## Done when

Render tests for the empty and the filled states. `just ci` is green.

## Solution

1. In `src/app.rs`, update: a menu item and a screen.

   ```rust
   // MenuItem: add `Dashboard` between NewGame and Quit, and the label arm
   MenuItem::Dashboard => "Dashboard",

   // menu_items: push it before Quit
   items.push(MenuItem::Dashboard);

   // Screen: add the variant
   Dashboard,

   // update: add the arm; Esc goes back, nothing else is needed
   Screen::Dashboard => match action {
       Action::Back => Screen::Menu { selected: 0 },
       _ => Screen::Dashboard,
   },

   // update_menu, in the `Action::Select` match
   (Some(MenuItem::Dashboard), _) => Screen::Dashboard,
   ```

   Test: with the default app, `Down` then `Select` opens `Screen::Dashboard`, and `Back` returns to the menu.

2. Create `src/ui/dashboard.rs` (and `pub mod dashboard;` in `ui/mod.rs`). Make `format_time` in `ui/mod.rs` `pub(crate)` if it is not yet.

   ```rust
   use ratatui::{
       Frame,
       layout::{Constraint, Rect},
       style::{Modifier, Style},
       widgets::{Block, Row, Table},
   };

   use super::format_time;
   use crate::game::{Difficulty, stats::Stats};

   pub fn render(frame: &mut Frame, area: Rect, stats: &Stats) {
       let header = Row::new(["Level", "Started", "Won", "Average", "Best"])
           .style(Style::new().add_modifier(Modifier::BOLD));
       let rows = Difficulty::ALL.map(|difficulty| row_for(difficulty, stats));
       let widths = [
           Constraint::Length(8),
           Constraint::Length(8),
           Constraint::Length(5),
           Constraint::Length(9),
           Constraint::Min(24),
       ];
       let table = Table::new(rows, widths)
           .header(header)
           .block(Block::bordered().title(" Dashboard (Esc: back) "));
       frame.render_widget(table, area);
   }

   fn row_for(difficulty: Difficulty, stats: &Stats) -> Row<'static> {
       let label = difficulty.label().to_string();
       // `filter`: a level with games but no win still shows the empty state
       match stats.level(difficulty).filter(|level| level.won > 0) {
           None => Row::new([label, "No games yet".to_string()]),
           Some(level) => {
               let average = level.average_time().map(format_time).unwrap_or_default();
               let best = level.best.as_ref().map_or(String::new(), |best| {
                   format!("{} ({} hints, {})", format_time(best.time), best.hints_used, best.date)
               });
               Row::new([label, level.started.to_string(), level.won.to_string(), average, best])
           }
       }
   }
   ```

3. In `src/ui/mod.rs`, update the `draw` match: `Screen::Dashboard => dashboard::render(frame, body, &app.data.stats),`.

4. Render tests in `dashboard.rs`:

   ```rust
   #[cfg(test)]
   mod tests {
       use std::time::Duration;

       use chrono::NaiveDate;
       use ratatui::{Terminal, backend::TestBackend};

       use super::*;

       fn render_text(stats: &Stats) -> String {
           let mut terminal = Terminal::new(TestBackend::new(70, 8)).unwrap();
           terminal.draw(|f| render(f, f.area(), stats)).unwrap();
           terminal.backend().buffer().content().iter().map(|c| c.symbol()).collect()
       }

       #[test]
       fn empty_state() {
           let text = render_text(&Stats::default());
           assert!(text.contains("No games yet"));
       }

       #[test]
       fn filled_state() {
           let mut stats = Stats::default();
           let date = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
           stats.record_start(Difficulty::Easy);
           stats.record_win(Difficulty::Easy, Duration::from_secs(125), 1, date);
           let text = render_text(&stats);
           assert!(text.contains("02:05"));
           assert!(text.contains("2026-01-05"));
           assert!(text.contains("No games yet")); // Normal and Hard
       }
   }
   ```

5. Check: win a game, open Dashboard, restart the app, it is still there. `just ci`.
