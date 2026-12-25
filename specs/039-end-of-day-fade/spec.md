# Specification: End-of-Day Fade & Scene Reset

## Goal
At the end of the day the screen fades to black over 2 seconds, the scene
is reset behind the black screen, and the next day begins with a fade
back in over 2 seconds.

## Behavior
- WHEN the day reaches `DAY_LENGTH` (phase becomes `Closing`) THE SYSTEM
  SHALL fade a full-screen black overlay from alpha 0.0 to 1.0 over
  2.0 seconds, driven by `time.delta_secs()`. The overlay is a
  `FadeOverlay` component on a full-screen `Node` with a black
  `BackgroundColor`; alpha is its `Color::rgba(0.0, 0.0, 0.0, alpha)`.
  The overlay spawns once on `LevelOne` entry and is never despawned.
- WHEN `Closing` and every patron has left/despawned AND every worker
  is home (`is_busy` false, no `Movement.target`) THE SYSTEM SHALL
  reset the scene behind the black screen, increment `day`, reset
  `elapsed` to 0.0, and set phase `Open`. The reset SHALL:
  - despawn every `Food`, `Ingredient`, and `Mess` entity;
  - clear `RegisterQueue` and `WaitingQueue` membership;
  - reset `PatronSpawnerTimer`, `FoodSpawnerTimer`, and
    `IngredientSpawnerTimer` to their defaults;
  - clear `TrashLevel` to 0;
  - remove any `Path`/`Hatch` components (they rebuild on next movement);
  - keep stations (register, tables, spawners, cutting board, trash can)
    and workers in place; workers already home stay home.
  - run payday/rent as today, after the reset.
- WHEN the next day starts THE SYSTEM SHALL restart the scene (transient
  reset behind the black screen), display a "Day N" banner behind the
  black screen, then fade the overlay back from alpha 1.0 to 0.0 over
  2.0 seconds. The banner is a `DayBanner` text entity at `ZIndex(900)`
  (below the overlay's 999); it shows on the day advance and hides
  once the fade-in completes (overlay alpha reaches 0.0).
- `day_close_workers_system` SHALL assign a home target only while the
  worker is still travelling home; assigning every frame would undo
  the arrival `worker_delivery_system` performs (`target = None`,
  `is_busy = false`) and block the next-day transition. `worker_idle_system`
  runs only while `Open` so it cannot pull a worker off home.
- `worker_delivery_system` SHALL clear `target`/`is_busy` on home
  arrival regardless of `is_busy` (the close may already have freed
  the worker); a home target left set blocks the next-day gate.
- `worker_cleaning_system` and `worker_take_out_system` SHALL run
  only while `Open`: during `Closing` a worker would claim a mess
  (`is_busy = true`) or take out trash, never freeing the worker
  for the next-day gate.
- WHEN the overlay is at alpha 1.0 THE SYSTEM SHALL NOT fade further;
  WHEN it is at alpha 0.0 (during `Open`) THE SYSTEM SHALL NOT fade.

## Edge Cases & Errors
- `Closing` with no patrons/workers: the reset happens on the first
  `Closing` frame after the day expires, not before the fade completes.
- The reset must not clear `Money`, `DayClock.day` (increments), or the
  wage/rent ledgers.
- Fading is driven by `time.delta_secs()` only: no wall-clock, no RNG.
- Reset despawns `Food`/`Ingredient`/`Mess` but not their spawners;
  spawners refill on their next timer tick.
- The `FadeOverlay` entity must exist before the first `Closing` frame,
  so `setup_day_clock` (or a new `OnEnter` system) spawns it.

## Out of Scope
- Night lighting / ambient changes; fade tied to time of day.
- Full scene respawn (stations, workers, tables are kept).
- Changing `DAY_LENGTH` or the 300s → 08:00–20:00 mapping.
- Fade sound / music.

## Testability
Headless harness (`tests/harness.rs`, `ManualDuration(1/60s)`), no window:
- `test_fade_in_on_closing`: phase `Closing`, overlay at 0.0; step
  `fade_system` 120 times → alpha 1.0; step once more → still 1.0.
- `test_fade_out_on_next_day`: phase `Open` after reset, overlay at 1.0;
  step `fade_system` 120 times → alpha 0.0; step once more → still 0.0.
- `test_next_day_resets_scene`: phase `Closing`, no patrons, worker home;
  seed 1 `Food`, 1 `Ingredient`, 1 `Mess`, a non-empty queue, and
  `TrashLevel(90)`; step `day_clock_system`; assert `day == 2`,
  `elapsed == 0.0`, phase `Open`, counts of `Food`/`Ingredient`/`Mess`
  are 0, queue empty, `TrashLevel == 0`, timers reset, `Money` unchanged.
- `test_fade_does_not_start_while_open`: phase `Open`, overlay at 0.0;
  step `fade_system` 120 times → alpha still 0.0.

## Decisions (answered 2026-12-25)
1. Fade starts at `Closing` (day ends) — fade in while patrons/workers
   wind down; reset behind black when empty.
2. Reset scope: transient state only — despawn food, ingredients,
   messes, hatches; clear queues; reset timers, trash, clock.
   Stations and workers stay.
3. Fade duration: 2 seconds each way.
