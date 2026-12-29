# Specification: Cutting Board Work Station

**Slug:** `045-cutting-board`

## Goal
Establish the cutting board as the exchange station that turns a
carried `Tomato` into a `SlicedTomato`: a worker picks up a spawned
ingredient from the ingredient spawner, carries it to the board,
and exchanges it in place. This closes the tomato leg of the
hamburger recipe (`CookedPatty` + `SlicedTomato` + `Bun`, spec 044);
the patty leg stays deferred to the griddle (046).

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL keep the
  existing cutting board spawn (256, 200), 64x64, rendered as a
  placeholder rectangle, carrying `CuttingBoard` and
  `WorkStation { side: South }` — no new spawn, no position or
  size change.
- WHEN a worker is in front of the ingredient spawner (128, 200,
  `is_in_front`, South), an `Ingredient` entity sits on the
  spawner, and the worker is not busy, has no other task
  (`Delivery` / `Serving` / `Cleaning` / `TakingOut` / `Placing`
  / `Cutting`), and is not already `Carrying` THE SYSTEM SHALL
  pick it up: attach `Carrying { ingredient }` to the worker and
  move the ingredient to the worker's position (carry sync keeps
  it glued thereafter, as in spec 042). Pickup is gated to
  `LevelOne` + `DayPhase::Open`, and fires at most once per
  worker per pass (the `Carrying` gate, as in `cooler_pull_system`).
  Which kinds are pickable is Decision 1 (blocking question).
- WHEN a worker carries a `Tomato`, is not `is_busy`, and has no
  other task THE SYSTEM SHALL assign the `Cutting` task:
  set `is_busy = true`, `Movement.target` to the board's front
  spot (256, 136 via `station_front_spot`, South), and insert
  `Cutting { board, ingredient }`. At most one worker is assigned
  per board per pass. THE SYSTEM SHALL exchange when the worker
  is in front of the board (`is_in_front`): the carried `Tomato`
  becomes a `SlicedTomato` (representation is Decision 2),
  `Carrying` is replaced to reference the new ingredient (or the
  kind is mutated in place), `Cutting` is removed, `is_busy` is
  set to false, and the target is retargeted `home`.
- WHEN a worker carries any other kind (`Cheese`, `Bun`,
  `Patty`, ...) THE SYSTEM SHALL make no `Cutting` assignment
  and perform no exchange.
- `Cutting` gates idle / delivery / cleaning / take-out /
  serving / cooler-pull / plate-place assignment the same way
  the other task components do, and `day_close_workers_system`
  clears it like the others.

## Edge Cases & Errors
- No ingredient on the spawner: no pickup fires.
- Worker already `Carrying`: no second pickup.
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
- Picking up ingredients other than the spawner's single
  spawned item (Decision 1 bounds the kind set).

## Testability
All behaviors are automated through the headless harness
(`tests/harness.rs`: `MinimalPlugins` + fake `Window` +
`ManualDuration(1/60s)`, no wall-clock, no display), in a new
`tests/cutting_board.rs`:

1. **Pickup** — spawner + a `Tomato` `Ingredient` at the
   spawner + a worker in front (128, 144): after one frame the
   worker has `Carrying` referencing the ingredient, and the
   ingredient's position matches the worker's.
2. **Exchange assignment** — a worker carrying a `Tomato` away
   from the board: after one frame, `Cutting` is inserted,
   `is_busy` is true, `Movement.target` is (256, 136).
3. **Exchange execution** — a worker carrying a `Tomato` in
   front of the board: after one frame, the carried ingredient
   is a `SlicedTomato`, `Cutting` is removed, `is_busy` is
   false, target is `home`. (Representation per Decision 2.)
4. **Non-tomato** — a worker carrying `Cheese` in front of the
   board: no `Cutting`, no exchange, still carrying `Cheese`.
5. **No pickup when empty** — worker in front of the spawner
   with no ingredient on it: no `Carrying`.
6. **Day close** — `day_close_workers_system` clears `Cutting`
   like the other task components.

## Decisions (proposed — confirm at approval)
1. **Exchange task mirrors `Placing`**: `Cutting { board,
   ingredient }` in `src/worker/mod.rs`, assignment + execution
   in `src/cutting_board/systems.rs`, gated to `LevelOne` +
   `DayPhase::Open`, registered after the cooler pull.
2. **Pickup mirrors `cooler_pull_system`**: a free worker in
   front of the ingredient spawner takes the spawned
   `Ingredient` via `Carrying` (no `is_busy`, one per worker).
   Kind scope is Decision 1 below (blocking question).
3. **`CuttingBoard.contents` stays unused**: exchange is a
   per-carried-ingredient swap, not board storage.

## Blocking Questions
1. **Pickup kind scope** — pick up any spawned kind
   (`Tomato`, `Cheese`, `Lettuce`, `Bun`), or `Tomato` only?
   Any-kind lets workers carry cheese/bun for the plate;
   tomato-only keeps the spec narrow.
2. **Exchange representation** — despawn the `Tomato` entity
   and spawn a new `SlicedTomato` `Ingredient` at the worker
   (recolor + top layer cleanly, mirrors `cooler_pull_system`),
   or mutate `Ingredient.kind` in place and rebuild its mesh
   and top-layer child?
3. **Pickup in scope?** — include the ingredient-spawner
   pickup above, or scope 045 to the exchange only (workers
   carrying `Tomato` in tests only, as 044 did for processed
   kinds)?
