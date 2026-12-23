# Specification: Ingredient Spawner

## Goal
Spawn a single ingredient entity on a repeating timer, placed on a 48x48
ingredient spawner, mirroring the food spawner. The spawner holds at most
one ingredient at a time.

## Behavior
- WHEN the ingredient spawner is created THE SYSTEM SHALL render it as a
  48x48 placeholder rectangle at a fixed position away from the register
  and the food spawner (e.g. x = 128, y = 200).
- WHEN the spawner timer fires (every 6 seconds, same as the food
  spawner) AND no ingredient entity exists THE SYSTEM SHALL spawn one
  32x32 `Ingredient` entity centered on the spawner, carrying an
  `IngredientKind` chosen randomly from the ingredient kinds.
- WHEN the spawner timer fires AND an ingredient entity already exists
  THE SYSTEM SHALL spawn nothing (the single-item limit).
- WHEN the game enters `LevelOne` THE SYSTEM SHALL initialize the
  ingredient spawner timer and spawn the spawner.

## Edge Cases & Errors
- An ingredient entity that is removed (e.g. by a future pickup system)
  frees the spawner; the next timer fire may spawn a new ingredient.
- The timer uses `TimerMode::Repeating`, mirroring `FoodSpawnerTimer`.
- Spawning is gated to `LevelOne` like the other scene systems.

## Out of Scope
- Cutting boards, recipes, or the ingredient -> food graph (separate
  backlog items, 026 and 027).
- Workers picking up ingredients.
- Ingredient graphics beyond a placeholder color per kind.

## Blocking Questions
1. Which ingredient kinds exist? Options: (a) a fixed enum of 4
   (e.g. `Tomato`, `Cheese`, `Lettuce`, `Bun`) with one placeholder color
   each; (b) one generic `Ingredient` with no kind distinction yet,
   deferring kinds to the recipe-graph spec.
2. Should the ingredient spawner spawn at the same rate as the food
   spawner (every 6 seconds), or a different interval?
