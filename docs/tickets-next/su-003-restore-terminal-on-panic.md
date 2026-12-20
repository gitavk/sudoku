# SU-003: Restore the terminal on panic

**Slice:** A. The program opens  
**Depends on:** [SU-002](./su-002-restore-terminal-on-every-return-path.md)  
**Spec:** [features.md §9](../features.md)  
**Rust concepts:** `std::panic::take_hook` and `set_hook`, closures.

## Goal

Install a panic hook that restores the terminal before the panic message is printed.

## You see

A deliberate panic leaves a working shell and a readable message.

## Done when

A temporary `panic!` after setup shows a readable message and a working shell. Remove it afterwards. `just ci` is green.
