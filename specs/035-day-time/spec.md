# Specification: Day-Time System

## Goal
Track a 300-second day with a HUD clock, and pause the restaurant at day
end so workers and patrons wind down before the next day begins.

## Behavior
- WHEN the level starts THE SYSTEM SHALL hold a `DayClock` resource
  (`day: u32`, starting 1; `elapsed: f32`, starting 0.0; `DAY_LENGTH =
  300.0`) and a `DayPhase` resource starting `Open`.
- WHEN the level is `Open` THE SYSTEM SHALL advance `elapsed` by
  `time.delta_secs()` each frame; when `elapsed >= DAY_LENGTH` THE SYSTEM
  SHALL set phase `Closing`, freeze `elapsed` at `DAY_LENGTH`, and send
  every patron and busy worker home/offscreen (see below).
- WHEN `DayPhase` is `Closing` THE SYSTEM SHALL NOT tick `elapsed` and
  SHALL NOT spawn new patrons (`patron_spawning_system` gated on `Open`
  only, same for `hunger_gain_system`).
- WHEN `DayPhase` is `Closing` and every patron has left/despawned AND
  every worker is at home (`is_busy` false, no `Movement.target`) THE
  SYSTEM SHALL increment `day`, reset `elapsed` to 0.0, set phase `Open`,
  reset `PatronSpawnerTimer`, and clear `TrashLevel` to 0.
- WHEN the HUD clock renders THE SYSTEM SHALL show `Day N — HH:MM` in
  the top-right, mapping 300s to 08:00–20:00 (9:00 a.m. → 8:00 p.m.).
- WHEN a patron is closing THE SYSTEM SHALL set state `Leaving` and
  target `half_width + 100.0` (same as `patron_leaving_system`), clearing
  queue membership and any `Seated`/`DiningTimer`/`QueuePosition`/
  `FoodRequest`/`OrderTimer`; a `Dining` patron who is seated also
  spawns the `Mess` roll as today (mess/carry split preserved).
- WHEN a worker is closing THE SYSTEM SHALL remove `Delivery`/`Serving`/
  `Cleaning`/`TakingOut`, clear `is_busy` on home arrival, and target
  `worker.home` (existing return-home pattern).

## Edge Cases & Errors
- Closing with no patrons/workers: next frame increments the day.
- `elapsed` exactly 300.0: closes (threshold is `>=`).
- A worker mid-`TakingOut` (offscreen wait): `TakingOut` removed, target
  `home`; the take-out timer is discarded.
- `PatronSpawnerTimer` reset so the next day does not spawn immediately
  on the first frame after reopening.
- HUD clock only updates the text when the formatted string changes.

## Out of Scope
- Wage payment (biweekly), rent (monthly), satisfaction — separate specs.
- Night phase / lighting, patron spawning rate by time of day.
- Changing `DAY_LENGTH` at runtime (constant, not a resource field).

## Testability
Headless harness (`tests/harness.rs`, `ManualDuration(1/60s)`), no window:
- `test_clock_ticks_and_closes`: insert `DayClock{day:1, elapsed:299.0}`,
  step `day_clock_system` once; assert `phase == Closing`, `elapsed == 300.0`.
- `test_close_sends_everyone_home`: spawn a `Queuing` patron and a
  `Delivery`-holding worker, run `day_close_system`; assert patron is
  `Leaving` with offscreen target, worker has no `Delivery` and targets
  home.
- `test_next_day_starts_when_empty`: phase `Closing`, no patrons, worker
  at home with `is_busy` false; step `day_clock_system`; assert
  `day == 2`, `elapsed == 0.0`, phase `Open`, `TrashLevel == 0`.
- `test_clock_format`: `format_clock(1, 0.0) == "Day 1 — 08:00"`,
  `format_clock(1, 300.0) == "Day 1 — 20:00"`, midpoint `14:00`.
- `test_spawning_gated_when_closing`: with phase `Closing`, a due
  `PatronSpawnerTimer` does not spawn a patron.

## Decisions (answered 2026-12-24)
1. Day length: 300 seconds.
2. Day end: pause — patrons walk off, workers go home; next day starts
   when everyone is gone.
3. Display: HUD clock top-right, `Day N — HH:MM` over 08:00–20:00.
