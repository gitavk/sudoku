# Ticket flow (proposal, vertical slices)

A from-scratch ordering of the tickets so that nearly every ticket changes what you see in `just run`. This folder is a proposal. It does not replace `docs/tickets/` until you decide it does.

Scope comes from [features.md](../features.md). Requirements and design come from [architecture.md](../architecture.md).

## Rules for this list

1. A ticket changes what you see or do in `just run`. A pure-logic ticket exists only if the very next ticket uses it ("Nothing yet" in the table).
2. A crate or module is added by the first ticket that uses it. CI is the only setup-only ticket.
3. Menu items appear only when they work: Continue with the save ticket, Dashboard with the dashboard ticket.
4. Hardening belongs to the feature ticket. For example, atomic write is inside the storage ticket.
5. Every behavior change comes with a test. Generator tests use a seeded RNG. Every ticket ends with `just ci` green.
6. Tickets are in ID order. Each `Depends on` points to lower IDs.

Only the next ticket needs full hints. When a ticket's turn comes, add the three hint blocks in the same format as the existing tickets.

## Tickets

| ID | Ticket | You see |
|---|---|---|
| **A. The program opens** | | |
| [SU-000](./su-000-add-github-actions-ci.md) | Add GitHub Actions CI | A green check on a pull request. |
| [SU-001](./su-001-enter-and-leave-terminal-mode.md) | Enter and leave terminal mode | A blank alternate screen; one key press brings back the shell with the earlier output intact. |
| [SU-002](./su-002-restore-terminal-on-every-return-path.md) | Restore the terminal on every return path | With a temporary forced error, the error is printed and the shell works normally. |
| [SU-003](./su-003-restore-terminal-on-panic.md) | Restore the terminal on panic | A deliberate panic leaves a working shell and a readable message. |
| [SU-004](./su-004-first-frame-and-quit.md) | Draw a first frame and quit on `q` | A bordered, titled window; `q` exits cleanly. |
| **B. Empty grid** | | |
| [SU-005](./su-005-draw-empty-grid.md) | Draw the empty 9x9 grid | A neat centered grid. |
| [SU-006](./su-006-survive-resize-and-tiny-windows.md) | Survive resize and tiny windows | Resize the window freely; a tiny window shows a message instead of a broken grid. |
| **C. Cursor** | | |
| [SU-007](./su-007-app-state-and-actions.md) | Add `App` state and `Action` | Same as before. This ticket exists for SU-008a. |
| [SU-008a](./su-008a-show-the-cursor.md) | Show the cursor | The top-left cell is highlighted. |
| [SU-008b](./su-008b-move-the-cursor.md) | Move the cursor | The highlighted cell moves and stops at the borders. |
| **D. A real puzzle on screen** | | |
| [SU-009](./su-009-define-cell-and-board-types.md) | Define `Cell` and `Board` types | Nothing yet. SU-010 uses it. |
| [SU-010](./su-010-parse-and-display-boards.md) | Parse and display boards | Nothing yet. SU-011 uses it. |
| [SU-011](./su-011-show-a-hardcoded-puzzle.md) | Show a hardcoded puzzle | A real Sudoku on screen. |
| **E. Play by hand** | | |
| [SU-012](./su-012-enter-and-clear-digits.md) | Enter and clear digits | You can type into the board; givens refuse to change. |
| **F. The game knows the rules** | | |
| [SU-013](./su-013-find-board-conflicts.md) | Find board conflicts | Nothing yet. SU-014 uses it. |
| [SU-014](./su-014-show-conflicts-in-red.md) | Show conflicts in red | Two 5s in a row turn red. |
| [SU-015](./su-015-detect-and-show-a-win.md) | Detect and show a win | Finish the puzzle and a message appears. |
| **G. Board helpers** | | |
| [SU-016](./su-016-highlight-row-column-and-box.md) | Highlight the cursor's row, column and box | A cross-shaped highlight that follows the cursor. |
| [SU-017](./su-017-highlight-matching-digits.md) | Highlight cells with the same digit | Same digits light up. |
| [SU-018](./su-018-show-covered-digit-bar.md) | Show the covered digit bar | A bar 1-9 where finished digits dim. |
| **H. Real puzzles** | | |
| [SU-019](./su-019-implement-backtracking-solver.md) | Implement the backtracking solver | Press `S` and the solution appears. |
| [SU-020](./su-020-count-solutions-up-to-two.md) | Count solutions up to two | Nothing yet. SU-022 uses it. |
| [SU-021](./su-021-generate-a-complete-grid.md) | Generate a complete grid | Nothing yet. SU-022 uses it. |
| [SU-022](./su-022-remove-clues-keeping-uniqueness.md) | Remove clues keeping uniqueness | Nothing yet. SU-023 uses it. |
| [SU-023](./su-023-difficulty-levels-and-generation.md) | Add difficulty levels and generate by level | Nothing yet. SU-024 uses it. |
| [SU-024](./su-024-new-random-game-each-run.md) | Start a new random game each run | A different Easy puzzle on every launch, playable to a win. |
| **I. Game info** | | |
| [SU-025](./su-025-three-use-hints.md) | Add three-use hints | Press `H`: the cell fills, the counter drops. |
| [SU-026](./su-026-display-game-header.md) | Display the game header | A header above the board. |
| [SU-027](./su-027-add-timer-and-pause.md) | Add timer and pause | A clock that runs; `P` stops it. |
| **J. Screens and flow** | | |
| [SU-028](./su-028-add-main-menu-and-screens.md) | Add the main menu and screen states | The app starts on a menu. |
| [SU-029](./su-029-add-difficulty-picker.md) | Add the difficulty picker | Choose a level and play it. |
| [SU-030](./su-030-add-win-results-screen.md) | Add the win results screen | A results screen after winning. |
| [SU-031](./su-031-confirm-before-leaving-and-multi-game.md) | Confirm before leaving; play several games | `Esc` asks, then you are back at the menu; the next game starts fresh. |
| **K. Persistence** | | |
| [SU-032](./su-032-add-serializable-save-data-types.md) | Add serializable save data types | Nothing yet. SU-033 uses it. |
| [SU-033](./su-033-load-and-save-json.md) | Load and save the JSON file | Nothing yet. SU-034 uses it. |
| **J. Persistence** | | |
| [SU-034](./su-034-save-game-and-continue.md) | Save the game in progress and Continue it | Close the app mid-game, reopen, Continue restores the exact state. |
| **K. Persistence** | | |
| [SU-035](./su-035-handle-corrupt-saves.md) | Handle corrupt saves | Break the file by hand: the app starts and shows a warning. |
| [SU-036](./su-036-record-completed-game-statistics.md) | Record completed game statistics | Nothing yet. SU-037 shows it. |
| [SU-037](./su-037-add-dashboard-screen.md) | Add the dashboard screen | Win a game and see it on the dashboard, even after a restart. |
| **L. Polish** | | |
| [SU-038](./su-038-add-accessible-colors.md) | Add colors that work on dark and light terminals | The game reads well in both themes. |
| [SU-039](./su-039-add-help-overlay.md) | Add a help overlay | The key list over the board. |
| [SU-040](./su-040-document-install-and-release.md) | Document install and finish | A project you would show to someone. |
