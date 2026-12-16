# SU-045a: Add help overlay

**Milestone:** Polish and release  
**Depends on:** [SU-030](./su-030-add-game-timer-and-pause.md), [SU-031](./su-031-add-main-menu-and-screen-states.md), [SU-045](./su-045-add-accessible-colors.md)  
**Spec:** [milestones.md M7](../milestones.md)  
**Rust concepts:** Overlays, the `Clear` widget.

## Goal

Open a help overlay on `?` that lists the key bindings; any key closes it.

## Done when

Render test checks the help content in the menu and during play.
