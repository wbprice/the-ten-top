# Specification: Plate Entity

**Slug:** `044-plate`

## Goal
Establish the plate as a distinct assembly surface, separate from
the cutting board: a work station holding up to 3 ingredients,
matched against a recipe of *processed* ingredients, consuming the
matched ingredients and yielding the craving's `Food`. Workers place
carried ingredients onto the plate as a task (`Placing`, mirroring
`Cleaning`); production of the processed ingredients stays deferred
to later specs.

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL spawn one plate
  at its own placement (512, 200), 32x32, rendered as a placeholder
  circle (`Circle::new(16.0)` — radius half the 32x32 footprint,
  no corner vertices), carrying `Plate { contents, capacity: 3 }` and
  `WorkStation { side: South }` — mirroring the cutting board's
  spawn in `src/main.rs` / `tests/harness.rs`. The plate is a
  separate entity from the cutting board, which remains in the
  scene at its own placement (256, 200), also with
  `WorkStation { side: South }`; the two do not share a spot and
  the board is not removed. The plate's `Dimensions` is 32x32
  (unlike the board's 64x64), so its front spot is (512, 152)
  via `station_front_spot`. Idle routing, nav obstacles, and
  harness scene counts follow both stations.
- WHEN a worker carries an ingredient (`Carrying`), is not `is_busy`,
  and has no other task (`Delivery` / `Serving` / `Cleaning` /
  `TakingOut` / `Placing`) THE SYSTEM SHALL assign the `Placing`
  task: set `is_busy = true`, `Movement.target` to the plate's front
  spot (`station_front_spot`, South), and insert
  `Placing { plate, ingredient }`. At most one worker is assigned
  per plate per pass, and no assignment is made when the plate is
  full. THE SYSTEM SHALL place when the worker is in front of the
  plate (`is_in_front`, spec 043): append the carried kind to
  `contents` (only if under capacity), despawn the ingredient
  entity, remove `Carrying` and `Placing`, set `is_busy = false`,
  and retarget `home`. `Placing` gates idle / delivery / cleaning /
  take-out / serving / cooler-pull assignment the same way the
  other task components do, and `day_close_workers_system` clears it
  like the others.
- WHEN the plate's `contents` are checked against the recipe table
  THE SYSTEM SHALL match when `contents` contain at least the
  required ingredients (extras allowed), treating `contents` as a
  multiset, and consume one occurrence of each required ingredient
  on a match, returning the matching `Craving` — the
  `recipe::match_recipe` contract, generalized to the plate's
  processed recipe table.
- WHEN a placement succeeds THE SYSTEM SHALL then check the recipe
  table: on a match, THE SYSTEM SHALL spawn a 32x32 `Food` of the
  matched craving at the plate's position (with its top layer, as
  `food_spawner_system` does) and consume the required kinds from
  `contents` only — ingredient entities were already despawned at
  placement, so no other entity is affected. Delivery then picks
  the food up as usual (`worker_delivery_system` matches any
  `Food` by craving).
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
- Processing exchanges: tomato → sliced tomato (cutting board,
  045), patty → cooked patty (griddle, 046).
- Graphics beyond a placeholder circle; moving the plate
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
   `Plate` at (512, 200) with `Dimensions` 32x32 (with
   `WorkStation { side: South }`, front spot (512, 152)) and
   exactly one `CuttingBoard` at (256, 200) (with `WorkStation {
   side: South }`); nav obstacles / idle targets cover both front
   spots. The plate's mesh bounds are ±16 on both axes with no
   (±16, ±16) corner vertices (circle, not square — via the
   `food_graphics` bounds helper pattern). Fixed scene, no RNG.
5. **Placement task** — a `Carrying` worker in front of the plate:
   after one frame, the kind is appended to `contents`, the
   ingredient entity is despawned, `Carrying` / `Placing` are
   removed, `is_busy` is false, and the target is `home`. A
   worker with no `Carrying`, or a full plate, gets no assignment.
   Deterministic (no RNG).
6. **Placement triggers match** — plate prefilled with 2 of a
   recipe, a carrying worker places the third: a `Food` of the
   matched craving spawns at the plate and `contents` hold only
   the extras. Deterministic.

## Decisions (proposed — confirm at approval)
1. **Plate is a separate entity with its own placement** (512, 200,
   32x32, `WorkStation` South, beside the cooler at 384, 200). The
   cutting board stays in the scene at (256, 200) — distinct from
   assembly, and becomes the tomato→sliced-tomato exchange station
   in spec 045.
2. **Processed kinds introduced now**: `SlicedTomato` and
   `CookedPatty` added to `IngredientKind` (with color/top-layer
   entries), and the plate recipe table uses them:
   Hamburger = `CookedPatty` + `SlicedTomato` + `Bun`. Other
   recipes keep their raw kinds until their processing specs land.
3. **Placement is a `Placing` task in `src/plate/systems.rs`
   (cooler-pull precedent)** — assignment + execution in one
   system, gated to `LevelOne` + `DayPhase::Open`. `Placing`
   lives in `src/worker/mod.rs` beside `Cleaning`; the system
   calls the pure `Plate::place` helper and `recipe::match_recipe`.
   The match runs only after a placement, not on a scan.
4. **`recipe::RECIPES` / `match_recipe` are reused, not duplicated**:
   `Hamburger` becomes `CookedPatty` + `SlicedTomato` + `Bun`;
   the cutting-board docs in `recipe` / `cutting_board` are
   updated to point at the plate.
5. **New `src/plate/` module** (`Plate`, `PlatePlugin`, `place`,
   plate recipe table + match), declared in `src/lib.rs` and
   `src/main.rs`, registered in the harness — mirroring
   `cutting_board` / `cooler`.
