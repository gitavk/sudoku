# SU-025: Add three-use hints

**Slice:** I. Game info  
**Depends on:** [SU-024](./su-024-new-random-game-each-run.md)  
**Spec:** [features.md §5](../features.md)  
**Rust concepts:** Pattern matching with guards, small pure functions.

## Goal

Each game starts with 3 hints. `H` fills the selected cell from the solution, marks it, and locks it. No hint is spent on a given or an already correct cell. A wrong digit is overwritten. With 0 left, show a short message. Show the counter.

## You see

Press `H`: the cell fills, the counter drops.

## Done when

Unit tests for each rule: spends one, none on givens, none at 0, overwrites a wrong value. `just ci` is green.
