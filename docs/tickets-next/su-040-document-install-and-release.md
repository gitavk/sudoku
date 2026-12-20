# SU-040: Document install and finish

**Slice:** L. Polish  
**Depends on:** [SU-039](./su-039-add-help-overlay.md)  
**Spec:** [README](../../README.md)  
**Rust concepts:** Release profile, `cargo install --path .`, `cargo doc`.

## Goal

Add a README screenshot or recording, check that `cargo build --release` and `cargo install --path .` work, and try the game in tmux and a second terminal.

## You see

A project you would show to someone.

## Done when

A fresh clone builds, passes `just ci` and installs. `just ci` is green.
