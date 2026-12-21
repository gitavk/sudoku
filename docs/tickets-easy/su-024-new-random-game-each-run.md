# SU-024: Start a new random game each run

**Slice:** H. Real puzzles  
**Depends on:** [SU-023](./su-023-difficulty-levels-and-generation.md), [SU-019](./su-019-implement-backtracking-solver.md)  
**Spec:** [features.md §2](../features.md)  
**Rust concepts:** Wiring modules together, ownership of `App`.

## Goal

Build the game in `App` with the generator and drop the hardcoded puzzle and the temporary `S` key. Keep the hardcoded puzzle and solution as test fixtures.

## You see

A different Easy puzzle on every launch, playable to a win.

## Done when

A test checks that a generated game has a valid solution. Manual: solve one. `just ci` is green.

## Solution

1. In `src/main.rs`, update `main`: build the game with the generator. `rand::rng()` is a random generator seeded by the OS, so each launch differs.

   ```rust
   use sudoku::game::{Difficulty, generator::generate};

   // replaces the two `parse` lines and the `Game::new(...)` call
   let mut app = App::new(generate(Difficulty::Easy, &mut rand::rng()));
   ```

   Delete the unused imports of `Board`, `PUZZLE`, `SOLUTION` and `Game`.

2. Remove the temporary `S` key:
   - `src/input.rs`: delete `Solve` from `Action` and its arm in `from_key`.
   - `src/app.rs`: delete the `Action::Solve` arm and the `solve` import.

   `solve` stays in `game/solver.rs`: the generator tests and later tickets use it.

3. Keep the hardcoded puzzle only for tests. In `src/game/mod.rs`, update:

   ```rust
   // compiled only for `cargo test`: the program no longer ships these constants
   #[cfg(test)]
   pub mod puzzle;
   ```

4. Test in `src/game/generator.rs`: a generated game is consistent.

   ```rust
   #[test]
   fn generated_game_has_a_valid_solution() {
       use crate::game::solver::solve;

       let game = generate(Difficulty::Easy, &mut StdRng::seed_from_u64(5));
       assert!(conflicts(&game.solution).is_empty());
       // solving the puzzle gives exactly the stored solution
       let solved = solve(&game.board).unwrap();
       assert_eq!(solved.to_string(), game.solution.to_string());
   }
   ```

5. Check: `just run` twice, you get different Easy puzzles. Solve one and see the message. `just ci`.
