# Specification: Cooler Entity

**Slug:** `042-cooler`

## Goal
Implement a cooler entity that stores ingredient stock in bulk — 50 of
each starting ingredient (Patty, Bun, Tomato, Cheese) so workers
standing in front of it can pull what hamburgers require and carry
ingredients out.

## Behavior
- WHEN the game enters `Gameplay` THE SYSTEM SHALL spawn one cooler
  entity at a fixed position (x = 384, y = 200) as a 64x64 placeholder
  rectangle, carrying `Position` + `Dimensions` and a `Cooler`
  component. The cooler joins the nav obstacle set (added to the
  `build_nav_grid` obstacle filter), like the cutting board.
- WHEN the cooler is spawned THE SYSTEM SHALL initialize its stock to
  50 of each: `Patty`, `Bun`, `Tomato`, and `Cheese` (in that order).
- WHEN a worker is within 32px of the cooler's bottom edge THE SYSTEM
  SHALL treat that worker as "in front of" the cooler: distance from
  the worker position to the cooler's bottom-edge segment (horizontal
  segment at `y - height/2`, spanning the cooler's width) is ≤ 32px.
  This matches the work-station backlog definition and the existing
  idle standing spot (32px below the bottom edge).
- WHEN a worker is in front of a cooler AND stock is available for at
  least one entry AND the worker is not busy (no `Delivery`, `Serving`,
  `Cleaning`, `TakingOut`, or `Carrying` component, and
  `Worker.is_busy == false`) THE SYSTEM SHALL, in one frame:
  - decrement the stock of the first stocked entry by 1,
  - spawn one 32x32 `Ingredient` entity of that kind at the worker's
    position, with the standard ingredient mesh, color, and top layer,
  - attach `Carrying { ingredient: Entity }` to the worker.
- WHEN a worker carries an ingredient (`Carrying`) THE SYSTEM SHALL
  keep the ingredient's `Position`/`Transform` synced to the worker's
  position every frame, exactly like carried food in `Delivery`, and
  the worker SHALL be ineligible for further pulls and for idle station
  assignment while carrying.
- WHEN a worker is idle (no target, no task components) THE SYSTEM
  SHALL include the cooler's front spot as a candidate station in
  `worker_idle_system`, alongside register, cutting board, food
  spawner, and ingredient spawner.
- WHEN the day advances THE SYSTEM SHALL reset the cooler's stock to
  its initial state (50 of each starting ingredient), matching the
  end-of-day scene-reset
  pattern (queues cleared, food/mess/ingredients despawned, workers
  closed).

## Edge Cases & Errors
- Stock entry at 0: that kind is never pulled. All stock empty: no
  pull fires until the day reset restores it.
- A worker at exactly 32px from the bottom edge is in front (the
  comparison is inclusive; the idle standing spot sits exactly there).
- Two workers in front of the same cooler: each pulls once (the
  `Carrying` gate is per-worker), stock decrements by 2 that frame.
- The pull system is gated to `Gameplay` + `DayPhase::Open`, like the
  spawners; no pulls during the day-summary interstitial.
- The carried ingredient dangles by design: nothing consumes
  `Carrying` in this spec. The griddle/plate backlog items resolve it.
  At day close, workers are despawned (existing worker-close path,
  extended to treat `Carrying` like the other task components) and
  `reset_scene_system` despawns `Ingredient` entities, so no dangling
  entity references survive the day boundary.
- Pulled ingredients accumulate during a day with no cap — consumption
  is a future spec's job.

## Out of Scope
- Continuous restock timers (only the day-boundary reset above).
- Consuming the carried ingredient: cutting-board placement (spec 026
  deferred it), griddle, or plate behavior — later backlog items.
- The generalized work-station abstraction — "in front of" is defined
  locally here; the work-station backlog item generalizes it later.
- Cooler graphics beyond a placeholder rectangle; ingredient visuals
  reuse the existing kind colors/top layers.
- Multiple coolers, or stock categories beyond patties.

## Testability
All behaviors are automated through the headless harness
(`tests/harness.rs`: `MinimalPlugins` + fake `Window` +
`ManualDuration(1/60s)`, no wall-clock, no display), in a new
`tests/cooler.rs`:

1. **Spawn** — cooler mirrored into the harness `spawn_scene_system`;
   after `enter_level_one`, assert a `Cooler` entity at (384, 200),
   64x64, stock exactly `[(Patty, 50), (Bun, 50), (Tomato, 50),
   (Cheese, 50)]`. Fixed spawn, no RNG.
2. **Pull happy path** — cooler + one worker spawned directly at the
   front spot (helpers in the style of `tests/spawners.rs`); step one
   frame; stock is 49, exactly one `Ingredient` entity exists at the
   worker's position, and the worker has `Carrying` referencing it.
3. **Range** — worker at the front spot pulls; worker 64px below the
   bottom edge does not. Pure geometry, deterministic.
4. **Empty stock** — cooler with empty stock; step; no `Ingredient`
   spawns, no panic.
5. **Carry gate** — after one pull, step 10s: stock stays 49, exactly
   one ingredient, worker still `Carrying` (no second pull).
6. **Busy workers** — workers holding `Delivery` or `Carrying` at the
   front spot: no pull, stock unchanged.
7. **Carry sync** — after a pull, move the worker; the ingredient's
   `Position`/`Transform` match the worker's after the next frame.
8. **Idle station** — cooler + one idle worker and nothing else: after
   the idle pass, the worker's `Movement.target` equals the cooler's
   front spot (farthest-station choice with one candidate is
   deterministic).
9. **Day reset** — after a day advance (day-time harness pattern from
   `tests/day_time.rs`), stock is back to `[(Patty, 50), (Bun, 50),
   (Tomato, 50), (Cheese, 50)]`.

No behavior is untestable; the cooler renders as a placeholder
rectangle whose presence/size is asserted, not pixels.

## Decisions (answered 2026-12-28)
1. **Pulled ingredient is carried by the worker** (`Carrying { ingredient }`
   on the worker, position synced like `Delivery.carried` food), chosen
   over a loose entity at the cooler's front and over direct cutting-board
   placement. The carry dangles until the griddle/plate specs land —
   accepted deliberately.
2. **Initial stock: 50 of each starting ingredient** (`Patty`, `Bun`,
   `Tomato`, `Cheese`), matching `purchase::default_quantities()`.
   Hamburger fulfillment starts with `PullBun` (spec 052), so Bun and
   Tomato must be pullable from the cooler, not just Patty.
3. **The cooler's front spot joins the idle station rotation**, so workers
   autonomously visit and pulls fire in-game.
4. **Pacing (derived):** the `Carrying` gate replaces the earlier
   cooldown-timer proposal — a worker pulls at most one ingredient at a
   time, so no timer is needed. Stock drains by at most one per worker
   per day; the day-boundary stock reset (added with decision 1's review
   of `reset_scene_system`) keeps the cooler functional long-term.