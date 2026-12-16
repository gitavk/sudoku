# SU-045: Add accessible colors

**Milestone:** Polish and release  
**Depends on:** [SU-026](./su-026-highlight-matching-digits-and-conflicts.md), [SU-031](./su-031-add-main-menu-and-screen-states.md)  
**Spec:** [milestones.md M7](../milestones.md)  
**Rust concepts:** `Style`, `Modifier`, ANSI colors.

## Goal

Use ANSI colors plus bold or reverse so styles stay legible on light and dark terminals, and never rely on color alone (conflicts also use a modifier).

## Done when

Render test checks the non-color modifiers on conflicts and the cursor; manual check on a light and a dark terminal.
