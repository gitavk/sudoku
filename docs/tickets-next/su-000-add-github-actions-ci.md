# SU-000: Add GitHub Actions CI

**Slice:** A. The program opens  
**Depends on:** none  
**Spec:** [architecture.md Tooling](../architecture.md)  
**Rust concepts:** GitHub Actions basics, `just` recipes.

## Goal

Run `just ci` on every push and pull request, so every later ticket is checked the same way locally and remotely.

## You see

A green check on a pull request.

## Done when

A pull request shows the `ci` check passing. `just ci` is green.
