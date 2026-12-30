# Specification: Worker-Only Food, Hamburgers Only

**Slug:** `048-hamburger-only`

## Goal
The only food that is created are those created by workers (via
the plate, spec 044): deprecate the food and ingredient spawner
entities, restrict the initial register craving to hamburgers,
and ensure only patrons that want hamburgers come into the
restaurant.

## Behavior
- WHEN the game enters `Gameplay` THE SYSTEM SHALL NOT spawn a
  `FoodSpawner` or an `IngredientSpawner` entity. The
  `food_spawner_system` / `ingredient_spawner_system`, their
  timers, and their `init_*_spawner_timer` functions are
  removed; `FoodPlugin` / `IngredientPlugin` register only
  `Food` / `Ingredient`. Nav obstacles and idle-worker station
  queries no longer reference the deprecated spawners.
- THE REGISTER SHALL have `cravings: vec![Craving::Hamburger]`
  in `spawn_initial_scene` (main + harness).
- WHEN `patron_spawning_system` spawns a patron THE SYSTEM SHALL
  always assign `Craving::Hamburger` (the random craving list is
  `[Hamburger]` only).
- Food is still created only by `plate::systems::plate_place_system`
  (worker placing processed ingredients); ingredients arrive only
  via the cooler pull. No other system spawns `Food` or raw
  `Ingredient` entities.

## Edge Cases & Errors
- Tests that spawned spawner entities or ran spawner systems are
  removed or rewritten: `tests/spawners.rs` is deleted;
  `tests/food_graphics.rs`'s spawner test spawns `Food` directly;
  `tests/day_time.rs` timer-reset assertions for the removed
  spawner timers are dropped. Harness scene counts assert no
  spawner entities.
- Test fixtures that directly spawn `Food` / `Ingredient` entities
  (e.g. `tests/worker_delivery.rs`) are unaffected — they set up
  state directly, as the 044/045 tests do.

## Out of Scope
- Cheeseburger recipe / ingredient purchasing (next backlog item,
  049).
- Removing other `Craving` variants from the enum — other
  `Food`/`patron` code may still reference `Taco`/`Pizza`/`Fries`
  in isolated tests; the production spawn paths are hamburger-only.

## Testability
In a new `tests/hamburger_only.rs`:

1. **Scene** — no `FoodSpawner` / `IngredientSpawner` entities;
   the register's `cravings` are exactly `[Hamburger]`.
2. **Patron spawn** — running `patron_spawning_system` with a
   ready timer spawns a patron whose craving is `Hamburger`.

## Decisions
1. **Clean deprecation**: spawner components, timers, systems,
   init functions, scene spawns, and `tests/spawners.rs` are
   deleted — no shims or dead code.
2. **Cravings restricted at spawn**: register and patron
   spawning set `Hamburger` only; isolated test fixtures that
   directly spawn `Food`/`Patron` keep their own cravings.
3. **No picking/input changes** in this spec.
