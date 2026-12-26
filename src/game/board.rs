// Copy: a Cell is tiny, so passing it around by value is simpler than references
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cell {
    // None = empty
    pub value: Option<u8>,
    // true = part of the puzzle, the player must not change it
    pub given: bool,
}

// [[Cell; 9]; 9]: sizes are part of the type, so a board can never be 8x10
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Board {
    pub cells: [[Cell; 9]; 9],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_board_is_empty() {
        let board = Board::default();
        assert!(
            board
                .cells
                .iter()
                .flatten()
                .all(|c| c.value.is_none() && !c.given)
        );
    }

    #[test]
    fn given_and_entered_cells_differ() {
        let mut board = Board::default();
        board.cells[0][0] = Cell {
            value: Some(5),
            given: true,
        };
        board.cells[0][1] = Cell {
            value: Some(3),
            given: false,
        };
        assert!(board.cells[0][0].given);
        assert!(!board.cells[0][1].given);
        assert_eq!(board.cells[0][1].value, Some(3));
        assert_eq!(board.cells[0][2].value, None);
    }
}
