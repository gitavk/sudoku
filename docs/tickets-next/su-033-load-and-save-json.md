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
