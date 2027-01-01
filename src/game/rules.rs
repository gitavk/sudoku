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

// `impl Iterator`: return a lazy iterator without naming its long type
// `move`: the closure keeps its own copy of row and col
pub fn peers(row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..81).map(|i| (i / 9, i % 9)).filter(move |&(r, c)| {
        (r, c) != (row, col) && (r == row || c == col || (r / 3 == row / 3 && c / 3 == col / 3))
    })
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

    #[test]
    fn every_cell_has_twenty_peers() {
        // corner, edge, center
        for (row, col) in [(0, 0), (0, 4), (4, 4)] {
            assert_eq!(peers(row, col).count(), 20);
            assert!(!peers(row, col).any(|p| p == (row, col)));
        }
    }
}
