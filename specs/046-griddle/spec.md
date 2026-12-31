# Specification: Griddle Work Station

**Slug:** `046-griddle`

## Goal
Establish the griddle as the exchange station that turns a carried
`Patty` into a `CookedPatty`: a worker carrying a `Patty` exchanges
it at the griddle for a `CookedPatty`. This closes the patty leg of
the hamburger recipe (`CookedPatty` + `SlicedTomato` + `Bun`, spec
044) deferred from spec 045. Pickup from the ingredient spawner /
cooler is out of scope — as in spec 044/045, `Carrying` a `Patty`
is set up directly in tests.

## Behavior
- WHEN the game enters `Gameplay` THE SYSTEM SHALL spawn one griddle
  at (560, 200), 64x64, rendered as a placeholder rectangle,
  carrying `Griddle` and `WorkStation { side: South }` — mirroring
  the cutting board / cooler spawn in `src/main.rs` /
  `tests/harness.rs`. The griddle is a distinct entity from the
  cutting board, cooler, and plate. Its front spot is (560, 136)
  via `station_front_spot`. (At (640, 200) the front spot mapped to
  nav grid cell x = 20, outside the grid, and workers could never
  be routed to it.)
- WHEN a worker carries a `Patty`, is not `is_busy`, and has no
  other task THE SYSTEM SHALL assign the `Cooking` task: set
  `is_busy = true`, `Movement.target` to the griddle's front spot,
  and insert `Cooking { griddle, ingredient }`. At most one worker
  is assigned per griddle per pass. THE SYSTEM SHALL exchange when
  the worker is in front of the griddle (`is_in_front`): despawn
  the carried `Patty` entity and spawn a new `CookedPatty`
  `Ingredient` entity at the worker's position with the standard
  ingredient mesh, color, and top layer, replace `Carrying` to
  reference the new ingredient, remove `Cooking`, set `is_busy` to
  false, and retarget `home`.
- WHEN a worker carries any other kind (`Tomato`, `Cheese`, `Bun`,
  ...) THE SYSTEM SHALL make no `Cooking` assignment and perform no
  exchange.
- `Cooking` gates idle / delivery / cleaning / take-out / serving /
  cooler-pull / cutting-exchange / plate-place assignment the same
  way the other task components do, and `day_close_workers_system`
  clears it like the others.

## Edge Cases & Errors
- Carrying a non-`Patty` in front of the griddle: no assignment, no
  exchange.
- Exchange when the carried ingredient entity is gone: cancel
  `Cooking`, `is_busy = false`, target `home`.
- A `CookedPatty` produced by exchange is placeable on the plate by
  the existing `Placing` task (spec 044).

## Out of Scope
- Ingredient pickup from the ingredient spawner or the cooler.
- Griddle graphics beyond the existing placeholder rectangle.
- Movable entities (later backlog item).

## Testability
All behaviors are automated through the headless harness
(`tests/harness.rs`: `MinimalPlugins` + fake `Window` +
`ManualDuration(1/60s)`, no wall-clock, no display), in a new
`tests/griddle.rs`:

1. **Exchange assignment** — a worker carrying a `Patty` away from
   the griddle: after one frame, `Cooking` is inserted, `is_busy`
   is true, `Movement.target` is (560, 136).
2. **Exchange execution** — a worker carrying a `Patty` in front
   of the griddle: after one frame, the `Patty` entity is despawned,
   the worker carries a new `CookedPatty` `Ingredient` entity at the
   worker's position, `Cooking` is removed, `is_busy` is false,
   target is `home`.
3. **Non-patty** — a worker carrying `Cheese` in front of the
   griddle: no `Cooking`, no exchange, still carrying `Cheese`.
4. **Day close** — `day_close_workers_system` clears `Cooking`
   like the other task components.

## Decisions
1. **Exchange task mirrors `Cutting`**: `Cooking { griddle,
   ingredient }` in `src/worker/mod.rs`, assignment + execution in
   `src/griddle/systems.rs`, gated to `Gameplay` + `DayPhase::Open`,
   registered after the cutting-board exchange.
2. **Exchange is despawn + spawn**: the `Patty` entity is despawned
   and a new `CookedPatty` `Ingredient` spawns at the worker's
   position with the standard ingredient mesh, color, and top
   layer (mirrors `cutting_exchange_system`).
3. **Pickup is out of scope**: exchange only; workers carrying a
   `Patty` are set up directly, as in spec 044/045's tests.
4. **New `src/griddle/` module** (`Griddle`, `GriddlePlugin`, the
   exchange system), declared in `src/lib.rs` and `src/main.rs`,
   registered in the harness — mirroring `cutting_board` / `cooler`.
