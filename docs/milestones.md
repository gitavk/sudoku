# Milestones

Each milestone is small enough to finish in a few sessions and ends with something runnable or testable. Tick the boxes as you go and update the status table in the [README](../README.md).

## M0. Project setup

Goal: a clean base where `just run`, `just test` and `just ci` all pass.

- [x] `justfile` with run, test, check, fmt, ci, clean
- [ ] GitHub Actions workflow that runs `just ci` on push and pull request
- [ ] Add dependencies: `ratatui`, `crossterm`
- [ ] Create the `game/` and `ui/` module folders with empty `mod.rs`
- [ ] Enter and leave the alternate screen and raw mode in `main`
- [ ] Install a panic hook that restores the terminal
- [ ] Show an empty screen, quit on `q`

Rust concepts: cargo and `Cargo.toml`, crates, modules and visibility (`mod`, `pub`), `Result` in `main`.

Spec: features.md section 9 (terminal restore).

Done when: running the app shows a blank screen and `q` exits with the terminal intact, even after a deliberate panic.

## M1. Core model

Goal: the rules of Sudoku as plain, tested Rust, with no UI.

- [ ] `Cell` and `Board` types
- [ ] Parse a board from an 81-character string and print it (`FromStr`, `Display`)
- [ ] `peers(row, col)`
- [ ] `conflicts(&Board)`
- [ ] `is_complete(&Board)`
- [ ] `covered_digits(&Board, &Solution)`
- [ ] Unit tests for all of the above

Rust concepts: structs, enums, `Option<u8>`, fixed-size arrays, `impl` blocks, traits (`Display`, `FromStr`, `Default`, `Clone`), derive macros, `#[cfg(test)]`.

Done when: `cargo test` covers each function, including edge positions (corners, box borders).

## M2. Solver and generator

Goal: produce valid puzzles with a unique solution at three difficulty levels.

- [ ] Backtracking solver
- [ ] Solution counter that stops at 2
- [ ] Full-grid generator with `rand`
- [ ] Cell removal with uniqueness check
- [ ] `Difficulty` enum with clue ranges
- [ ] Tests: uniqueness and clue counts over many generated puzzles

Rust concepts: recursion, ownership and borrowing (`&mut Board` vs clone), slices, iterators, `rand` and seeding, `Result` and custom error types.

Done when: a test generates 100 puzzles per level and checks the rules from features.md section 2.

## M3. Basic TUI

Goal: a playable, if plain, game.

- [ ] `App` struct and `Action` enum
- [ ] Draw the board with ratatui
- [ ] Move the cursor
- [ ] Enter and clear digits, locking givens
- [ ] Detect completion and show a "solved" message
- [ ] Render test with `TestBackend`

Rust concepts: ratatui layout and widgets, the event loop, `match` on enums, `&self` vs `&mut self`, separating state from rendering.

Done when: you can generate an Easy puzzle and solve it from start to finish.

## M4. Gameplay features

Goal: the helpful features that make the game pleasant.

- [ ] Highlight row, column and box of the cursor
- [ ] Highlight cells with the same digit
- [ ] Conflict marking
- [ ] Digit bar with covered digits
- [ ] 3 hints per game, with all rules from features.md section 5
- [ ] Timer and pause

Rust concepts: iterator chains and closures, `HashSet`, style composition, `std::time::{Instant, Duration}`, pattern matching with guards.

Done when: all acceptance criteria for features 3, 4 and 5 pass.

## M5. Menu and game flow

Goal: a complete session loop without restarting the program.

- [ ] Main menu: Continue, New game, Dashboard, Quit
- [ ] Difficulty picker
- [ ] Win screen with time and hints used
- [ ] `Esc` asks for confirmation, then returns to the menu (the game is saved once M6 lands)

Rust concepts: enums that carry data, a screen state machine, moving values between states without cloning.

Done when: you can play several games in a row from one run.

## M6. Local persistence and dashboard

Goal: nothing is lost when the app closes.

- [ ] `serde` derives on the model
- [ ] `storage.rs`: load, save, atomic write
- [ ] Corrupted and missing file handling
- [ ] Save and restore the game in progress
- [ ] Record results on win
- [ ] Dashboard screen
- [ ] Storage tests with a temp directory

Rust concepts: `serde`, error handling with `?` and `anyhow`, file I/O, `PathBuf`, `Option` combinators, `HashMap`.

Done when: close the app mid-game, reopen, and Continue restores the exact state. Wins appear on the dashboard after a restart.

## M7. Polish and release

Goal: something you would be happy to show.

- [ ] Handle terminal resize and a too-small terminal
- [ ] Color scheme that works on dark and light terminals
- [ ] Help overlay with keys
- [ ] Optional, deferred (no ticket): pencil-notes mode
- [ ] README screenshot or recording
- [ ] `just ci` passes (strict clippy)
- [ ] `cargo build --release` and `cargo install --path .` work
- [ ] Final pass over docs

Rust concepts: release profile, clippy lints, documentation comments (`///`), `cargo doc`, installing a binary.

Done when: a fresh clone builds, passes tests and lints, and installs.

## Stretch ideas

- Undo and redo
- Difficulty grading by solving technique (naked singles, hidden singles, pairs)
- Daily puzzle from a date seed
- Import a puzzle from a string
- Themes
