# SU-040: Document install and finish

**Slice:** L. Polish  
**Depends on:** [SU-039](./su-039-add-help-overlay.md)  
**Spec:** [README](../../README.md)  
**Rust concepts:** Release profile, `cargo install --path .`, `cargo doc`.

## Goal

Add a README screenshot or recording, check that `cargo build --release` and `cargo install --path .` work, and try the game in tmux and a second terminal.

## You see

A project you would show to someone.

## Done when

A fresh clone builds, passes `just ci` and installs. `just ci` is green.

## Solution

1. Optional, in `Cargo.toml`: a smaller and faster release binary.

   ```toml
   [profile.release]
   lto = true        # optimize across crates: slower build, faster program
   codegen-units = 1
   strip = true      # drop debug symbols from the binary
   ```

2. Release build and install from the local folder:

   ```sh
   cargo build --release
   cargo install --path .     # copies the binary to ~/.cargo/bin
   sudoku                     # the binary is named after `name` in Cargo.toml
   ```

   If the command is not found, add `~/.cargo/bin` to `PATH`. Remove it again with `cargo uninstall sudoku`.

3. Try it in other places, with a short checklist for each: start, menu, play a few moves, resize, `?`, quit.

   ```sh
   tmux new-session -s sudoku-test sudoku     # inside tmux
   TERM=xterm sudoku                          # a plain terminal type
   ```

   Also open a second terminal emulator (different font and theme). Look for: broken box lines, missing colors, a restored shell after `q`, after a `kill` of the process, and after a panic. Fix anything you find in the ticket where it belongs, not here.

4. Screenshot or recording for the README. Two simple options:

   ```sh
   asciinema rec docs/demo.cast     # record, stop with Ctrl-D; asciinema.org can host it
   ```

   or take a screenshot of a terminal with a game in progress and save it as `docs/screenshot.png`.

5. In `README.md`, add the media and an install section:

   ```markdown
   ![Sudoku TUI](docs/screenshot.png)

   ## Install

       git clone <repo-url>
       cd sudoku
       cargo install --path .
       sudoku

   Needs Rust 1.85 or newer (edition 2024). Press `?` in the game for the key list.
   ```

   Also update the milestone status table in `README.md` and tick the checklist in `docs/milestones.md`, as the repo conventions ask.

6. API docs, as a last quality check (`cargo doc` also catches broken links in doc comments):

   ```sh
   cargo doc --no-deps --open
   ```

7. Fresh clone test, from a different folder:

   ```sh
   git clone <repo-url> /tmp/sudoku-fresh && cd /tmp/sudoku-fresh
   just ci
   cargo install --path .
   ```

   All three must succeed with nothing but Rust, `just` and the repo. `just ci` is green.
