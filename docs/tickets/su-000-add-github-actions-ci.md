# SU-000: Add GitHub Actions CI

**Milestone:** Project setup  
**Depends on:** None  
**Spec:** [architecture.md Tooling](../architecture.md)  
**Rust concepts:** None; tooling only (`rustfmt` and `clippy` components, cargo caching).

## Goal

Add `.github/workflows/ci.yml` so every push and pull request runs `just ci` (format check, strict clippy, tests) on stable Rust with `rustfmt` and `clippy`, with `just` installed in the job. Do this before any other code so every later ticket is checked automatically.

## Done when

The workflow is green on the current package, and breaking formatting on a scratch branch turns the check red.
