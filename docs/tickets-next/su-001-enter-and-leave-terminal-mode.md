# SU-001: Enter and leave terminal mode

**Slice:** A. The program opens  
**Depends on:** [SU-000](./su-000-add-github-actions-ci.md)  
**Spec:** [features.md §9](../features.md)  
**Rust concepts:** `Result` in `main`, the `?` operator, macros such as `execute!`.

## Goal

Add `crossterm`. Enable raw mode and the alternate screen, wait for one key press, then leave both and return.

## You see

A blank alternate screen; one key press brings back the shell with the earlier output intact.

## Done when

`just run` behaves as described. `just ci` is green. `just ci` is green.
