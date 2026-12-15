# 0001. TUI stack: ratatui and crossterm

Status: Accepted
Date: 2026-12-15

## Context

The game needs a terminal UI with cell-level control over colors, so rows, columns, boxes and conflicts can be highlighted independently. This is a learning project, so good documentation and examples matter.

## Decision

Use `ratatui` for widgets and layout, with `crossterm` as the backend for raw mode and key events.

## Consequences

- Full control over per-cell styles, which the highlight features need.
- crossterm works on Linux, macOS and Windows.
- ratatui is immediate mode: the whole screen is redrawn from state each frame. This pushes a clean split between state (`App`, `game/`) and rendering (`ui/`), which is a useful design lesson.
- We write our own board widget and menu instead of using a high-level widget toolkit such as `cursive`.
