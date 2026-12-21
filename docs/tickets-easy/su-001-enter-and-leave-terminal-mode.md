# SU-001: Enter and leave terminal mode

**Slice:** A. The program opens  
**Depends on:** [SU-000](./su-000-add-github-actions-ci.md)  
**Spec:** [features.md §9](../features.md)  
**Rust concepts:** `Result` in `main`, the `?` operator, macros such as `execute!`.

## Goal

Add `crossterm`. Enable raw mode and the alternate screen, wait for one key press, then leave both and return.

## You see

A blank alternate screen; one key press brings back the shell with the earlier output intact.

## Done when

`just run` behaves as described. `just ci` is green. `just ci` is green.

## Solution

1. Add the crate:

   ```sh
   cargo add crossterm
   ```

2. In `src/main.rs`, replace `main`:

   ```rust
   use std::io::{self, stdout};

   use crossterm::{
       event::{self, Event},
       execute,
       terminal::{
           EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
       },
   };

   // `io::Result<()>` lets `?` return any terminal error straight from main
   fn main() -> io::Result<()> {
       // raw mode: keys arrive one by one, with no echo and no Enter needed
       enable_raw_mode()?;
       // alternate screen: a separate buffer, so the shell output survives
       execute!(stdout(), EnterAlternateScreen)?;

       // block until any key is pressed
       loop {
           if let Event::Key(_) = event::read()? {
               break;
           }
       }

       // undo in reverse order
       execute!(stdout(), LeaveAlternateScreen)?;
       disable_raw_mode()
   }
   ```

3. Check: `just run`, press a key, the shell comes back with the old output intact. Then `just ci`.

   If an error occurs between enable and leave, the terminal stays broken. SU-002 fixes that.
