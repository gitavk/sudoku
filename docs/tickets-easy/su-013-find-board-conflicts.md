# SU-013: Find board conflicts

**Slice:** F. The game knows the rules  
**Depends on:** [SU-012](./su-012-enter-and-clear-digits.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** `HashSet`, iterators.

## Goal

Add `conflicts(&Board) -> HashSet<(usize, usize)>`: cells that repeat a digit in a row, column or box.

## You see

Nothing yet. SU-014 uses it.

## Done when

Tests: duplicate in a row, a column, a box, and a clean board. `just ci` is green.

## Solution

Idea: rows, columns and boxes are all "units" of nine cells. A conflict is two equal digits inside one unit, so one loop covers all three kinds.

1. Create `src/game/rules.rs` and add `pub mod rules;` to `src/game/mod.rs`:

   ```rust
   use std::collections::HashSet;

   use super::board::Board;

   // every cell that shares a digit with another cell of its row, column or box
   pub fn conflicts(board: &Board) -> HashSet<(usize, usize)> {
       let mut found = HashSet::new();
       for unit in units() {
           for (i, &(r1, c1)) in unit.iter().enumerate() {
               let Some(digit) = board.cells[r1][c1].value else {
                   continue;
               };
               // compare only with later cells: each pair is checked once
               for &(r2, c2) in &unit[i + 1..] {
                   if board.cells[r2][c2].value == Some(digit) {
                       // a set ignores duplicates, so a cell in two conflicts is stored once
                       found.insert((r1, c1));
                       found.insert((r2, c2));
                   }
               }
           }
       }
       found
   }

   // 27 units: 9 rows, 9 columns, 9 boxes, each as nine (row, col) pairs
   fn units() -> Vec<[(usize, usize); 9]> {
       let mut units = Vec::with_capacity(27);
       for i in 0..9 {
           units.push(std::array::from_fn(|k| (i, k))); // row i
           units.push(std::array::from_fn(|k| (k, i))); // column i
           let (top, left) = (i / 3 * 3, i % 3 * 3);
           units.push(std::array::from_fn(|k| (top + k / 3, left + k % 3))); // box i
       }
       units
   }

   #[cfg(test)]
   mod tests {
       use super::*;

       fn board_with(cells: &[(usize, usize, u8)]) -> Board {
           let mut board = Board::default();
           for &(r, c, d) in cells {
               board.set(r, c, d);
           }
           board
       }

       #[test]
       fn duplicate_in_a_row() {
           let found = conflicts(&board_with(&[(0, 0, 5), (0, 8, 5)]));
           assert_eq!(found, HashSet::from([(0, 0), (0, 8)]));
       }

       #[test]
       fn duplicate_in_a_column() {
           let found = conflicts(&board_with(&[(0, 3), (8, 3)].map(|(r, c)| (r, c, 2))));
           assert_eq!(found, HashSet::from([(0, 3), (8, 3)]));
       }

       #[test]
       fn duplicate_in_a_box() {
           // different row and column, same box
           let found = conflicts(&board_with(&[(0, 0, 5), (1, 1, 5)]));
           assert_eq!(found, HashSet::from([(0, 0), (1, 1)]));
       }

       #[test]
       fn clean_board_has_no_conflicts() {
           assert!(conflicts(&Board::default()).is_empty());
           // same digit in different units is fine
           assert!(conflicts(&board_with(&[(0, 0, 5), (4, 4, 5)])).is_empty());
       }
   }
   ```

2. Check: `just test rules`, then `just ci`. Nothing is visible yet; SU-014 draws it.
