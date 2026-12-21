# SU-023: Add difficulty levels and generate by level

**Slice:** H. Real puzzles  
**Depends on:** [SU-022](./su-022-remove-clues-keeping-uniqueness.md)  
**Spec:** [features.md §2](../features.md)  
**Rust concepts:** Enums with methods, ranges, retry loops.

## Goal

Add `Difficulty { Easy, Normal, Hard }` with clue ranges 40-45, 32-36 and 26-30, and `generate(difficulty, &mut rng) -> Game`. If a target cannot be reached, keep the best result or retry.

## You see

Nothing yet. SU-024 uses it.

## Done when

A seeded test generates 100 puzzles per level: clue count within the range and exactly one solution. `just ci` is green.

## Solution

1. In `src/game/mod.rs`, update: add `Difficulty`, and let `Game` remember its level (the header needs it in SU-026).

   ```rust
   use std::ops::RangeInclusive;

   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum Difficulty {
       Easy,
       Normal,
       Hard,
   }

   impl Difficulty {
       // fewer clues = harder
       pub fn clue_range(self) -> RangeInclusive<usize> {
           match self {
               Difficulty::Easy => 40..=45,
               Difficulty::Normal => 32..=36,
               Difficulty::Hard => 26..=30,
           }
       }
   }

   // Game: add the field, and update `new`
   pub difficulty: Difficulty,

   pub fn new(board: Board, solution: Board, difficulty: Difficulty) -> Self {
       Self { board, solution, difficulty }
   }
   ```

   Fix the call sites in tests: `Game::new(a, b)` becomes `Game::new(a, b, Difficulty::Easy)` (in `game/mod.rs`, `app.rs`, `ui/mod.rs`). In `main.rs` do the same for now.

2. In `src/game/generator.rs`, add `generate`:

   ```rust
   use super::{Difficulty, Game};
   use std::ops::RangeInclusive;

   // clue removal can stall above the target, so retry a limited number of times
   const MAX_TRIES: usize = 20;

   pub fn generate(difficulty: Difficulty, rng: &mut impl Rng) -> Game {
       let range = difficulty.clue_range();
       let mut game = attempt(difficulty, &range, rng);
       for _ in 1..MAX_TRIES {
           if range.contains(&game.board.filled_count()) {
               break;
           }
           game = attempt(difficulty, &range, rng);
       }
       // after MAX_TRIES the last attempt is kept: slightly easier, still a valid puzzle
       game
   }

   fn attempt(difficulty: Difficulty, range: &RangeInclusive<usize>, rng: &mut impl Rng) -> Game {
       let solution = random_solution(rng);
       let target = rng.random_range(range.clone());
       let puzzle = remove_clues(&solution, target, rng);
       Game::new(puzzle, solution, difficulty)
   }
   ```

3. Test (the ticket asks for 100 per level; if `just test` feels slow, run `cargo test --release generator` once to compare):

   ```rust
   #[test]
   fn every_level_respects_its_clue_range_and_is_unique() {
       let mut rng = StdRng::seed_from_u64(2024);
       for difficulty in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
           for _ in 0..100 {
               let game = generate(difficulty, &mut rng);
               assert!(difficulty.clue_range().contains(&game.board.filled_count()));
               assert_eq!(count_solutions(&game.board, 2), 1);
           }
       }
   }
   ```

4. Check: `just test generator`, then `just ci`. Still nothing new on screen.
