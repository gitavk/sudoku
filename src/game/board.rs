use std::{fmt, str::FromStr};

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

#[derive(Debug, PartialEq, Eq)]
pub enum ParseBoardError {
    BadChar(char),
}

impl Cell {
    // one place for "can the player edit this?"; SU-025 adds hinted cells here
    pub fn is_locked(&self) -> bool {
        self.given
    }
}

impl Board {
    pub fn set(&mut self, row: usize, col: usize, digit: u8) -> bool {
        let cell = &mut self.cells[row][col];
        if cell.is_locked() || !(1..=9).contains(&digit) {
            return false;
        }
        cell.value = Some(digit);
        true
    }

    pub fn clear(&mut self, row: usize, col: usize) -> bool {
        let cell = &mut self.cells[row][col];
        if cell.is_locked() {
            return false;
        }
        cell.value = None;
        true
    }
}

impl fmt::Display for ParseBoardError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::BadChar(c) => write!(f, "unexpected character {c:?}"),
        }
    }
}

impl std::error::Error for ParseBoardError {}

// implementing FromStr enables `"...".parse::<Board>()`
impl FromStr for Board {
    type Err = ParseBoardError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut board = Board::default();
        // iter_mut().flatten() walks all 81 cells as one list of `&mut Cell`.
        // zip pairs each cell with the next character and stops at the shorter side,
        // so a string of the wrong length can never index out of bounds.
        for (cell, ch) in board.cells.iter_mut().flatten().zip(s.chars()) {
            let value = match ch {
                '0' | '.' => None,
                '1'..='9' => Some(ch as u8 - b'0'),
                other => return Err(ParseBoardError::BadChar(other)),
            };
            *cell = Cell {
                value,
                given: value.is_some(),
            };
        }
        Ok(board)
    }
}

// implementing Display enables `board.to_string()` and `{}` in format strings
impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for cell in self.cells.iter().flatten() {
            match cell.value {
                Some(d) => write!(f, "{d}")?,
                None => write!(f, ".")?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str =
        "530070000600195000098000060800060003400803001700020006060000280000419005000080079";

    #[test]
    fn parse_and_display_round_trip() {
        let board: Board = SAMPLE.parse().unwrap();
        // Display always prints '.', so compare with the '.' form of the input
        assert_eq!(board.to_string(), SAMPLE.replace('0', "."));
        assert_eq!(
            board.cells[0][0],
            Cell {
                value: Some(5),
                given: true
            }
        );
        assert_eq!(board.cells[0][2].value, None);
    }

    #[test]
    fn set_and_clear_an_empty_cell() {
        let mut board = Board::default();
        assert!(board.set(4, 4, 7));
        assert_eq!(board.cells[4][4].value, Some(7));
        assert!(board.clear(4, 4));
        assert_eq!(board.cells[4][4].value, None);
    }

    #[test]
    fn givens_cannot_change() {
        let mut board: Board = SAMPLE.parse().unwrap();
        assert!(!board.set(0, 0, 9));
        assert!(!board.clear(0, 0));
        assert_eq!(board.cells[0][0].value, Some(5));
    }

    #[test]
    fn digit_out_of_range_is_rejected() {
        let mut board = Board::default();
        assert!(!board.set(0, 0, 0));
        assert!(!board.set(0, 0, 10));
    }

    #[test]
    fn bad_character_is_rejected() {
        let text = format!("{}x", "0".repeat(80));
        assert_eq!(text.parse::<Board>(), Err(ParseBoardError::BadChar('x')));
    }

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
    fn parse_error_has_a_readable_message() {
        assert_eq!(
            ParseBoardError::BadChar('x').to_string(),
            "unexpected character 'x'"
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
