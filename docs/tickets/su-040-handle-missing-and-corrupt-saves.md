# SU-040: Handle missing and corrupt saves

**Milestone:** Persistence and dashboard  
**Status:** Todo  
**Depends on:** [SU-037](./su-037-locate-local-save-file.md)

## Goal

Treat missing data as fresh state; back up corrupt data and report a warning.

## Done when

Tests verify fresh state and `.bak` recovery without crashing.
