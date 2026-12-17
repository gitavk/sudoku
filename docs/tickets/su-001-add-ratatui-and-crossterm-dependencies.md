# SU-001: Add Ratatui and Crossterm dependencies

**Milestone:** Project setup  
**Depends on:** [SU-000](./su-000-add-github-actions-ci.md)  
**Spec:** [ADR 0001](../decisions/0001-tui-stack-ratatui-crossterm.md)  
**Rust concepts:** `Cargo.toml`, crates, versions.

## Goal

Add the UI and terminal backend crates selected in ADR 0001.

## Done when

`cargo check` resolves the dependencies and succeeds.

<details>
<summary>Hint 1: How to approach it</summary>

- Dependencies live in the `[dependencies]` table of `Cargo.toml`. A crate is a Rust package that Cargo downloads for you.
- Cargo has a subcommand that adds a crate for you, and you can also edit the file by hand.
- Ask Cargo to compile the project without producing a binary. That is how you confirm the dependencies resolve.
- `ratatui` already depends on `crossterm`. Look at the dependency tree for duplicate versions of it.
- Done means that the check succeeds and `just ci` is green.
</details>

<details>
<summary>Hint 2: Solution</summary>

```sh
cargo add ratatui crossterm
cargo check
cargo tree -d | grep crossterm   # should show one crossterm version
just ci
```

If `cargo tree -d` shows two `crossterm` versions, change yours to the one `ratatui` uses. Commit `Cargo.lock`, because this is an application, not a library.
</details>
