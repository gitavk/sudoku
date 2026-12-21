# SU-032: Add serializable save data types

**Slice:** K. Persistence  
**Depends on:** [SU-031](./su-031-confirm-before-leaving-and-multi-game.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** `serde` derives, versioned formats.

## Goal

Add `serde` and `serde_json`. Derive `Serialize` and `Deserialize` on the data that is saved and add a `SaveData` type with a `version` field. `game/` keeps no file I/O.

## You see

Nothing yet. SU-033 uses it.

## Done when

Test: serialize and deserialize in memory gives equal data. `just ci` is green.

## Solution

What is saved: the board, its solution, the level, the hints left and the elapsed play time. The `Timer` holds an `Instant` (it means nothing after a restart), so the file stores the elapsed `Duration` instead and SU-034 rebuilds the timer from it.

1. Add the crates:

   ```sh
   cargo add serde --features derive
   cargo add serde_json
   ```

2. Derive the traits on the existing data types:

   ```rust
   // src/game/board.rs: add `Serialize, Deserialize` to the derive list of Cell and Board
   use serde::{Deserialize, Serialize};

   // src/game/mod.rs: the same for Difficulty
   ```

   Arrays and nested arrays serialize out of the box.

3. Create `src/game/save.rs` and add `pub mod save;` to `src/game/mod.rs`. It is plain data: no file access, so it stays inside the `game/` rules.

   ```rust
   use std::time::Duration;

   use serde::{Deserialize, Serialize};

   use super::{Difficulty, board::Board};

   // bump when the file layout changes in a way old files cannot be read
   pub const SAVE_VERSION: u32 = 1;

   #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
   pub struct SavedGame {
       pub board: Board,
       pub solution: Board,
       pub difficulty: Difficulty,
       pub hints_left: u8,
       pub elapsed: Duration,
   }

   #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
   pub struct SaveData {
       pub version: u32,
       // None = no game in progress
       pub game: Option<SavedGame>,
   }

   // a fresh state: what a missing file means
   impl Default for SaveData {
       fn default() -> Self {
           Self { version: SAVE_VERSION, game: None }
       }
   }

   #[cfg(test)]
   mod tests {
       use super::*;
       use crate::game::puzzle::{PUZZLE, SOLUTION};

       #[test]
       fn save_data_round_trips_through_json() {
           let data = SaveData {
               version: SAVE_VERSION,
               game: Some(SavedGame {
                   board: PUZZLE.parse().unwrap(),
                   solution: SOLUTION.parse().unwrap(),
                   difficulty: Difficulty::Hard,
                   hints_left: 2,
                   elapsed: Duration::from_secs(125),
               }),
           };
           let text = serde_json::to_string(&data).unwrap();
           let back: SaveData = serde_json::from_str(&text).unwrap();
           assert_eq!(back, data);
       }

       #[test]
       fn default_is_an_empty_current_version() {
           let data = SaveData::default();
           assert_eq!(data.version, SAVE_VERSION);
           assert!(data.game.is_none());
       }
   }
   ```

4. Check: `just test save`, then `just ci`. Nothing visible yet.
