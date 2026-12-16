# SU-036: Add serializable save data types

**Milestone:** Persistence and dashboard  
**Depends on:** [SU-012](./su-012-complete-core-model-test-coverage.md), [SU-018](./su-018-generate-puzzles-by-difficulty.md), [SU-028](./su-028-add-three-use-hint-behavior.md), [SU-030](./su-030-add-game-timer-and-pause.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** `serde` derives, a `version` field.

## Goal

Add the `serde` and `serde_json` crates. Define versioned data for the active game, statistics, and best results (`SaveData`, `Stats`, `BestResult`).

## Done when

Round-trip serialization test preserves all fields.
