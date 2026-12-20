# SU-013: Find board conflicts

**Slice:** F. The game knows the rules  
**Depends on:** [SU-012](./su-012-enter-and-clear-digits.md)  
**Spec:** [features.md §3](../features.md)  
**Rust concepts:** `HashSet`, iterators.

## Goal

Add `conflicts(&Board) -> HashSet<(usize, usize)>`: cells that repeat a digit in a row, column or box.

## You see

Nothing yet. SU-014 uses it.

## Done when

Tests: duplicate in a row, a column, a box, and a clean board. `just ci` is green.
