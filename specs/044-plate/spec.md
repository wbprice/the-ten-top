# Specification: Plate Entity

**Slug:** `044-plate`

## Goal
Establish the plate as the assembly surface that takes over the
cutting board's ingredient-combining role: a work station holding up
to 3 ingredients, matched against a recipe of *processed*
ingredients, consuming the matched ingredients and yielding the
craving's `Food`. Placement of ingredients onto the plate and the
production of processed ingredients stay deferred to later specs.

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL spawn one plate
  at the cutting board's current spot (256, 200), 64x64, rendered as
  a placeholder rectangle, carrying `Plate { contents, capacity: 3 }`
  and `WorkStation { side: South }` — mirroring the cutting board's
  spawn in `src/main.rs` / `tests/harness.rs`. The plate is the
  cutting board's replacement in the scene: the board entity is
  removed from the scene (its module and component remain until the
  cutting-board work-station spec, 045, gives it the exchange role).
  Idle routing, nav obstacle, and harness scene counts follow the
  plate.
- WHEN an ingredient is placed on the plate THE SYSTEM SHALL append
  its `IngredientKind` to `contents` if `contents.len() < capacity`,
  else do nothing (the ingredient stays where it was). Placement is
  a pure helper on the component — no system places ingredients in
  this spec, mirroring spec 026's deferral.
- WHEN the plate's `contents` are checked against the recipe table
  THE SYSTEM SHALL match when `contents` contain at least the
  required ingredients (extras allowed), treating `contents` as a
  multiset, and consume one occurrence of each required ingredient
  on a match, returning the matching `Craving` — the
  `recipe::match_recipe` contract, generalized to the plate's
  processed recipe table.
- WHEN a plate match succeeds THE SYSTEM SHALL despawn the consumed
  ingredient entities and spawn a 32x32 `Food` of the matched
  craving at the plate's position (with its top layer, as
  `food_spawner_system` does). The plate's `contents` are cleared
  of the consumed kinds only. No other entity is affected.
- WHEN the plate's contents do not match any recipe THE SYSTEM
  SHALL leave `contents` unchanged and create no food.

## Edge Cases & Errors
- A plate with fewer ingredients than any recipe requires, or an
  empty plate, matches nothing.
- Duplicates matter: a recipe requiring two of the same kind needs
  two copies in `contents`.
- Placing onto a full plate (3 ingredients) is a no-op.
- A `Food` produced by a plate match is not on the food spawner, so
  the food spawner's single-item-at-spawner limit does not block it
  (same semantics as a carried food, spec 042).
- The plate matches only processed ingredients: raw `Tomato` and
  `Patty` do not satisfy a recipe requiring `SlicedTomato` /
  `CookedPatty`. Production of those kinds is out of scope.

## Out of Scope
- Workers carrying ingredients to the plate, placing them, or
  picking up the finished food (future worker behavior; `Carrying`
  is the gate, as with the cooler).
- Processing exchanges: tomato → sliced tomato (cutting board,
  045), patty → cooked patty (griddle, 046).
- Graphics beyond a placeholder rectangle; moving the plate
  (movable entities).
- Pricing / money for plate-produced food; the food spawner keeps
  spawning food directly.

## Testability
All behaviors are automated through the headless harness
(`tests/harness.rs`: `MinimalPlugins` + fake `Window` +
`ManualDuration(1/60s)`, no wall-clock, no display), in a new
`tests/plate.rs`:

1. **Placement** — `plate::place` appends up to capacity; a 4th
   placement is a no-op. Pure component test.
2. **Recipe match (processed)** — contents
   `[CookedPatty, SlicedTomato, Bun]` match `Hamburger` and consume
   exactly those kinds; `[Patty, Tomato, Bun]` (raw) match nothing.
   Pure `match_recipe` test against the plate table.
3. **Extras / duplicates** — extra kinds do not block a match;
   duplicate requirement needs two copies. Pure match test.
4. **Scene presence** — after `enter_level_one`: exactly one
   `Plate` (with `WorkStation { side: South }`), no `CuttingBoard`
   in the scene; nav obstacle / idle target the plate's front spot.
   Fixed scene, no RNG.
5. **Match produces food** — direct plate spawn with the required
   contents in front of the plate: after one frame, a `Food` of the
   matched craving exists at the plate, the consumed ingredient
   entities are despawned, and `contents` hold only the extras.
   Deterministic (no RNG in the match path).

## Decisions (proposed — confirm at approval)
1. **Plate replaces the cutting board in the scene now** (its spot,
   size, `WorkStation` South). The board keeps its module/component
   for spec 045, where it becomes the tomato→sliced-tomato
   exchange station — distinct from assembly.
2. **Processed kinds introduced now**: `SlicedTomato` and
   `CookedPatty` added to `IngredientKind` (with color/top-layer
   entries), and the plate recipe table uses them:
   Hamburger = `CookedPatty` + `SlicedTomato` + `Bun`. Other
   recipes keep their raw kinds until their processing specs land.
3. **Matching is a pure helper + a plate-match system** that
   despawns consumed ingredient entities and spawns `Food`; no
   worker placement in this spec (spec 026/027 precedent).
4. **New `src/plate/` module** (`Plate`, `PlatePlugin`, `place`,
   plate recipe table + match), declared in `src/lib.rs` and
   `src/main.rs`, registered in the harness — mirroring
   `cutting_board` / `cooler`.
