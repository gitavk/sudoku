# Documentation

| Document | Purpose |
|----------|---------|
| [features.md](features.md) | Feature specification with acceptance criteria |
| [architecture.md](architecture.md) | Crates, modules, data model, event loop, storage, testing |
| [milestones.md](milestones.md) | Roadmap M0-M7 with task checklists and the Rust concepts each one teaches |
| [tickets/](tickets/README.md) | Small, ordered implementation tickets with completion checks |
| [learning-notes.md](learning-notes.md) | Personal notes on what was learned in each milestone |
| [decisions/](decisions/README.md) | Architecture decision records (ADRs) |
| [AGENTS.md](../AGENTS.md) | Mandatory rules for AI agents (guide only, ticket scope, quality gates, git) |

Day-to-day commands live in the [justfile](../justfile). Run `just` to list them.

## How to use these docs

1. Pick the next unchecked milestone in `milestones.md`.
2. Read the matching sections in `features.md` and `architecture.md`.
3. Implement, with tests. Tick the checklist items.
4. Write a few lines in `learning-notes.md`.
5. If you change a design choice, add or update an ADR in `decisions/`.
