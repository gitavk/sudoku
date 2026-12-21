# SU-022: Remove clues keeping uniqueness

**Slice:** H. Real puzzles  
**Depends on:** [SU-021](./su-021-generate-a-complete-grid.md)  
**Spec:** [architecture.md Generation](../architecture.md)  
**Rust concepts:** Shuffled iteration, ownership when trying a change.

## Goal

Visit cells in random order and remove each one only if the puzzle still has exactly one solution. Stop at a target clue count.

## You see

Nothing yet. SU-023 uses it.

## Done when

Seeded tests: result has one solution and the requested clue count. `just ci` is green.

## Solution

Take a full grid, visit the cells in random order, blank one, and keep the blank only if the puzzle still has exactly one solution.

1. In `src/game/board.rs`, update: add a small helper on `Board`.

   ```rust
   // number of filled cells: for a puzzle, its clue count
   pub fn filled_count(&self) -> usize {
       self.cells.iter().flatten().filter(|c| c.value.is_some()).count()
   }
   ```

2. In `src/game/generator.rs`, add the function:

   ```rust
   use super::solver::count_solutions;

   pub fn remove_clues(solution: &Board, target: usize, rng: &mut impl Rng) -> Board {
       // work on a copy: the solution stays intact for the caller
       let mut puzzle = solution.clone();
       let mut order: Vec<(usize, usize)> = (0..81).map(|i| (i / 9, i % 9)).collect();
       order.shuffle(rng);

       let mut clues = 81;
       for (row, col) in order {
           if clues <= target {
               break;
           }
           // `take` moves the value out and leaves None: the "try" step
           let removed = puzzle.cells[row][col].value.take();
           if count_solutions(&puzzle, 2) == 1 {
               clues -= 1;
           } else {
               // not unique any more: put the digit back
               puzzle.cells[row][col].value = removed;
           }
       }
       // what is left are the clues: lock them
       for cell in puzzle.cells.iter_mut().flatten() {
           cell.given = cell.value.is_some();
       }
       puzzle
   }
   ```

   If this stalls above `target`, the function returns the best it reached; SU-023 handles that.

3. Speed. The uniqueness check runs dozens of times per puzzle and the solver is naive. Make it pick the most constrained empty cell instead of the first one. In `src/game/solver.rs`, replace `first_empty` with:

   ```rust
   fn candidates(board: &Board, row: usize, col: usize) -> usize {
       (1..=9).filter(|&d| can_place(board, row, col, d)).count()
   }

   // fewest candidates first: dead ends show up at once, so the search stays small
   pub(super) fn most_constrained_empty(board: &Board) -> Option<(usize, usize)> {
       let mut best: Option<((usize, usize), usize)> = None;
       for row in 0..9 {
           for col in 0..9 {
               if board.cells[row][col].value.is_some() {
                   continue;
               }
               let n = candidates(board, row, col);
               if best.is_none_or(|(_, fewest)| n < fewest) {
                   best = Some(((row, col), n));
               }
           }
       }
       best.map(|(cell, _)| cell)
   }
   ```

   Update the three callers (`fill`, `count_into`, and `fill_random` in `generator.rs`, including its `use`) from `first_empty` to `most_constrained_empty`. The existing tests prove nothing broke.

4. Tests in the `tests` module of `generator.rs`:

   ```rust
   #[test]
   fn puzzle_has_one_solution_and_the_target_clue_count() {
       let mut rng = StdRng::seed_from_u64(3);
       let solution = random_solution(&mut rng);
       let puzzle = remove_clues(&solution, 40, &mut rng);
       assert_eq!(puzzle.filled_count(), 40);
       assert_eq!(count_solutions(&puzzle, 2), 1);
       // every clue comes from the solution and is locked
       for (p, s) in puzzle.cells.iter().flatten().zip(solution.cells.iter().flatten()) {
           assert_eq!(p.given, p.value.is_some());
           if p.value.is_some() {
               assert_eq!(p.value, s.value);
           }
       }
   }
   ```

5. Check: `just test generator`, then `just ci`.
