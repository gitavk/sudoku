# Architecture

This describes the planned design. Nothing here exists in code yet. Update it when the code diverges.

## Crates

| Crate | Use |
|-------|-----|
| `ratatui` | Widgets and rendering |
| `crossterm` | Terminal backend, raw mode, key events |
| `serde`, `serde_json` | Save file format |
| `rand` | Puzzle generation |
| `directories` | OS-specific data directory |
| `anyhow` | Error handling in `main` and storage |
| `chrono` | Local date of the best result (`YYYY-MM-DD`) |

Add each crate in the milestone that first needs it.

## Module layout

```
src/
  main.rs            entry point: set up terminal, run App, restore terminal
  app.rs             App state, screen state machine, update(Action)
  input.rs           crossterm KeyEvent -> Action
  game/
    mod.rs
    board.rs         Board, Cell, peers, conflicts, covered digits
    difficulty.rs    Difficulty enum, clue ranges
    solver.rs        backtracking solver, solution counting
    generator.rs     full grid + digit removal with uniqueness check
    hints.rs         hint logic
  ui/
    mod.rs           draw(frame, &App) and screen dispatch
    board_view.rs    board widget, highlights
    sidebar.rs       timer, hints, difficulty, digit bar
    menu.rs          main menu and difficulty picker
    dashboard.rs     best results screen
  storage.rs         SaveData load/save, atomic write
```

The `game/` module must not depend on `ratatui`, `crossterm` or file I/O. This keeps the rules testable and is a good Rust module-boundary exercise.

## Data model

```rust
enum Difficulty { Easy, Normal, Hard }

struct Cell {
    value: Option<u8>,   // 1..=9
    given: bool,         // part of the puzzle
    hinted: bool,        // filled by a hint, locked
    notes: u16,          // bitmask, used if notes mode is added
}

struct Board { cells: [[Cell; 9]; 9] }

struct Game {
    board: Board,
    solution: [[u8; 9]; 9],
    difficulty: Difficulty,
    hints_left: u8,      // starts at 3
    elapsed: Duration,
}

struct BestResult { time_secs: u64, hints_used: u8, date: String }  // date: YYYY-MM-DD

struct Stats { started: u32, won: u32, total_win_secs: u64, best: Option<BestResult> }

struct SaveData {
    version: u32,
    in_progress: Option<Game>,
    stats: HashMap<Difficulty, Stats>,
}
```

## Generation

1. Fill an empty grid with randomized backtracking to get a full valid solution.
2. Visit cells in random order. Try to remove each one. Keep the removal only if the solver still finds exactly one solution (solver stops counting at 2).
3. Stop when the clue count reaches the target for the difficulty.

Clue ranges are in [features.md](features.md). If the target cannot be reached, keep the best result found. Hard puzzles may need a retry loop.

## Highlighting

Pure functions in `game/board.rs`:

- `peers(row, col) -> impl Iterator<Item = (usize, usize)>`: row, column and box cells.
- `conflicts(&Board) -> HashSet<(usize, usize)>`: cells that break a rule.
- `covered_digits(&Board, &Solution) -> [bool; 9]`: digits with 9 placements that match the solution (`Solution` is `[[u8; 9]; 9]`).

`ui/board_view.rs` maps these to styles. Style priority from high to low: cursor, conflict, same digit, peer, normal.

## Event loop

```
loop {
    terminal.draw(|f| ui::draw(f, &app))?;
    if event::poll(tick)? {
        if let Event::Key(k) = event::read()? {
            app.update(input::to_action(k));
        }
    }
    app.tick();             // timer
    if app.should_quit { break; }
}
```

`App` holds a `Screen` enum (`Menu`, `DifficultyPick`, `Playing`, `ConfirmLeave`, `Won`, `Dashboard`). `update` matches on `(screen, action)`.

## Storage

- File: `<data_dir>/save.json`, where `data_dir` comes from `directories::ProjectDirs`.
- Save on: leaving a game (after the `Esc` confirmation), winning, quitting, and every N seconds while playing. A win clears the game in progress.
- Write to `save.json.tmp`, then `rename`.
- Parse failure: rename the bad file to `save.json.bak`, start fresh, show a warning.

## Terminal safety

Enter raw mode and the alternate screen in `main`. Restore them on normal exit, on error, and in a panic hook. A broken terminal after a crash is the most common TUI bug.

## Tooling

A `justfile` at the repo root wraps the cargo commands (`run`, `test`, `check`, `fmt`, `ci`, `clean`). Recipes echo the command they run, so you also learn the cargo commands. `just ci` is the single "is this ready" check: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`. A GitHub Actions workflow (`.github/workflows/ci.yml`) runs the same `just ci` on every push and pull request; it is the first ticket, SU-000.

## Testing

| Area | How |
|------|-----|
| Board rules, peers, conflicts, covered digits | Unit tests next to the code |
| Solver | Known puzzles with known solutions, no-solution and multi-solution cases |
| Generator | Uniqueness and clue count over many seeds (seeded RNG for reproducibility) |
| Hints | Unit tests for each rule in features.md |
| Storage | Round-trip, missing file, corrupted file, using a temp dir |
| Rendering | ratatui `TestBackend`, assert on buffer cells and styles |
