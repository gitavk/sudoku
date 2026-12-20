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
