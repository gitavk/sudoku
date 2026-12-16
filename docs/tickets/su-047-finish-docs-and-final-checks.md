# SU-047: Finish docs and final checks

**Milestone:** Polish and release  
**Depends on:** [SU-046](./su-046-document-install-and-capture-example.md)  
**Spec:** [milestones.md M7](../milestones.md)  
**Rust concepts:** Clippy lints, doc comments (`///`), `cargo doc`.

## Goal

Review docs, mark pencil-notes mode as deferred, and make sure formatting, strict clippy, and tests pass locally and in GitHub Actions.

## Done when

`just ci` succeeds locally, the GitHub Actions check is green, and docs link to the ticket index.
