# SU-003: Restore the terminal on panic

**Slice:** A. The program opens  
**Depends on:** [SU-002](./su-002-restore-terminal-on-every-return-path.md)  
**Spec:** [features.md §9](../features.md)  
**Rust concepts:** `std::panic::take_hook` and `set_hook`, closures.

## Goal

Install a panic hook that restores the terminal before the panic message is printed.

## You see

A deliberate panic leaves a working shell and a readable message.

## Done when

A temporary `panic!` after setup shows a readable message and a working shell. Remove it afterwards. `just ci` is green.

## Solution

Why: the default panic hook prints the message first. In raw mode on the alternate screen that text is lost or garbled. The hook must restore the terminal before the message.

1. In `src/main.rs`, split the restore code out of `Drop` so both can call it:

   ```rust
   fn restore_terminal() {
       let _ = execute!(stdout(), LeaveAlternateScreen);
       let _ = disable_raw_mode();
   }
   ```

   In `impl Drop for TerminalGuard`, update `drop`: its body becomes `restore_terminal();`.

2. Add the hook:

   ```rust
   fn install_panic_hook() {
       // keep the default hook: it prints the message and the backtrace hint
       let original = std::panic::take_hook();
       // `move` gives the closure ownership of `original`
       std::panic::set_hook(Box::new(move |info| {
           restore_terminal();
           original(info);
       }));
   }
   ```

3. In `main`, update the start: call it before the guard, so a panic during setup is covered too.

   ```rust
   install_panic_hook();
   let _guard = TerminalGuard::new()?;
   ```

4. Check: add `panic!("boom");` after the guard, run, see `boom` and a working shell. Remove it, `just ci`.
