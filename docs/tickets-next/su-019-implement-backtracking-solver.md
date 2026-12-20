# SU-019: Implement the backtracking solver

**Slice:** H. Real puzzles  
**Depends on:** [SU-018](./su-018-show-covered-digit-bar.md)  
**Spec:** [architecture.md Generation](../architecture.md)  
**Rust concepts:** Recursion, `&mut Board` vs clone, `Option`.

## Goal

Add `game/solver.rs` with `solve(&Board) -> Option<Board>`. Add a temporary `S` key that fills in the solution so you can see it work. SU-024 removes the key.

## You see

Press `S` and the solution appears.

## Done when

Tests: solves the hardcoded puzzle to its stored solution; returns `None` for an unsolvable board. `just ci` is green.
