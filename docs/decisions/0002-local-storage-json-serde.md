# 0002. Local storage: JSON with serde

Status: Accepted
Date: 2026-12-15

## Context

The game must keep best results, statistics and the game in progress on the local machine only. The data is small: a few counters per difficulty and one board.

## Decision

Store everything in a single JSON file, `save.json`, in the OS data directory found with the `directories` crate. Use `serde` and `serde_json`. Include a `version` field. Write atomically (temp file, then rename).

## Consequences

- Human-readable and easy to inspect or reset by hand.
- Teaches `serde` derives and file error handling.
- No query power, but none is needed at this size.
- A format change requires a version bump and a small migration step.
- A corrupted file is moved to `save.json.bak` instead of being deleted, so nothing is lost silently.
- SQLite was considered and rejected as too heavy for a few records.
