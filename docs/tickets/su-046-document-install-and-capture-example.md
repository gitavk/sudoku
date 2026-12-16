# SU-046: Document install and capture example

**Milestone:** Polish and release  
**Depends on:** [SU-043](./su-043-add-dashboard-screen.md), [SU-044](./su-044-handle-resize-and-small-terminals.md), [SU-045a](./su-045a-add-help-overlay.md)  
**Spec:** [milestones.md M7](../milestones.md)  
**Rust concepts:** Release profile, `cargo install`.

## Goal

Add a README screenshot or recording of the finished UI and verify release build/install instructions.

## Done when

`cargo build --release` and `cargo install --path .` succeed on a fresh checkout.
