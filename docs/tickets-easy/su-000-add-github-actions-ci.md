REDUNDANT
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

## Solution

1. Create `.github/workflows/ci.yml`. The job is named `ci`, so the check on the pull request is called `ci`.

   ```yaml
   name: ci

   on:
     push:
     pull_request:

   jobs:
     ci:
       runs-on: ubuntu-latest
       steps:
         - uses: actions/checkout@v4
         # fmt --check and clippy are part of `just ci`, so install both
         - uses: dtolnay/rust-toolchain@stable
           with:
             components: rustfmt, clippy
         # cache `target/` and the registry: later builds take seconds
         - uses: Swatinem/rust-cache@v2
         # CI runs the same recipe as your machine, so there is one definition of "green"
         - uses: extractions/setup-just@v2
         - run: just ci
   ```

2. Push a branch and open a pull request. The `ci` check should turn green.
3. In GitHub, protect `main` and require the `ci` check (Settings, Branches).
