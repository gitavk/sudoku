# Sudoku TUI

A terminal Sudoku game written in Rust. It is also a learning project: each milestone introduces a new set of Rust concepts, and the game grows with them.

## Status

Planning. No game code yet. See [docs/milestones.md](docs/milestones.md) for the roadmap.

| Milestone | Goal | Status |
|-----------|------|--------|
| M0 | Project setup | todo |
| M1 | Core board model | todo |
| M2 | Solver and generator | todo |
| M3 | Basic TUI | todo |
| M4 | Gameplay features (highlights, hints, timer) | todo |
| M5 | Menu and game flow | todo |
| M6 | Local persistence and dashboard | todo |
| M7 | Polish and release | todo |

## Features

- Three difficulty levels: Easy, Normal, Hard
- Three hints per game
- Cursor highlighting: the row, column and 3x3 box of the selected cell
- Digits that are already fully placed (all nine copies on the board) are marked as covered
- Best-results dashboard per difficulty
- Everything is stored locally. There is no network access and no account.

Details and acceptance criteria are in [docs/features.md](docs/features.md).

## Planned screen

```
 Sudoku - Normal                     Time 04:12   Hints 2/3
 ┌───────┬───────┬───────┐
 │ 5 3 . │ . 7 . │ . . . │          Digits left
 │ 6 . . │ 1 9 5 │ . . . │          1 2 3 4 5 6 7 8 9
 │ . 9 8 │ . . . │ . 6 . │          . . . . x . . . .
 ├───────┼───────┼───────┤
 │ 8 . . │ . 6 . │ . . 3 │          x = all 9 placed
 │ 4 . . │ 8 . 3 │ . . 1 │
 │ 7 . . │ . 2 . │ . . 6 │
 ├───────┼───────┼───────┤
 │ . 6 . │ . . . │ 2 8 . │
 │ . . . │ 4 1 9 │ . . 5 │
 │ . . . │ . 8 . │ . 7 9 │
 └───────┴───────┴───────┘
```

## Keys (planned)

| Key | Action |
|-----|--------|
| Arrows or `h` `j` `k` `l` | Move cursor |
| `1`-`9` | Place digit |
| `0`, `Backspace`, `Delete` | Clear cell |
| `H` | Use a hint |
| `P` | Pause |
| `Esc` | Back to menu (asks to confirm, then the game is saved) |
| `?` | Help overlay |
| `Q` | Quit |

## Quick start

Requires a recent stable Rust toolchain and [just](https://github.com/casey/just) (`cargo install just`).

```sh
just                   # list all recipes
just run               # play
just test              # run tests (filter: just test solver)
just check             # clippy
just fmt               # format
just ci                # fmt --check + clippy -D warnings + tests
just hooks             # enable git hooks that run `just ci` on commit and push
just clean             # remove build artifacts
```

The recipes are thin wrappers over `cargo`, so plain `cargo run` and `cargo test` work too. See the [justfile](justfile).

## Working with AI agents

AI agents are guide only here: they explain, give hints and review, and never write project code, even when asked. They must stay inside the named ticket, run `just ci`, and never commit or push unless asked. The full rules are in [AGENTS.md](AGENTS.md) (read by Claude Code, Codex, Cursor, Copilot, Gemini and others). Recommended GitHub setting: protect `main` with required pull requests, and the `ci` check.

## Local data

Best results and the game in progress are stored as JSON in the OS data directory, for example `~/.local/share/sudoku/save.json` on Linux. Delete the file to reset everything. See [docs/decisions/0002-local-storage-json-serde.md](docs/decisions/0002-local-storage-json-serde.md).

## Project layout

```
src/            Rust sources (see docs/architecture.md for the planned modules)
docs/           Documentation, milestones, decision records, learning notes
justfile        Task runner recipes (run, test, check, fmt, ci, hooks, clean)
AGENTS.md       Rules for AI agents (other tool files point here)
```

## Documentation

- [docs/README.md](docs/README.md): documentation index
- [docs/features.md](docs/features.md): what the game does
- [docs/architecture.md](docs/architecture.md): how it is built
- [docs/milestones.md](docs/milestones.md): the learning roadmap
- [docs/learning-notes.md](docs/learning-notes.md): notes on Rust lessons per milestone
- [docs/decisions/](docs/decisions/): architecture decision records
