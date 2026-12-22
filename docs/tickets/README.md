# Implementation tickets

Tickets follow the project roadmap and are ordered by dependency. Complete them in ID order unless a dependency says otherwise. Each ticket ends with a test or working checkpoint.

Source of truth: [features](../features.md), [architecture](../architecture.md) and [milestones](../milestones.md).

## Rules

- Every ticket ends with `just ci` green, locally and in GitHub Actions (set up in SU-000).
- The last ticket of each milestone (SU-005, SU-012, SU-018, SU-024, SU-030, SU-035, SU-043, SU-047) also ticks the boxes in `milestones.md` and updates the status table in the root `README.md`.
- Status lives only in the table below. Update it when a ticket starts or finishes.
- Add each crate in the ticket that first needs it.

All tickets are **Todo**; implementation has not started.

| ID | Milestone | Ticket | Status |
|---|---|---|---|
| [SU-000](./su-000-add-github-actions-ci.md) | Project setup | Add GitHub Actions CI | Done |
| [SU-001](./su-001-add-ratatui-and-crossterm-dependencies.md) | Project setup | Add Ratatui and Crossterm dependencies | Done |
| [SU-002](./su-002-create-game-and-ui-module-skeletons.md) | Project setup | Create game and UI module skeletons | Todo |
| [SU-003](./su-003-enter-and-restore-terminal-mode.md) | Project setup | Enter and leave terminal mode | Todo |
| [SU-003a](./su-003a-restore-terminal-on-every-return-path.md) | Project setup | Restore terminal on every return path | Todo |
| [SU-004](./su-004-restore-terminal-on-panic.md) | Project setup | Restore terminal on panic | Todo |
| [SU-005](./su-005-draw-blank-screen-and-quit.md) | Project setup | Draw blank screen and quit | Todo |
| [SU-006](./su-006-define-cell-and-board-types.md) | Core model | Define cell and board types | Todo |
| [SU-007](./su-007-parse-and-display-boards.md) | Core model | Parse and display boards | Todo |
| [SU-008](./su-008-return-peer-cells.md) | Core model | Return peer cells | Todo |
| [SU-009](./su-009-find-board-conflicts.md) | Core model | Find board conflicts | Todo |
| [SU-010](./su-010-check-board-completion.md) | Core model | Check board completion | Todo |
| [SU-011](./su-011-calculate-covered-digits.md) | Core model | Calculate covered digits | Todo |
| [SU-012](./su-012-complete-core-model-test-coverage.md) | Core model | Complete core model test coverage | Todo |
| [SU-013](./su-013-implement-backtracking-solver.md) | Solver and generator | Implement backtracking solver | Todo |
| [SU-014](./su-014-count-solutions-up-to-two.md) | Solver and generator | Count solutions up to two | Todo |
| [SU-015](./su-015-generate-a-complete-grid.md) | Solver and generator | Generate a complete grid | Todo |
| [SU-016](./su-016-remove-clues-while-preserving-uniqueness.md) | Solver and generator | Remove clues while preserving uniqueness | Todo |
| [SU-017](./su-017-define-difficulty-clue-ranges.md) | Solver and generator | Define difficulty clue ranges | Todo |
| [SU-018](./su-018-generate-puzzles-by-difficulty.md) | Solver and generator | Generate puzzles by difficulty | Todo |
| [SU-019](./su-019-add-app-state-and-input-actions.md) | Basic TUI | Add app state and input actions | Todo |
| [SU-020](./su-020-render-sudoku-board.md) | Basic TUI | Render Sudoku board | Todo |
| [SU-021](./su-021-move-board-cursor.md) | Basic TUI | Move board cursor | Todo |
| [SU-022](./su-022-enter-digits-and-clear-editable-cells.md) | Basic TUI | Enter digits and clear editable cells | Todo |
| [SU-023](./su-023-detect-and-show-a-win.md) | Basic TUI | Detect and show a win | Todo |
| [SU-024](./su-024-generate-an-easy-game-in-the-app.md) | Basic TUI | Generate an Easy game in the app | Todo |
| [SU-025](./su-025-highlight-cursor-row-column-and-box.md) | Gameplay features | Highlight cursor row, column, and box | Todo |
| [SU-026](./su-026-highlight-matching-digits-and-conflicts.md) | Gameplay features | Highlight matching digits and conflicts | Todo |
| [SU-027](./su-027-show-covered-digit-bar.md) | Gameplay features | Show covered digit bar | Todo |
| [SU-028](./su-028-add-three-use-hint-behavior.md) | Gameplay features | Add three-use hint behavior | Todo |
| [SU-029](./su-029-display-game-header.md) | Gameplay features | Display game header | Todo |
| [SU-030](./su-030-add-game-timer-and-pause.md) | Gameplay features | Add game timer and pause | Todo |
| [SU-031](./su-031-add-main-menu-and-screen-states.md) | Menu and game flow | Add main menu and screen states | Todo |
| [SU-032](./su-032-add-difficulty-picker-and-new-game.md) | Menu and game flow | Add difficulty picker and new game | Todo |
| [SU-033](./su-033-add-win-results-screen.md) | Menu and game flow | Add win results screen | Todo |
| [SU-034](./su-034-confirm-before-returning-to-menu.md) | Menu and game flow | Confirm before returning to menu | Todo |
| [SU-035](./su-035-complete-multi-game-session-flow.md) | Menu and game flow | Complete multi-game session flow | Todo |
| [SU-036](./su-036-add-serializable-save-data-types.md) | Persistence and dashboard | Add serializable save data types | Todo |
| [SU-037](./su-037-locate-local-save-file.md) | Persistence and dashboard | Locate local save file | Todo |
| [SU-038](./su-038-load-and-save-json-data.md) | Persistence and dashboard | Load and save JSON data | Todo |
| [SU-039](./su-039-write-saves-atomically.md) | Persistence and dashboard | Write saves atomically | Todo |
| [SU-040](./su-040-handle-missing-and-corrupt-saves.md) | Persistence and dashboard | Handle missing and corrupt saves | Todo |
| [SU-041](./su-041-save-game-in-progress.md) | Persistence and dashboard | Save game in progress | Todo |
| [SU-041a](./su-041a-continue-saved-game.md) | Persistence and dashboard | Continue a saved game | Todo |
| [SU-042](./su-042-record-completed-game-statistics.md) | Persistence and dashboard | Record completed game statistics | Todo |
| [SU-043](./su-043-add-dashboard-screen.md) | Persistence and dashboard | Add dashboard screen | Todo |
| [SU-044](./su-044-handle-resize-and-small-terminals.md) | Polish and release | Handle resize and small terminals | Todo |
| [SU-045](./su-045-add-accessible-colors.md) | Polish and release | Add accessible colors | Todo |
| [SU-045a](./su-045a-add-help-overlay.md) | Polish and release | Add help overlay | Todo |
| [SU-046](./su-046-document-install-and-capture-example.md) | Polish and release | Document install and capture example | Todo |
| [SU-047](./su-047-finish-docs-and-final-checks.md) | Polish and release | Finish docs and final checks | Todo |
