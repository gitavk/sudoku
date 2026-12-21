# SU-035: Handle corrupt saves

**Slice:** K. Persistence  
**Depends on:** [SU-034](./su-034-save-game-and-continue.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** Error handling at a boundary, `fs::rename`.

## Goal

A save that fails to parse is renamed to `save.json.bak`, a fresh state is created, and a warning is shown on screen.

## You see

Break the file by hand: the app starts and shows a warning.

## Done when

Test: corrupt input does not crash and leaves a `.bak` file. `just ci` is green.

## Solution

The boundary rule: data from the outside (a file a human may edit) must never crash the program. `load` handles the bad case itself and reports it as a flag, so the app can warn the player.

1. In `src/storage.rs`, update: `load` returns what it found plus a "was corrupt" flag.

   ```rust
   #[derive(Debug, Default, PartialEq)]
   pub struct Loaded {
       pub data: SaveData,
       pub corrupt: bool,
   }

   pub fn load(path: &Path) -> io::Result<Loaded> {
       // read bytes, not a String: a file that is not even UTF-8 is corrupt too
       let bytes = match fs::read(path) {
           Ok(bytes) => bytes,
           Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Loaded::default()),
           Err(e) => return Err(e),
       };
       match serde_json::from_slice(&bytes) {
           Ok(data) => Ok(Loaded { data, corrupt: false }),
           Err(_) => {
               // keep the broken file for the owner to look at; the next save writes a new one
               fs::rename(path, path.with_extension("json.bak"))?;
               Ok(Loaded { data: SaveData::default(), corrupt: true })
           }
       }
   }
   ```

   In the SU-033 tests, `load(&path).unwrap()` becomes `load(&path).unwrap().data`. Add the new test:

   ```rust
   #[test]
   fn corrupt_file_is_moved_aside() {
       let dir = test_dir("corrupt");
       fs::create_dir_all(&dir).unwrap();
       let path = dir.join("save.json");
       fs::write(&path, "{ this is not json").unwrap();

       let loaded = load(&path).unwrap();
       assert!(loaded.corrupt);
       assert_eq!(loaded.data, SaveData::default());
       assert!(!path.exists());
       assert_eq!(fs::read_to_string(path.with_extension("json.bak")).unwrap(), "{ this is not json");
       let _ = fs::remove_dir_all(&dir);
   }
   ```

2. In `src/app.rs`, update `with_save`: a corrupt load becomes a message.

   ```rust
   use crate::storage::{self, Loaded};

   pub fn with_save(save_path: Option<PathBuf>, loaded: Loaded) -> Self {
       // `then_some`: Some(text) when the flag is true, otherwise None
       let message = loaded.corrupt.then_some("Save file was damaged: moved to save.json.bak");
       Self { save_path, data: loaded.data, message, ..Self::default() }
   }
   ```

   Test: `App::with_save(None, Loaded { corrupt: true, ..Loaded::default() }).message.is_some()`. Update other callers of `with_save` to pass `Loaded::default()` instead of a `SaveData`.

3. In `src/main.rs`, update: `let loaded = path.as_deref().map(storage::load).transpose()?.unwrap_or_default();` and `App::with_save(path, loaded)`.

4. In `src/ui/mod.rs`, update `draw`: the message needs a place on every screen, not just in the game. Split off one footer row for all screens:

   ```rust
   let [body, footer] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
   // the match now draws into `body` instead of `inner`, then:
   frame.render_widget(
       Paragraph::new(app.message.unwrap_or("")).alignment(Alignment::Center),
       footer,
   );
   ```

   In `draw_play`, delete the status row (the third `Constraint::Length(1)`, `status_area` and its `Paragraph`), so its layout is `[header, board, bar]`; the footer replaces it.

5. Render test: an app built with `Loaded { corrupt: true, .. }`, drawn on the menu, contains `damaged`.

6. Check by hand: put `garbage` into `save.json` (`~/.local/share/sudoku/` on Linux), start the game: the menu shows the warning and `save.json.bak` exists. `just ci`.
