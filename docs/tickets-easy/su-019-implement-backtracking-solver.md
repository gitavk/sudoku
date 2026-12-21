# SU-019: Implement the backtracking solver

**Slice:** H. Real puzzles  
**Depends on:** [SU-018](./su-018-show-covered-digit-bar.md)  
**Spec:** [architecture.md Generation](../architecture.md)  
**Rust concepts:** Recursion, `&mut Board` vs clone, `Option`.

## Goal

Add `game/solver.rs` with `solve(&Board) -> Option<Board>`. Add a temporary `S` key that fills in the solution so you can see it work. SU-024 removes the key.

## You see

Press `S` and the solution appears.

## Done when

Tests: solves the hardcoded puzzle to its stored solution; returns `None` for an unsolvable board. `just ci` is green.

## Solution

Backtracking: take the first empty cell, try 1..9, keep a digit if no peer has it, recurse; if nothing fits, undo and go back.

1. Create `src/game/solver.rs` and add `pub mod solver;` to `src/game/mod.rs`:

   ```rust
   use super::{
       board::Board,
       rules::{conflicts, peers},
   };

   // clones once: the caller's board stays untouched, `fill` works on the copy
   pub fn solve(board: &Board) -> Option<Board> {
       // givens that already clash have no solution
       if !conflicts(board).is_empty() {
           return None;
       }
       let mut work = board.clone();
       if fill(&mut work) { Some(work) } else { None }
   }

   // true = the board is complete; false = dead end, board is back as it was
   fn fill(board: &mut Board) -> bool {
       let Some((row, col)) = first_empty(board) else {
           return true; // no empty cell left: solved
       };
       for digit in 1..=9 {
           if can_place(board, row, col, digit) {
               board.cells[row][col].value = Some(digit);
               if fill(board) {
                   return true;
               }
           }
       }
       // nothing fits: undo, so the caller can try its next digit
       board.cells[row][col].value = None;
       false
   }

   // pub(super): the generator in `game/` reuses these two helpers
   pub(super) fn first_empty(board: &Board) -> Option<(usize, usize)> {
       (0..81)
           .map(|i| (i / 9, i % 9))
           .find(|&(row, col)| board.cells[row][col].value.is_none())
   }

   pub(super) fn can_place(board: &Board, row: usize, col: usize, digit: u8) -> bool {
       peers(row, col).all(|(r, c)| board.cells[r][c].value != Some(digit))
   }

   #[cfg(test)]
   mod tests {
       use super::*;
       use crate::game::puzzle::{PUZZLE, SOLUTION};

       #[test]
       fn solves_the_hardcoded_puzzle() {
           let board: Board = PUZZLE.parse().unwrap();
           let solved = solve(&board).unwrap();
           assert_eq!(solved.to_string(), SOLUTION);
       }

       #[test]
       fn dead_end_board_has_no_solution() {
           // row 0 holds 1..=8 and column 8 holds a 9 below it: cell (0, 8) has no candidate
           let mut board = Board::default();
           for col in 0..8 {
               board.set(0, col, col as u8 + 1);
           }
           board.set(1, 8, 9);
           assert_eq!(solve(&board), None);
       }

       #[test]
       fn clashing_givens_have_no_solution() {
           let mut board = Board::default();
           board.set(0, 0, 5);
           board.set(0, 1, 5);
           assert_eq!(solve(&board), None);
       }
   }
   ```

2. Temporary `S` key, to see it work. In `src/input.rs`, update: add `Solve` to `Action` and the arm `KeyCode::Char('s' | 'S') => Some(Action::Solve),` in `from_key`.

3. In `src/app.rs`, update `update`:

   ```rust
   use crate::game::solver::solve;

   // temporary, removed in SU-024
   Action::Solve => {
       if let Some(solved) = solve(&self.game.board) {
           self.game.board = solved;
       }
   }
   ```

4. Check: `just run`, press `S`, the solution appears (then the win message too). `just ci`.
