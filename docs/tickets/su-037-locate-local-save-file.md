# SU-037: Locate local save file

**Milestone:** Persistence and dashboard  
**Depends on:** [SU-036](./su-036-add-serializable-save-data-types.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** `PathBuf`, the `directories` crate, injecting a base path.

## Goal

Add the `directories` crate. Use OS data directory conventions for the application save path.

## Done when

Unit test verifies path construction with an injectable base directory.
