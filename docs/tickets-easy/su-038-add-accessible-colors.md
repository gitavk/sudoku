# SU-038: Add colors that work on dark and light terminals

**Slice:** L. Polish  
**Depends on:** [SU-037](./su-037-add-dashboard-screen.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Style constants, avoiding hard-coded backgrounds.

## Goal

Choose a palette that stays readable on dark and light terminals and keep it in one place.

## You see

The game reads well in both themes.

## Done when

Spot-check render tests for the main styles. Manual: two themes. `just ci` is green.

## Solution

Rules of the palette: (1) never set a background without also setting a foreground, because the terminal's own text color may vanish on it; (2) otherwise prefer the 16 ANSI colors and modifiers, which the user's theme adapts to dark or light; (3) no style is written anywhere else.

1. Create `src/ui/theme.rs` and add `pub mod theme;` to `src/ui/mod.rs`. All of ratatui's `Style` builders are `const fn`, so a style can be a constant.

   ```rust
   use ratatui::style::{Color, Modifier, Style};

   // kinds of digit
   pub const GIVEN: Style = Style::new().add_modifier(Modifier::BOLD);
   pub const ENTERED: Style = Style::new().fg(Color::Blue);
   pub const HINTED: Style = Style::new().fg(Color::Green);

   // marks, from highest to lowest priority
   pub const CURSOR: Style = Style::new().add_modifier(Modifier::REVERSED); // swaps the theme's own colors
   pub const CONFLICT: Style = Style::new().fg(Color::Red).add_modifier(Modifier::BOLD);
   pub const SAME_DIGIT: Style = Style::new().fg(Color::Black).bg(Color::Yellow);
   pub const PEER: Style = Style::new().fg(Color::White).bg(Color::DarkGray);

   // finished digits in the bar
   pub const DIMMED: Style = Style::new().fg(Color::DarkGray);

   #[cfg(test)]
   mod tests {
       use super::*;

       #[test]
       fn a_background_always_comes_with_a_foreground() {
           for style in [GIVEN, ENTERED, HINTED, CURSOR, CONFLICT, SAME_DIGIT, PEER, DIMMED] {
               assert!(style.bg.is_none() || style.fg.is_some());
           }
       }
   }
   ```

2. In `src/ui/board_view.rs`, update `cell_style` to use only the constants. `Style::patch` lays one style over another.

   ```rust
   use super::theme;

   fn cell_style(cell: Cell, marks: Marks) -> Style {
       let base = if cell.given {
           theme::GIVEN
       } else if cell.hinted {
           theme::HINTED
       } else if cell.value.is_some() {
           theme::ENTERED
       } else {
           Style::new()
       };
       // priority: cursor, conflict, same digit, peer, normal
       if marks.cursor {
           base.patch(theme::CURSOR)
       } else if marks.conflict {
           base.patch(theme::CONFLICT)
       } else if marks.same_digit {
           base.patch(theme::SAME_DIGIT)
       } else if marks.peer {
           base.patch(theme::PEER)
       } else {
           base
       }
   }
   ```

   Remove the now unused `Color` and `Modifier` imports there.

3. In `src/ui/digit_bar.rs`, update: replace `Style::new().fg(Color::DarkGray)` with `theme::DIMMED`. In `menu.rs`, the selected line uses `theme::CURSOR`.

4. Update the render tests so they compare against the constants and not literal colors, for example `assert_eq!(buf[(10, 1)].style().fg, theme::CONFLICT.fg)`, `... .bg, theme::PEER.bg`, `... .bg, theme::SAME_DIGIT.bg`, and for the cursor `style().add_modifier.contains(Modifier::REVERSED)`. A later palette change then needs no test edits.

5. Manual check: run in a dark and a light terminal theme (change the theme of your terminal emulator, or use `tmux` with a different `TERM` background). Look at: a clue, an entered digit, a conflict, the cross of peers, the same-digit cells and the dimmed bar. Everything must stay readable; if one does not, change that one constant. `just ci`.
