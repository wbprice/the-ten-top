# Specification: Food Spawner

## Goal
Spawn a single food item on a repeating 6-second timer, placed on a 48×48 spawner beside the register. The spawner holds at most one item at a time, and only spawns food for cravings the register currently serves.

## Behavior
- WHEN the food spawner is created THE SYSTEM SHALL render it as a 48×48 placeholder rectangle at x = 64, y = 0 (beside the register at the origin).
- WHEN the 6-second spawner timer fires AND no food entity exists in the spawner area THE SYSTEM SHALL spawn one 32×32 `Food` entity centered on the spawner, using the shared `craving_color` palette.
- WHEN the spawner timer fires AND a food entity already exists in the spawner area THE SYSTEM SHALL spawn nothing (the single-item limit).
- WHEN a food entity is spawned THE SYSTEM SHALL choose its craving randomly from the register's current `cravings` (e.g. Taco, Pizza), not from all four craving types.
- WHEN the game enters `LevelOne` THE SYSTEM SHALL initialize the spawner timer and spawn the spawner.

## Edge Cases & Errors
- A food entity that is removed (e.g. by a future request system) frees the spawner; the next timer fire may spawn a new item.
- The timer uses `TimerMode::Repeating`, mirroring `PatronSpawnerTimer`.
- Spawning is gated to `LevelOne` like the other scene systems.

## Out of Scope
- First-in-line patron requesting / picking up food (next backlog item).
- Despawn / consumption of food on request.
- Multiple spawners or multiple items per spawner.

## Design Decisions
- Module: `src/food/mod.rs` (extends the 013 module) with a `FoodSpawner` component and a `FoodSpawnerTimer` resource.
- Position beside the register at x = 64, y = 0 (the register is 32×32 at the origin).
