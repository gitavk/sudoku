# Sudoku TUI

Terminal Sudoku in Rust, built as a learning project. Edition 2024. Stack: ratatui + crossterm, JSON storage via serde.

## Commands

Tasks run through [just](https://github.com/casey/just); see `justfile`.

```sh
just run      # cargo run
just test     # cargo test (filter: just test solver)
just check    # cargo clippy
just fmt      # cargo fmt
just ci       # fmt --check, clippy -D warnings, tests: run before finishing a task
just clean    # cargo clean
```

## Where to look

- `README.md`: overview, features, keys
- `docs/features.md`: behavior and acceptance criteria
- `docs/architecture.md`: planned modules, data model, event loop
- `docs/milestones.md`: roadmap M0-M7 with checklists
- `docs/decisions/`: ADRs

## Conventions

- Work milestone by milestone. Tick checklist items in `docs/milestones.md` and update the status table in `README.md` when a milestone is done.
- `src/game/` holds pure rules and must not import ratatui, crossterm or do file I/O.
- Add tests with each feature. Use a seeded RNG in generator tests.
- This is a learning repo: explain Rust concepts briefly when introducing them, and prefer plain code over clever abstractions.
- Record significant design changes as a new ADR.
