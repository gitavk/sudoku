# 0003. Strict rules for AI agents

Status: Accepted
Date: 2026-12-16

## Context

This is a learning project: the point is that the owner writes and understands the code. AI agents are useful for explanations and review, but left unconstrained they write whole tickets, commit, push, and can weaken tests or lints to get a green build. Several AI tools may be used on this repo, each reading its own instruction file.

## Decision

- `AGENTS.md` is the single source of truth. `CLAUDE.md`, `GEMINI.md`, `.github/copilot-instructions.md` and `.cursor/rules/project.mdc` only point to it.
- Agents are guide only: they explain, plan and review. They write code only when the owner explicitly asks for that specific change in the current request.
- Agents stay inside the named ticket, run `just ci` before finishing, and do not weaken tests, lints or CI.
- Agents do not commit, push, merge or rewrite history unless asked. Changes reach `main` through a pull request with green CI.
- Protected files (CI, justfile, dependencies, accepted ADRs, acceptance criteria, the rules themselves) need the owner's approval first.
- Enforcement does not depend on an agent following text: git hooks in `.githooks/` and GitHub Actions run `just ci`, and `.claude/settings.json` denies risky git commands, asks before editing protected paths, and blocks finishing on a red build.

## Consequences

- Slower than letting an agent implement tickets, by design: the owner does the learning.
- One file to maintain for the rules; tool-specific files rarely change.
- Git hooks are opt-in per clone (`just hooks`). CI and branch protection are the backstop.
- Branch protection on `main` is a manual GitHub setting and is not stored in the repo.
- Other tools (Codex, Cursor, Copilot) get the rules as instructions and the shared git and CI checks, but not the Claude-specific permission prompts.
