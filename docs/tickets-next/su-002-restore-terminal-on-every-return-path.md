# SU-002: Restore the terminal on every return path

**Slice:** A. The program opens  
**Depends on:** [SU-001](./su-001-enter-and-leave-terminal-mode.md)  
**Spec:** [features.md §9](../features.md)  
**Rust concepts:** The `Drop` trait, scope, early return with `?`.

## Goal

Move the restore into a drop guard so it runs on normal return and on returned errors.

## You see

With a temporary forced error, the error is printed and the shell works normally.

## Done when

Both the normal path and the forced-error path leave a working shell. Remove the forced error afterwards. `just ci` is green.
