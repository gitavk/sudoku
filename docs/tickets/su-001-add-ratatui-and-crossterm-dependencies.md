# SU-001: Add Ratatui and Crossterm dependencies

**Milestone:** Project setup  
**Depends on:** [SU-000](./su-000-add-github-actions-ci.md)  
**Spec:** [ADR 0001](../decisions/0001-tui-stack-ratatui-crossterm.md)  
**Rust concepts:** `Cargo.toml`, crates, versions.

## Goal

Add the UI and terminal backend crates selected in ADR 0001.

## Done when

`cargo check` resolves the dependencies and succeeds.
