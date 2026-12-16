# Features

Each feature lists the behavior and the acceptance criteria. Milestone numbers refer to [milestones.md](milestones.md). Features are ordered by the milestone that builds them, with cross-cutting ones at the end.

## 1. Basic play (M3)

- Move the cursor with arrows or `hjkl`.
- Enter digits 1-9, clear with `0` / `Backspace` / `Delete`.
- Given cells cannot be changed.
- The game ends when all cells are filled and match the solution.

## 2. Difficulty levels (M2, M5)

Three levels: **Easy**, **Normal**, **Hard**.

- The player picks a level when starting a new game.
- Every generated puzzle has exactly one solution.
- Difficulty is set by the number of given digits (clues):

| Level | Clues (target) |
|-------|----------------|
| Easy | 40-45 |
| Normal | 32-36 |
| Hard | 26-30 |

Acceptance:
- Generating 100 puzzles per level yields clue counts within the range and a unique solution each time (test).
- The level is shown in the game header.

Out of scope for now: grading by solving technique (see Stretch in the milestones).

## 3. Cell direction highlight (M4)

When a cell is selected, highlight:
- its row,
- its column,
- its 3x3 box.

Also:
- Cells that contain the same digit as the selected cell get a distinct highlight.
- Cells that conflict (same digit twice in a row, column or box) are shown in an error color.
- The selected cell itself has the strongest highlight.

Acceptance:
- A function returns the 20 peer cells (row, column and box, without the selected cell) for any position (test: corner, center, edge).
- Render test with ratatui `TestBackend` checks that styles differ for row, column, box and the cursor.

## 4. Covered digits (M4)

A small digit bar below or beside the board shows 1-9. A digit is marked as covered (dimmed or crossed) when all nine copies are on the board.

- Only correct placements count, so a wrong digit does not cover its number.
- If the player clears a cell and the count drops below 9, the digit becomes available again.
- Given digits count.

Acceptance:
- Unit test: a function `covered_digits(&Board, &Solution) -> [bool; 9]` returns true only for digits with 9 cells that match the solution.
- The digit bar updates after every move and hint.

## 5. Hints, 3 per game (M4)

- Each game starts with 3 hints. The remaining count is always visible.
- Pressing `H` fills the selected cell with the correct value from the stored solution.
- A hinted cell is marked (for example a different color) and cannot be edited or cleared.
- If the selected cell is a given, or is already filled correctly, no hint is spent.
- If the selected cell holds a wrong digit, the hint overwrites it.
- With 0 hints left, `H` shows a short message and does nothing.
- The number of hints used is stored with the result.

Acceptance:
- Unit tests cover: hint spends one, no hint on givens, no hint at 0, hint overwrites wrong value.

## 6. Game flow (M5)

- Main menu: Continue (if a saved game exists), New game, Dashboard, Quit.
- New game asks for the difficulty.
- Winning shows a result screen with time and hints used.
- `Esc` during a game asks for confirmation. Confirm saves the game in progress and returns to the menu (Continue restores it). Cancel stays in the game. `Esc` on the result screen returns to the menu without a prompt.

## 7. Local storage (M6)

- All data is local JSON, no network. See [ADR 0002](decisions/0002-local-storage-json-serde.md).
- Stored: best results, statistics, the game in progress (puzzle, solution, player input, hints left, elapsed time).
- Writes are atomic (write a temp file, then rename).
- A missing file means a fresh start. A corrupted file is renamed to `save.json.bak` and a fresh state is created, with a warning on screen.
- The file has a `version` field so the format can change later.

Acceptance:
- Round-trip test: save then load gives equal data.
- Test: corrupted input does not crash the app.

## 8. Best results dashboard (M6)

A screen listing results per difficulty:

- best time,
- games won / games started,
- average time of wins,
- hints used in the best game,
- date of the best game.

Rules:
- A result is recorded only when the puzzle is completed.
- Best time is the lowest time among wins for that level.
- Time pauses when the game is paused or the app is closed.

Acceptance:
- Winning a game updates the dashboard immediately.
- An empty state ("No games yet") is shown for a level with no wins.
- Data survives restart.

## 9. Terminal restore (M0, cross-cutting)

- The terminal leaves raw mode and the alternate screen on every exit path: normal quit, error and panic.
- A panic hook restores the terminal before the panic message is printed, so the message stays readable.

Acceptance:
- After `q`, after a returned error and after a deliberate panic, the shell prompt and typed input work normally.
