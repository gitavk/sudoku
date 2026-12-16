# SU-038: Load and save JSON data

**Milestone:** Persistence and dashboard  
**Depends on:** [SU-036](./su-036-add-serializable-save-data-types.md), [SU-037](./su-037-locate-local-save-file.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** `serde_json`, `anyhow`, `?`.

## Goal

Add the `anyhow` crate. Read and write the versioned JSON save format.

## Done when

Temp-directory test saves and reloads equivalent data.
