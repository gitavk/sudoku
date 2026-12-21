# SU-033: Load and save the JSON file

**Slice:** K. Persistence  
**Depends on:** [SU-032](./su-032-add-serializable-save-data-types.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** File I/O, `PathBuf`, `Result` and `?`, atomic write.

## Goal

Add `storage.rs`. Add `directories` for the data folder, and `anyhow` if you want one error type. Load `save.json` (missing file means a fresh state) and save by writing a temporary file and renaming it.

## You see

Nothing yet. SU-034 uses it.

## Done when

Tests with a temp directory: round trip, missing file, and no leftover temporary file after a save. `just ci` is green.

## Solution

`anyhow` is skipped: `io::Result` is enough. `io::Error::other` wraps a JSON error into an `io::Error`.

1. Add the crate for the platform's data folder (`~/.local/share/sudoku` on Linux):

   ```sh
   cargo add directories
   ```

2. Create `src/storage.rs` and add `pub mod storage;` to `src/lib.rs`:

   ```rust
   use std::{
       fs, io,
       path::{Path, PathBuf},
   };

   use directories::ProjectDirs;

   use crate::game::save::SaveData;

   // None when the platform has no home directory
   pub fn default_path() -> Option<PathBuf> {
       ProjectDirs::from("", "", "sudoku").map(|dirs| dirs.data_dir().join("save.json"))
   }

   // a missing file is not an error: it is a first run
   pub fn load(path: &Path) -> io::Result<SaveData> {
       match fs::read_to_string(path) {
           Ok(text) => serde_json::from_str(&text).map_err(io::Error::other),
           Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(SaveData::default()),
           Err(e) => Err(e),
       }
   }

   // write next to the target, then rename: a crash mid-write cannot leave
   // a half-written save.json, because rename replaces the file in one step
   pub fn save(path: &Path, data: &SaveData) -> io::Result<()> {
       if let Some(dir) = path.parent() {
           fs::create_dir_all(dir)?;
       }
       let tmp = path.with_extension("json.tmp");
       let text = serde_json::to_string_pretty(data).map_err(io::Error::other)?;
       fs::write(&tmp, text)?;
       fs::rename(&tmp, path)
   }

   #[cfg(test)]
   mod tests {
       use std::time::Duration;

       use super::*;
       use crate::game::{Difficulty, board::Board, save::SavedGame};

       // a fresh folder per test, without an extra crate; the process id keeps parallel runs apart
       fn test_dir(name: &str) -> PathBuf {
           let dir = std::env::temp_dir().join(format!("sudoku-test-{}-{name}", std::process::id()));
           let _ = fs::remove_dir_all(&dir);
           dir
       }

       #[test]
       fn round_trip() {
           let dir = test_dir("round-trip");
           let path = dir.join("save.json");
           let mut data = SaveData::default();
           data.game = Some(SavedGame {
               board: Board::default(),
               solution: Board::default(),
               difficulty: Difficulty::Normal,
               hints_left: 1,
               elapsed: Duration::from_secs(9),
           });
           save(&path, &data).unwrap(); // creates the folder too
           assert_eq!(load(&path).unwrap(), data);
           let _ = fs::remove_dir_all(&dir);
       }

       #[test]
       fn missing_file_gives_a_fresh_state() {
           let path = test_dir("missing").join("save.json");
           assert_eq!(load(&path).unwrap(), SaveData::default());
       }

       #[test]
       fn no_temporary_file_is_left_behind() {
           let dir = test_dir("tmp");
           let path = dir.join("save.json");
           save(&path, &SaveData::default()).unwrap();
           assert!(path.exists());
           assert!(!path.with_extension("json.tmp").exists());
           let _ = fs::remove_dir_all(&dir);
       }
   }
   ```

   Clippy may suggest building `SaveData` with the field in the struct literal instead of `let mut data` plus assignment (`field_reassign_with_default`). If it does, write `SaveData { game: Some(...), ..SaveData::default() }`.

3. Check: `just test storage`, then `just ci`. Nothing visible yet.
