# SU-020: Count solutions up to two

**Slice:** H. Real puzzles  
**Depends on:** [SU-019](./su-019-implement-backtracking-solver.md)  
**Spec:** [architecture.md Generation](../architecture.md)  
**Rust concepts:** Early exit from recursion, limits.

## Goal

Add a counter that stops as soon as it finds two solutions. It is the uniqueness check for the generator.

## You see

Nothing yet. SU-022 uses it.

## Done when

Tests: a board with 0, 1 and 2+ solutions. `just ci` is green.

## Solution

"Unique" only needs the answer 0, 1 or "2 or more", so the search stops as soon as the counter reaches the limit. Without the limit, an empty board would try to enumerate billions of grids.

1. In `src/game/solver.rs`, add the function and its recursive helper:

   ```rust
   // counts solutions, but never looks for more than `limit`
   pub fn count_solutions(board: &Board, limit: usize) -> usize {
       if !conflicts(board).is_empty() {
           return 0;
       }
       let mut work = board.clone();
       let mut count = 0;
       count_into(&mut work, limit, &mut count);
       count
   }

   // `count` is a mutable borrow shared by every level of the recursion
   fn count_into(board: &mut Board, limit: usize, count: &mut usize) {
       let Some((row, col)) = first_empty(board) else {
           *count += 1; // a full board is one more solution
           return;
       };
       for digit in 1..=9 {
           if *count >= limit {
               break; // early exit: stop trying digits and unwind
           }
           if can_place(board, row, col, digit) {
               board.cells[row][col].value = Some(digit);
               count_into(board, limit, count);
           }
       }
       board.cells[row][col].value = None; // undo on every way out
   }
   ```

2. Tests (reuse the dead-end board idea from SU-019):

   ```rust
   #[test]
   fn counts_zero_one_and_many() {
       // 0: the dead-end board
       let mut dead = Board::default();
       for col in 0..8 {
           dead.set(0, col, col as u8 + 1);
       }
       dead.set(1, 8, 9);
       assert_eq!(count_solutions(&dead, 2), 0);

       // 1: the hardcoded puzzle has exactly one solution
       let puzzle: Board = PUZZLE.parse().unwrap();
       assert_eq!(count_solutions(&puzzle, 2), 1);

       // 2+: an empty board has countless solutions, the search stops at the limit
       assert_eq!(count_solutions(&Board::default(), 2), 2);
   }
   ```

3. Check: `just test solver`, then `just ci`.
