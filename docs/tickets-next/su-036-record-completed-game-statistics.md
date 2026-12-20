# SU-036: Record completed game statistics

**Slice:** K. Persistence  
**Depends on:** [SU-035](./su-035-handle-corrupt-saves.md)  
**Spec:** [features.md §8](../features.md)  
**Rust concepts:** `HashMap`, aggregation, dates with `chrono`.

## Goal

Add `chrono`. On a win, record per difficulty: games started and won, total win time, and the best result with hints used and date.

## You see

Nothing yet. SU-037 shows it.

## Done when

Tests: counts, lowest time wins as best, average time. `just ci` is green.
