pub mod board;
pub mod puzzle;
pub mod rules;

use board::Board;

#[derive(Debug, Clone)]
pub struct Game {
    pub board: Board,
    pub solution: Board,
}

impl Game {
    pub fn new(board: Board, solution: Board) -> Self {
        Self { board, solution }
    }

    // compare with the solution, not only "no conflicts": a full board
    // without conflicts is not necessarily the intended one
    pub fn is_complete(&self) -> bool {
        let mine = self.board.cells.iter().flatten();
        let theirs = self.solution.cells.iter().flatten();
        mine.zip(theirs)
            .all(|(a, b)| a.value.is_some() && a.value == b.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use puzzle::{PUZZLE, SOLUTION};

    // the puzzle with every empty cell filled from the solution
    fn solved_game() -> Game {
        let solution: Board = SOLUTION.parse().unwrap();
        let mut board: Board = PUZZLE.parse().unwrap();
        for row in 0..9 {
            for col in 0..9 {
                // givens are locked and already correct, so `set` refusing them is fine
                board.set(row, col, solution.cells[row][col].value.unwrap());
            }
        }
        Game::new(board, solution)
    }

    #[test]
    fn complete_board_is_detected() {
        assert!(solved_game().is_complete());
    }

    #[test]
    fn one_empty_cell_is_not_complete() {
        let mut game = solved_game();
        game.board.clear(0, 2); // (0, 2) is not a given
        assert!(!game.is_complete());
    }

    #[test]
    fn one_wrong_digit_is_not_complete() {
        let mut game = solved_game();
        game.board.set(0, 2, 9); // the solution has 4 there
        assert!(!game.is_complete());
    }
}
