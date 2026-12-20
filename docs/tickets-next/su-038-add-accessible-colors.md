# SU-038: Add colors that work on dark and light terminals

**Slice:** L. Polish  
**Depends on:** [SU-037](./su-037-add-dashboard-screen.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** Style constants, avoiding hard-coded backgrounds.

## Goal

Choose a palette that stays readable on dark and light terminals and keep it in one place.

## You see

The game reads well in both themes.

## Done when

Spot-check render tests for the main styles. Manual: two themes. `just ci` is green.
