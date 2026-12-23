# Specification: Cutting Boards

## Goal
Introduce cutting board entities that hold ingredients. Cutting boards
are the required surface on which ingredients are placed before food is
created from them (recipe graph, spec 027).

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL spawn one cutting
  board at a fixed position beside the ingredient spawner (e.g.
  x = 256, y = 200), rendered as a 64x64 placeholder rectangle.
- WHEN a cutting board is spawned THE SYSTEM SHALL attach a
  `CuttingBoard` component with a `contents: Vec<IngredientKind>` list
  and a capacity (e.g. 4 ingredients).
- WHEN an ingredient is placed on a cutting board THE SYSTEM SHALL
  append its `IngredientKind` to `contents` (up to capacity) and
  remove the ingredient entity from the spawner.
- WHEN a cutting board is full (contents length == capacity) THE
  SYSTEM SHALL accept no further ingredients.

## Edge Cases & Errors
- Placing an ingredient on a full board is a no-op; the ingredient
  stays where it was.
- Placing the same kind twice is allowed; `contents` is a list, not a
  set, matching the recipe-graph spec's multiset semantics.
- A board with no contents is valid; it renders empty.

## Out of Scope
- Workers picking up or placing ingredients (future behavior).
- Recipe matching or food creation (spec 027).
- Multiple cutting boards (one for LevelOne; more is a future option).
- Cutting board graphics beyond a placeholder rectangle.

## Blocking Questions
1. How do ingredients get onto a board in this spec? Options:
   (a) No placement yet — this spec only creates the board entity and
   its `contents` capacity, leaving placement to a later worker
   behavior spec; (b) auto-place: when an ingredient spawns, it is
   placed on the board immediately if there is room.
2. Board capacity: 4 ingredients (one of each kind), or larger?
