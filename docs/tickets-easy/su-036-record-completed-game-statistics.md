# SU-036: Record completed game statistics

**Slice:** K. Persistence  
**Depends on:** [SU-035](./su-035-handle-corrupt-saves.md)  
**Spec:** [features.md §8](../features.md)  
**Rust concepts:** `HashMap`, aggregation, dates with `chrono`.

## Goal

Add `chrono`. On a win, record per difficulty: games started and won, total win time, and the best result with hints used and date.

## You see

Nothing yet. SU-037 shows it.

## Done when

Tests: counts, lowest time wins as best, average time. `just ci` is green.

## Solution

The date is a parameter of the recording function, so tests do not depend on today's date.

1. Add the crate (the `serde` feature lets `NaiveDate` go into the save file):

   ```sh
   cargo add chrono --features serde
   ```

2. In `src/game/mod.rs`, update: `Difficulty` becomes usable as a map key. Add `Hash` to its derive list.

3. Create `src/game/stats.rs` and add `pub mod stats;` to `src/game/mod.rs`:

   ```rust
   use std::{collections::HashMap, time::Duration};

   use chrono::NaiveDate;
   use serde::{Deserialize, Serialize};

   use super::Difficulty;

   #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
   pub struct BestResult {
       pub time: Duration,
       pub hints_used: u8,
       pub date: NaiveDate,
   }

   // `Default` gives zero counts and no best: the state of a level nobody played
   #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
   pub struct LevelStats {
       pub started: u32,
       pub won: u32,
       pub total_time: Duration,
       pub best: Option<BestResult>,
   }

   impl LevelStats {
       // None before the first win (checked_div returns None when `won` is 0)
       pub fn average_time(&self) -> Option<Duration> {
           self.total_time.checked_div(self.won)
       }
   }

   #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
   pub struct Stats {
       levels: HashMap<Difficulty, LevelStats>,
   }

   impl Stats {
       pub fn level(&self, difficulty: Difficulty) -> Option<&LevelStats> {
           self.levels.get(&difficulty)
       }

       pub fn record_start(&mut self, difficulty: Difficulty) {
           // `entry().or_default()`: get the level's stats, creating empty ones if missing
           self.levels.entry(difficulty).or_default().started += 1;
       }

       pub fn record_win(&mut self, difficulty: Difficulty, time: Duration, hints_used: u8, date: NaiveDate) {
           let level = self.levels.entry(difficulty).or_default();
           level.won += 1;
           level.total_time += time;
           // the first win is always the best; later ones must be faster
           if level.best.as_ref().is_none_or(|best| time < best.time) {
               level.best = Some(BestResult { time, hints_used, date });
           }
       }
   }

   #[cfg(test)]
   mod tests {
       use super::*;

       fn day(d: u32) -> NaiveDate {
           NaiveDate::from_ymd_opt(2026, 1, d).unwrap()
       }

       #[test]
       fn counts_starts_and_wins_per_level() {
           let mut stats = Stats::default();
           stats.record_start(Difficulty::Easy);
           stats.record_start(Difficulty::Easy);
           stats.record_start(Difficulty::Hard);
           stats.record_win(Difficulty::Easy, Duration::from_secs(100), 0, day(1));
           let easy = stats.level(Difficulty::Easy).unwrap();
           assert_eq!((easy.started, easy.won), (2, 1));
           assert_eq!(stats.level(Difficulty::Hard).unwrap().won, 0);
           assert!(stats.level(Difficulty::Normal).is_none());
       }

       #[test]
       fn lowest_time_is_the_best() {
           let mut stats = Stats::default();
           stats.record_win(Difficulty::Easy, Duration::from_secs(300), 2, day(1));
           stats.record_win(Difficulty::Easy, Duration::from_secs(200), 1, day(2));
           stats.record_win(Difficulty::Easy, Duration::from_secs(250), 0, day(3));
           let best = stats.level(Difficulty::Easy).unwrap().best.clone().unwrap();
           assert_eq!(best, BestResult { time: Duration::from_secs(200), hints_used: 1, date: day(2) });
       }

       #[test]
       fn average_time_of_wins() {
           let mut stats = Stats::default();
           assert_eq!(LevelStats::default().average_time(), None);
           stats.record_win(Difficulty::Easy, Duration::from_secs(100), 0, day(1));
           stats.record_win(Difficulty::Easy, Duration::from_secs(200), 0, day(2));
           let easy = stats.level(Difficulty::Easy).unwrap();
           assert_eq!(easy.average_time(), Some(Duration::from_secs(150)));
       }
   }
   ```

4. In `src/game/save.rs`, update `SaveData`: the new field is `#[serde(default)]`, so save files written before this ticket still load.

   ```rust
   use super::stats::Stats;

   // SaveData: add the field
   #[serde(default)]
   pub stats: Stats,

   // Default impl: add `stats: Stats::default()`
   ```

   In the older tests build data with `SaveData { game: ..., ..SaveData::default() }`.

5. In `src/app.rs`, update: record starts and wins.

   ```rust
   // update_picker, Select arm: before building the Play
   let game = generate(Difficulty::ALL[selected], &mut rand::rng());
   self.data.stats.record_start(game.difficulty);
   self.persist();

   // Playing arm, win branch (replaces the SU-034 version)
   if play.game.is_complete() {
       let results = Results::from_play(play, now);
       self.data.stats.record_win(
           results.difficulty,
           results.time,
           results.hints_used,
           chrono::Local::now().date_naive(), // the only wall-clock read in the game logic
       );
       self.data.game = None;
       self.persist();
       Screen::Results(results)
   }
   ```

   Extend the win test from SU-030: after the win `app.data.stats.level(Difficulty::Easy).unwrap().won == 1`.

6. Check: `just test stats`, then `just ci`. Nothing visible yet; the numbers appear in SU-037.
