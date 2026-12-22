# SU-003a: Restore terminal on every return path

**Milestone:** Project setup  
**Depends on:** [SU-003](./su-003-enter-and-restore-terminal-mode.md)  
**Spec:** [features.md §9](../features.md)  
**Rust concepts:** The `Drop` trait, scope, restoring state on an early return with `?`.

## Goal

After SU-003, the restore code runs only if nothing fails on the way. An early `?` return leaves the terminal in raw mode and the shell looks broken. Move the restore into a drop guard, so it runs on normal return and on returned errors.

## Steps

1. Create a small struct whose `Drop` implementation leaves the alternate screen and disables raw mode.
2. Create the guard in `main` right after raw mode is enabled.
3. Delete the straight-line restore calls from the end of `main`.
4. Check the error path by returning a test error after the setup.

## Done when

With a temporary `return Err(io::Error::other("test"))` after the setup, the error is printed and the shell works normally. The normal path (key press, exit) still works. Remove the test error afterwards. `just check` is clean and `just ci` is green.

<details>
<summary>Hint 1: How to approach it</summary>

- Rust runs `drop` when a value goes out of scope, including when `?` returns early from the function. That is why a guard works where trailing calls do not.
- The guard needs no fields. A struct such as `struct TerminalGuard;` is enough.
- Implement the `Drop` trait for it. `drop` cannot return an error, so ignore the results with `let _ = ...`.
- Bind the guard to a name such as `_guard`. A bare `_` drops the value immediately, before your code runs.
- Create the guard right after `enable_raw_mode()?`. Then a failure on the next step still restores the terminal.
</details>

<details>
<summary>Hint 2: Example — a drop guard</summary>

```rust
struct Noisy;

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("cleaning up");
    }
}

fn main() {
    let _n = Noisy;
    println!("working");
}   // prints "working", then "cleaning up"
```

Your guard does the same, with crossterm calls in place of `println!`.
</details>

<details>
<summary>Hint 3: Solution</summary>

In `src/main.rs`:

```rust
use std::io;

use crossterm::{
    event, execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        // Ignore errors: we are already leaving and cannot do more.
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let _guard = TerminalGuard;
    execute!(io::stdout(), EnterAlternateScreen)?;

    event::read()?; // temporary, replaced in SU-005
    Ok(())
}
```

Keep `mod game;` and `mod ui;` at the top. Then run:

```sh
just run
just check
just ci
```

For the error path, add `return Err(io::Error::other("test"));` before `Ok(())` for one run, then remove it.
</details>
