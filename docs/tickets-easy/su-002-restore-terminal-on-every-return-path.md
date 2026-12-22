# SU-002: Restore the terminal on every return path

**Slice:** A. The program opens  
**Depends on:** [SU-001](./su-001-enter-and-leave-terminal-mode.md)  
**Spec:** [features.md §9](../features.md)  
**Rust concepts:** The [`Drop` trait](https://doc.rust-lang.org/std/ops/trait.Drop.html), scope and [RAII](https://doc.rust-lang.org/rust-by-example/scope/raii.html), early return with `?`.

## Goal

Move the restore into a drop guard so it runs on normal return and on returned errors.

No visible change in normal use. This is a robustness and idiom fix: cleanup is tied to scope (RAII), so no current or future early return can leave the shell broken.

## You see

With a temporary forced error, the error is printed and the shell works normally.

## Done when

Both the normal path and the forced-error path leave a working shell. Remove the forced error afterwards. `just ci` is green.

## Solution

1. In `src/main.rs`, add a guard type. Its `Drop` runs when the value goes out of scope, however the scope is left.

   ```rust
   struct TerminalGuard;

   impl TerminalGuard {
       // setup lives in the constructor, so "guard exists" means "terminal is in game mode"
       fn new() -> io::Result<Self> {
           enable_raw_mode()?;
           execute!(stdout(), EnterAlternateScreen)?;
           Ok(Self)
       }
   }

   impl Drop for TerminalGuard {
       fn drop(&mut self) {
           // `drop` cannot return an error, and a failed restore has no better handling: ignore
           let _ = execute!(stdout(), LeaveAlternateScreen);
           let _ = disable_raw_mode();
       }
   }
   ```

2. In `main`, replace the manual enable and leave calls:

   ```rust
   fn main() -> io::Result<()> {
       // bind to `_guard`, not `_`: plain `_` drops the value at once
       let _guard = TerminalGuard::new()?;

       // temporary, remove after the check:
       // return Err(io::Error::other("forced error"));

       loop {
           if let Event::Key(_) = event::read()? {
               break;
           }
       }
       Ok(())
   } // `_guard` drops here and on every early `?` return
   ```

3. Check twice: normal run, then uncomment the forced error. The error is printed after the screen is restored, so you can read it. Remove the forced error, `just ci`.
