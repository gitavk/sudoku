# SU-002: Create game and UI module skeletons

**Milestone:** Project setup  
**Depends on:** [SU-001](./su-001-add-ratatui-and-crossterm-dependencies.md)  
**Spec:** [architecture.md Module layout](../architecture.md)  
**Rust concepts:** Modules, `mod`, `pub`.

## Goal

Create `src/game/` and `src/ui/` modules and declare them from the crate root.

## Done when

`cargo check` succeeds with both modules present.

<details>
<summary>Hint 1: How to approach it</summary>

- Rust modules organize code into files and directories. Check `docs/architecture.md` for the planned module layout.
- Create a `game` module and a `ui` module under `src/`.
- Declare both modules from the crate root with `mod`.
- Run `cargo check` to confirm Rust finds and compiles the modules.
</details>
<details>
<summary>Hint 2: Example — creating custom modules</summary>

For example, to create a `mymodule` module, add `src/mymodule/mod.rs`
and declare it in the crate root `src/main.rs`:

```rust
mod mymodule;
```

The `ui` and `game` module follow the same pattern.
</details>
<details>
<summary>Hint 3: Solution</summary>

Create empty files `src/game/mod.rs` and `src/ui/mod.rs`. In `src/main.rs`, declare:
```rust
mod game;
mod ui;
```

Then run:

```sh
cargo check
just ci
```
</details>
