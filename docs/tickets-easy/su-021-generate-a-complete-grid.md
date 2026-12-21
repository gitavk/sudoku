# SU-021: Generate a complete grid

**Slice:** H. Real puzzles  
**Depends on:** [SU-020](./su-020-count-solutions-up-to-two.md)  
**Spec:** [architecture.md Generation](../architecture.md)  
**Rust concepts:** The `rand` crate, seeding, shuffling.

## Goal

Add `rand`. Fill an empty grid with randomized backtracking, taking the RNG as a parameter so tests can seed it.

## You see

Nothing yet. SU-022 uses it.

## Done when

Tests with a seeded RNG: grid is full, has no conflicts, and the same seed gives the same grid. `just ci` is green.

## Solution

The same backtracking as the solver, but the digits are tried in random order. On an empty board this finds a random complete grid.

1. Add the crate:

   ```sh
   cargo add rand
   ```

2. Create `src/game/generator.rs` and add `pub mod generator;` to `src/game/mod.rs`:

   ```rust
   use rand::{Rng, seq::SliceRandom};

   use super::{
       board::Board,
       solver::{can_place, first_empty},
   };

   // the RNG is a parameter: production passes a random one, tests pass a seeded one
   pub fn random_solution(rng: &mut impl Rng) -> Board {
       let mut board = Board::default();
       // an empty board always has a solution, so the result can be ignored
       fill_random(&mut board, rng);
       board
   }

   fn fill_random(board: &mut Board, rng: &mut impl Rng) -> bool {
       let Some((row, col)) = first_empty(board) else {
           return true;
       };
       let mut digits = [1u8, 2, 3, 4, 5, 6, 7, 8, 9];
       digits.shuffle(rng);
       for digit in digits {
           if can_place(board, row, col, digit) {
               board.cells[row][col].value = Some(digit);
               if fill_random(board, rng) {
                   return true;
               }
           }
       }
       board.cells[row][col].value = None;
       false
   }

   #[cfg(test)]
   mod tests {
       use rand::{SeedableRng, rngs::StdRng};

       use super::*;
       use crate::game::rules::conflicts;

       #[test]
       fn grid_is_full_and_valid() {
           let board = random_solution(&mut StdRng::seed_from_u64(1));
           assert!(board.cells.iter().flatten().all(|c| c.value.is_some()));
           assert!(conflicts(&board).is_empty());
       }

       #[test]
       fn same_seed_gives_same_grid() {
           let a = random_solution(&mut StdRng::seed_from_u64(7));
           let b = random_solution(&mut StdRng::seed_from_u64(7));
           let c = random_solution(&mut StdRng::seed_from_u64(8));
           assert_eq!(a, b);
           assert_ne!(a, c);
       }
   }
   ```

   Edition 2024 note: `gen` is a reserved word, which is why `rand` 0.9 names its methods `random`, `random_range`.

3. Check: `just test generator`, then `just ci`.
