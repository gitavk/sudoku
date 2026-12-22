# SU-004: Restore terminal on panic

**Milestone:** Project setup  
**Depends on:** [SU-003a](./su-003a-restore-terminal-on-every-return-path.md)  
**Spec:** [features.md §9](../features.md)  
**Rust concepts:** `std::panic::take_hook` and `set_hook`, closures.

## Goal

Install a panic hook that restores terminal state before printing panic details.

## Done when

A deliberate panic leaves the shell usable and the panic readable.
