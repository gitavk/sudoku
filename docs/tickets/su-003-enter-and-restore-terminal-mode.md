# SU-003: Enter and leave terminal mode

**Milestone:** Project setup  
**Depends on:** [SU-002](./su-002-create-game-and-ui-module-skeletons.md)  
**Spec:** [features.md §9](../features.md)  
**Rust concepts:** `Result` in `main`, the `?` operator, macros such as `execute!`.

## Goal

A normal terminal is in cooked mode: the shell buffers a line of input and echoes your keys. A TUI needs two changes:

- **Raw mode:** every key press reaches the program immediately and nothing is echoed.
- **Alternate screen:** a separate scratch screen, so your shell history is back when the program exits.

In `main`, enter both, wait for one key press, then leave both and return. Write it as plain straight-line code. [SU-003a](./su-003a-restore-terminal-on-every-return-path.md) makes the restore safe on every exit path.

## Steps

1. Make `main` return `io::Result<()>` so you can use `?`.
2. Enable raw mode and enter the alternate screen.
3. Wait for a key press. This is temporary: SU-005 replaces it with the real event loop.
4. Leave the alternate screen, disable raw mode and return `Ok(())`.

## Done when

`just run` shows a blank alternate screen, and after one key press you are back in a normal shell with your earlier output intact. `just check` is clean and `just ci` is green.

<details>
<summary>Hint 1: How to approach it</summary>

- The functions for both modes live in `crossterm::terminal`. Look for names with `raw_mode` and `AlternateScreen` in them.
- Raw mode has plain functions. The alternate screen is a terminal command, so you send it to stdout with the `crossterm::execute!` macro.
- `fn main() -> io::Result<()>` lets you use `?`. If an error comes back, Rust prints it. You do not need `anyhow` yet.
- A key press is an event: `crossterm::event::read()` blocks until one arrives.
- Undo the steps in reverse order. If something looks wrong afterwards, the `reset` command fixes your terminal.
</details>

<details>
<summary>Hint 2: Example — a command through `execute!`</summary>

```rust
use std::io;
use crossterm::{execute, terminal::Clear, terminal::ClearType};

fn main() -> io::Result<()> {
    execute!(io::stdout(), Clear(ClearType::All))?;
    Ok(())
}
```

`execute!` takes a writer and one or more terminal commands, writes them and flushes. Entering and leaving the alternate screen are two commands of the same kind.
</details>

<details>
<summary>Hint 3: Solution</summary>

```rust
use std::io;

use crossterm::{
    event, execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;

    event::read()?; // temporary: waits for a key press

    execute!(io::stdout(), LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
```

Keep the `mod game;` and `mod ui;` lines from SU-002 at the top of the file. Then run:

```sh
just run
just check
just ci
```

Notice the weakness: if `execute!` or `event::read()` fails, `?` returns early and the terminal stays in raw mode. SU-003a fixes that.
</details>
