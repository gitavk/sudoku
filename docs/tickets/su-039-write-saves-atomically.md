# SU-039: Write saves atomically

**Milestone:** Persistence and dashboard  
**Depends on:** [SU-038](./su-038-load-and-save-json-data.md)  
**Spec:** [features.md §7](../features.md)  
**Rust concepts:** `std::fs::rename`, temporary files.

## Goal

Change the save to write a temporary sibling file and rename it into place.

## Done when

Test confirms completed writes leave valid JSON at target path.
