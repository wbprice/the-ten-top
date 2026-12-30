# Specification: Cutting Board Work Station

**Slug:** `045-cutting-board`

## Goal
Establish the cutting board as the exchange station that turns a
carried `Tomato` into a `SlicedTomato`: a worker carrying a `Tomato`
exchanges it at the board for a `SlicedTomato`. This closes the
tomato leg of the hamburger recipe (`CookedPatty` + `SlicedTomato`
+ `Bun`, spec 044); the patty leg stays deferred to the griddle
(046). Pickup from the ingredient spawner is out of scope — as in
spec 044, `Carrying` a `Tomato` is set up directly in tests.

## Behavior
- WHEN the game enters `Gameplay` THE SYSTEM SHALL keep the
  existing cutting board spawn (256, 200), 64x64, rendered as a
  placeholder rectangle, carrying `CuttingBoard` and
  `WorkStation { side: South }` — no new spawn, no position or
  size change.
- WHEN a worker carries a `Tomato`, is not `is_busy`, and has no
  other task THE SYSTEM SHALL assign the `Cutting` task:
  set `is_busy = true`, `Movement.target` to the board's front
  spot (256, 136 via `station_front_spot`, South), and insert
  `Cutting { board, ingredient }`. At most one worker is assigned
  per board per pass. THE SYSTEM SHALL exchange when the worker
  is in front of the board (`is_in_front`): despawn the carried
  `Tomato` entity and spawn a new `SlicedTomato` `Ingredient`
  entity at the worker's position with the standard ingredient
  mesh, color, and top layer, replace `Carrying` to reference
  the new ingredient, remove `Cutting`, set `is_busy` to false,
  and retarget `home`.
- WHEN a worker carries any other kind (`Cheese`, `Bun`,
  `Patty`, ...) THE SYSTEM SHALL make no `Cutting` assignment
  and perform no exchange.
- `Cutting` gates idle / delivery / cleaning / take-out /
  serving / cooler-pull / plate-place assignment the same way
  the other task components do, and `day_close_workers_system`
  clears it like the others.

## Edge Cases & Errors
- Carrying a non-`Tomato` in front of the board: no assignment,
  no exchange.
- Exchange when the carried ingredient entity is gone: cancel
  `Cutting`, `is_busy = false`, target `home`.
- `CuttingBoard.contents` / `capacity` remain unused (the board
  holds nothing; exchange is per carried ingredient, not
  board capacity). The component stays as-is.
- A `SlicedTomato` produced by exchange is placeable on the
  plate by the existing `Placing` task (spec 044).

## Out of Scope
- Griddle exchange (`Patty` → `CookedPatty`, spec 046).
- Cutting board graphics beyond the existing placeholder
  rectangle.
- Picking up ingredients from the ingredient spawner (workers
  carrying a `Tomato` are set up directly, as in spec 044's
  processed-kind tests).

## Testability
All behaviors are automated through the headless harness
(`tests/harness.rs`: `MinimalPlugins` + fake `Window` +
`ManualDuration(1/60s)`, no wall-clock, no display), in a new
`tests/cutting_board.rs`:

1. **Exchange assignment** — a worker carrying a `Tomato` away
   from the board: after one frame, `Cutting` is inserted,
   `is_busy` is true, `Movement.target` is (256, 136).
2. **Exchange execution** — a worker carrying a `Tomato` in
   front of the board: after one frame, the `Tomato` entity is
   despawned, the worker carries a new `SlicedTomato`
   `Ingredient` entity at the worker's position, `Cutting` is
   removed, `is_busy` is false, target is `home`.
3. **Non-tomato** — a worker carrying `Cheese` in front of the
   board: no `Cutting`, no exchange, still carrying `Cheese`.
4. **Day close** — `day_close_workers_system` clears `Cutting`
   like the other task components.

## Decisions (answered 2026-12-29)
1. **Exchange task mirrors `Placing`**: `Cutting { board,
   ingredient }` in `src/worker/mod.rs`, assignment + execution
   in `src/cutting_board/systems.rs`, gated to `Gameplay` +
   `DayPhase::Open`, registered after the cooler pull.
2. **Exchange is despawn + spawn**: the `Tomato` entity is
   despawned and a new `SlicedTomato` `Ingredient` spawns at
   the worker's position with the standard ingredient mesh,
   color, and top layer (mirrors `cooler_pull_system`).
3. **Pickup is out of scope**: exchange only; workers
   carrying a `Tomato` are set up directly, as in spec 044's
   processed-kind tests.
4. **`CuttingBoard.contents` stays unused**: exchange is a
   per-carried-ingredient swap, not board storage.
