# SU-010: Parse and display boards

**Slice:** D. A real puzzle on screen  
**Depends on:** [SU-009](./su-009-define-cell-and-board-types.md)  
**Spec:** [architecture.md Module layout](../architecture.md)  
**Rust concepts:** Traits `FromStr` and `Display`, custom error type.

## Goal

Parse a board from an 81-character string (`0` or `.` for empty) and print it back.

## You see

Nothing yet. SU-011 uses it.

## Done when

Tests: round trip, wrong length, bad character. `just ci` is green.

## Solution

All changes are in `src/game/board.rs`. Parsed digits are givens: a puzzle string lists the clues.

1. Add the error type and the two trait impls above the `tests` module:

   ```rust
   use std::{fmt, str::FromStr};

   #[derive(Debug, PartialEq, Eq)]
   pub enum ParseBoardError {
       WrongLength(usize),
       BadChar(char),
   }

   // Display gives the human message, `Error` lets it work with `?` and `Box<dyn Error>`
   impl fmt::Display for ParseBoardError {
       fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
           match self {
               Self::WrongLength(n) => write!(f, "expected 81 characters, got {n}"),
               Self::BadChar(c) => write!(f, "unexpected character {c:?}"),
           }
       }
   }

   impl std::error::Error for ParseBoardError {}

   // implementing FromStr enables `"...".parse::<Board>()`
   impl FromStr for Board {
       type Err = ParseBoardError;

       fn from_str(s: &str) -> Result<Self, Self::Err> {
           // chars().count(), not len(): len() counts bytes
           let len = s.chars().count();
           if len != 81 {
               return Err(ParseBoardError::WrongLength(len));
           }
           let mut board = Board::default();
           for (i, ch) in s.chars().enumerate() {
               let value = match ch {
                   '0' | '.' => None,
                   '1'..='9' => Some(ch as u8 - b'0'),
                   other => return Err(ParseBoardError::BadChar(other)),
               };
               board.cells[i / 9][i % 9] = Cell { value, given: value.is_some() };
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
   ```

2. Add tests in the `tests` module:

   ```rust
   const SAMPLE: &str =
       "530070000600195000098000060800060003400803001700020006060000280000419005000080079";

   #[test]
   fn parse_and_display_round_trip() {
       let board: Board = SAMPLE.parse().unwrap();
       // Display always prints '.', so compare with the '.' form of the input
       assert_eq!(board.to_string(), SAMPLE.replace('0', "."));
       assert_eq!(board.cells[0][0], Cell { value: Some(5), given: true });
       assert_eq!(board.cells[0][2].value, None);
   }

   #[test]
   fn wrong_length_is_rejected() {
       assert_eq!("123".parse::<Board>(), Err(ParseBoardError::WrongLength(3)));
   }

   #[test]
   fn bad_character_is_rejected() {
       let text = format!("{}x", "0".repeat(80));
       assert_eq!(text.parse::<Board>(), Err(ParseBoardError::BadChar('x')));
   }
   ```

3. Check: `just test board`, then `just ci`.
