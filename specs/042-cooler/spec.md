# Specification: Cooler Entity

**Slug:** `042-cooler`

## Goal
Implement a cooler entity that stores ingredient stock in bulk — initially
only patties, the one ingredient no other system spawns and that
hamburgers require. Workers standing in front of the cooler pull
ingredients out of it.

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL spawn one cooler
  entity at a fixed position (x = 384, y = 200) as a 64x64 placeholder
  rectangle, carrying `Position` + `Dimensions` and a `Cooler`
  component. The cooler joins the nav obstacle set (added to the
  `build_nav_grid` obstacle filter), like the cutting board.
- WHEN the cooler is spawned THE SYSTEM SHALL initialize its stock to
  one bulk entry: 50x `IngredientKind::Patty` (see blocking question 2).
- WHEN a worker is within 32px of the cooler's bottom edge THE SYSTEM
  SHALL treat that worker as "in front of" the cooler. "In front of" =
  distance from the worker position to the cooler's bottom-edge segment
  (the horizontal segment at `y - height/2`, spanning the cooler's
  width) is ≤ 32px. This matches the work-station backlog definition
  and the existing idle standing spot (32px below the bottom edge).
- WHEN a worker is in front of a cooler AND stock is available for at
  least one entry AND the worker is not busy (no `Delivery`, `Serving`,
  `Cleaning`, or `TakingOut` component, and `Worker.is_busy == false`)
  AND the worker has no active pull cooldown THE SYSTEM SHALL, in one
  frame:
  - decrement the stock of the first stocked entry by 1,
  - spawn one 32x32 `Ingredient` entity of that kind at the cooler's
    front standing spot `(x, y - height/2 - 32)`, with the standard
    ingredient mesh, color, and top layer (see blocking question 1),
  - insert a 6-second pull-cooldown timer on the worker; no further
    pull from that worker until it elapses.
- WHEN a worker is idle (no target, no task components) THE SYSTEM
  SHALL include the cooler's front spot as a candidate station in
  `worker_idle_system`, alongside register, cutting board, food
  spawner, and ingredient spawner (see blocking question 3).

## Edge Cases & Errors
- Stock entry at 0: that kind is never pulled; an entry is removed
  (or skipped) once drained. All stock empty: no pull ever fires.
- A worker at exactly 32px from the bottom edge is in front (the
  comparison is inclusive; the idle standing spot sits exactly there).
- Two workers in front of the same cooler each pull on their own
  cooldown schedule; both may pull in the same frame if both cooldowns
  are expired (stock decrements by 2 that frame).
- The pull system is gated to `LevelOne` + `DayPhase::Open`, like the
  spawners. No pulls during the day-summary interstitial.
- The day-reset (`reset_scene_system`) despawns coolers/workers, so
  cooldown state dies with the entities; the next day spawns a fresh
  cooler with full stock.
- Pulled ingredient entities accumulate with no cap — consumption is
  a future spec's job (out of scope here).

## Out of Scope
- Stock replenishment / restock timers.
- Workers carrying pulled ingredients (would extend `Delivery` /
  `worker_carry_sync_system`, which only syncs `Food`).
- Placing ingredients on cutting boards, griddles, or plates
  (spec 026 deferred placement; plate/griddle are later backlog items).
- The generalized work-station abstraction — "in front of" is defined
  locally here; the work-station backlog item generalizes it later.
- Cooler graphics beyond a placeholder rectangle; ingredient visuals
  reuse the existing kind colors/top layers.
- Multiple coolers, or stock categories beyond patties.

## Testability
All behaviors are automated through the headless harness
(`tests/harness.rs`: `MinimalPlugins` + fake `Window` +
`ManualDuration(1/60s)`, no wall-clock, no display):

1. **Spawn** — mirror the cooler into the harness `spawn_scene_system`;
   after `enter_level_one`, assert a `Cooler` entity exists at
   (384, 200), 64x64, with stock exactly `[(Patty, 50)]`. Fixed spawn,
   no RNG.
2. **Pull happy path** — spawn cooler + one worker directly at the
   front spot (helpers in the style of `tests/spawners.rs`); step one
   frame; assert stock is 49 and exactly one `Ingredient` entity exists
   at the front spot.
3. **Range** — worker at the front spot pulls; worker 64px below the
   bottom edge does not. Pure geometry, deterministic.
4. **Empty stock** — cooler with empty stock; step; no `Ingredient`
   spawns, no panic.
5. **Cooldown** — after one pull, step 5s: still one pull; step past
   6s total: a second pull fires (stock 48, two ingredients).
6. **Busy worker** — worker carrying a `Delivery` at the front spot:
   no pull, stock unchanged.
7. **Idle station** — cooler + one idle worker and nothing else:
   after the idle pass, that worker's `Movement.target` equals the
   cooler's front spot (farthest-station choice with one candidate is
   deterministic).

No behavior is untestable; rendering is a placeholder rectangle whose
presence/size is asserted, not pixels.

## Blocking Questions
1. **Where does a pulled ingredient go?**
   (a) *Recommended* — it spawns as a loose `Ingredient` entity at the
   cooler's front spot: minimal, fully testable, and gives the future
   griddle/plate specs something to consume.
   (b) The worker carries it — requires extending carry-sync to
   `Ingredient`s, but nothing consumes it yet, so it dangles.
   (c) The worker places it directly into the cutting board's
   `contents` — reaches into spec 026's explicitly deferred placement.
2. **Initial stock composition?**
   (a) *Recommended* — 50x `Patty` only: the backlog parenthetical
   names patties, and cheese/bun already come from the ingredient
   spawner; the cooler exists for the ingredient nothing else spawns.
   (b) Patty + Cheese + Bun, 50 each — every ingredient of the
   hamburger recipe (`recipe/mod.rs`: Patty + Cheese + Bun).
3. **Do workers route to the cooler on their own?**
   (a) *Recommended* — the cooler's front spot joins the idle station
   rotation, so workers autonomously visit and pulls actually fire in
   the game.
   (b) "In front of" stays a bare precondition — workers only pull if
   something else already put them there (effectively never today).