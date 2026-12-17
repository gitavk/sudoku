# Sudoku TUI

Terminal Sudoku in Rust, built as a learning project. Edition 2024. Stack: ratatui + crossterm, JSON storage via serde.

This file is the single source of truth for every AI tool (Claude Code, Codex, Cursor, Copilot, Gemini, Aider, others). Tool-specific files only point here.

## Commands

Tasks run through [just](https://github.com/casey/just); see `justfile`.

```sh
just run      # cargo run
just test     # cargo test (filter: just test solver)
just check    # cargo clippy
just fmt      # cargo fmt
just ci       # fmt --check, clippy -D warnings, tests: must be green before a task is done
just hooks    # enable the git hooks in .githooks/ (once per clone)
just clean    # cargo clean
```

## Where to look

- `README.md`: overview, features, keys
- `docs/features.md`: behavior and acceptance criteria
- `docs/architecture.md`: planned modules, data model, event loop
- `docs/milestones.md`: roadmap M0-M7 with checklists
- `docs/tickets/`: ordered implementation tickets (SU-xxx)
- `docs/decisions/`: ADRs

## Conventions

- Work ticket by ticket, milestone by milestone. Tick checklist items in `docs/milestones.md` and update the status table in `README.md` when a milestone is done.
- `src/game/` holds pure rules and must not import ratatui, crossterm or do file I/O.
- Add tests with each feature. Use a seeded RNG in generator tests.
- This is a learning repo: explain Rust concepts briefly when introducing them, and prefer plain code over clever abstractions.
- Record significant design changes as a new ADR.

## AI agent rules (strict)

These rules are mandatory for any AI agent. They override default behavior. If a rule blocks a request, say so and ask; do not work around it. See [ADR 0003](docs/decisions/0003-ai-agent-rules.md) for the reasoning.

### 1. Role: guide only

The owner writes the code. The agent explains, plans, reviews and answers questions.

- Default output is an explanation, a hint, a short snippet in chat, or review comments.
- Never create or edit files under `src/`, nor `Cargo.toml`, `Cargo.lock`, `justfile`, `.github/` or `.githooks/`. No request lifts this, including "implement SU-012 for me". Do not run commands that change them either (`cargo add`, `cargo remove`, `cargo fmt`, `just fmt`).
- If asked to implement, answer: "Not possible by project rule (AGENTS.md rule 1)." Then offer a hint, a short snippet in chat, or a review of the owner's code.
- Only the owner can lift this rule, by editing this file themselves.
- When asked to review, read the code and the ticket, run `just ci`, and report findings. Do not fix them.

### 2. Ticket scope

- Work only on the ticket the owner names (`docs/tickets/su-*.md`), and in ID order unless a ticket's dependency says otherwise.
- Stay inside the ticket: no drive-by refactors, renames, formatting sweeps, new abstractions or "while I'm here" fixes. Mention them instead.
- Add a crate only in the ticket that first needs it.
- If the ticket is unclear, contradicts `docs/features.md` or `docs/architecture.md`, or looks wrong, ask before acting.
- Update the ticket status table in `docs/tickets/README.md` only when the owner asks for it.

### 3. Quality gates

- Run `just ci` before saying a task is done, and report the real result. Never claim "tests pass" or "done" without running it. If it cannot run, say so.
- Every behavior change comes with a test. Generator tests use a seeded RNG.
- Do not make the build green by weakening it. Forbidden: `#[allow(...)]`, `#[ignore]`, deleting or loosening tests, removing lints or `-D warnings`, editing CI to skip steps, and `unwrap()`/`expect()`/`panic!` in non-test code outside `main`-level setup.
- Do not add `unsafe` code, or new dependencies outside the ticket that needs them.
- Keep the `src/game/` boundary: no ratatui, crossterm or file I/O there.

### 4. Git and review

- Never run `git commit`, `git push`, `git merge`, `git rebase`, `git tag`, `git reset --hard`, `git checkout -- .`, `git clean`, or create, merge or close PRs and issues, unless the owner asks for exactly that in the current request.
- Never force-push, never bypass hooks (`--no-verify`, `--no-gpg-sign`), never commit to `main` directly.
- Changes reach `main` only through a branch and a pull request with green CI.
- Instead of committing, summarize the change: files touched, what and why, `just ci` result.
- Do not commit secrets, `.env` files or build output (`target/` is ignored).

### 5. Protected files: ask first

Ask the owner, and name the file, before changing any of these, even when the task seems to need it:

- Accepted ADRs in `docs/decisions/`. Do not edit history; propose a new ADR that supersedes it.
- Acceptance criteria in `docs/features.md`
- The rules themselves: `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.cursor/`, `.claude/`

### 6. Enforcement

These rules are backed by checks, so do not rely on memory alone:

- `just hooks` enables `.githooks/pre-commit` and `.githooks/pre-push`, which run `just ci`.
- GitHub Actions runs `just ci` on every push and pull request.
- `.claude/settings.json` denies risky git commands and edits to `src/`, the Cargo files, `justfile`, `.github/` and `.githooks/`, and asks before editing the other protected paths in Claude Code.
- Manual GitHub setting for the owner: protect `main` (require pull request, require the `ci` check, block force pushes).
