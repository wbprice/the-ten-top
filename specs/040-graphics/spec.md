# Specification: Graphics — Food Truck, Counter, Sidewalk, Food & Ingredient

## Goal
Replace the plain colored rectangles with distinct, recognizable
placeholder shapes for the Level 1 scene: a food truck behind the
counter, a sidewalk strip where patrons walk, and layered shapes
for food and ingredient entities. No art assets; all meshes are
built from Bevy primitives (`Rectangle`, `Circle`) and `ColorMaterial`
in the existing style.

## Behavior
- WHEN the initial scene spawns THE SYSTEM SHALL render a food truck
  behind the register/counter area: a large rectangle (512x128)
  centered at (0, 288) — above the spawners (y=200) and below the
  top of the 720px window — with a serving-window opening on its
  front face, so the truck reads as the restaurant, not a wall.
- WHEN the initial scene spawns THE SYSTEM SHALL render a sidewalk:
  a wide light-gray rectangle (1280x128) centered at (0, -296)
  (bottom 128px of the window), under the tables, so the band
  patrons cross in the bottom 128px reads as pavement.
- WHEN the initial scene spawns THE SYSTEM SHALL render a counter:
  a long horizontal rectangle (256x24) centered at (0, 128) in
  front of the food truck, spanning the register and spawner row,
  so the register and spawners read as served from one counter.
- WHEN a food entity spawns THE SYSTEM SHALL render it as a
  craving-specific two-layer shape: a base layer (32x32) in the
  existing `craving_color`, plus a top layer distinct in shape and
  color per craving — bun disc (circle, r=12, light tan) for
  Hamburger, shell (wide rect 28x20, pale yellow) for Taco, crust
  disc (circle, r=13, golden) for Pizza, and a small pile (rect
  24x16, pale yellow) for Fries. The top layer is a child of the
  food entity, offset +4 in y.
- WHEN an ingredient entity spawns THE SYSTEM SHALL render it as a
  kind-specific two-layer shape: a base layer (32x32) in the
  existing `ingredient_color`, plus a top layer distinct in shape
  and color per kind — Tomato: circle r=11 red; Cheese: square
  20x20 yellow; Lettuce: circle r=12 green; Bun: circle r=11 tan;
  Patty: rect 28x14 brown; Shell: rect 28x20 pale yellow;
  GroundBeef: rect 26x18 brown; Crust: circle r=12 golden;
  TomatoSauce: circle r=11 dark red. The top layer is a child of
  the ingredient entity, offset +4 in y.
- WHEN the initial scene spawns THE SYSTEM SHALL render the
  register, food spawner, ingredient spawner, cutting board, and
  trash can with distinct colors (register: red; food spawner:
  green; ingredient spawner: olive; cutting board: orange;
  trash can: gray) — unchanged in size or position.

## Edge Cases & Errors
- Truck, counter, and sidewalk are purely visual: no `Position`,
  `Dimensions`, or `NavGrid` obstacle, and they do not block A*.
  They spawn at z = -2 (truck and sidewalk) / -1 (counter), below
  all character meshes (z = 0) and below hatch lines (z = -1).
- The truck is above the spawners (y=200), not overlapping them;
  the counter at y=128 does not overlap the register (y=0) or
  spawners (y=200).
- Food/ingredient top layers are children of the entity, so they
  follow carried food and despawn with the parent; no separate
  cleanup.
- `craving_color` / `ingredient_color` remain the base-layer colors;
  the top-layer palette is a new mapping in the same modules.
- The sidewalk covers the bottom 128px band where idle patrons
  render; it must not obscure patrons (z = -2, below characters).

## Out of Scope
- Food truck, counter, sidewalk, food, and ingredient **art
  assets** (textures, sprites, pixel art) — shapes only.
- Truck windows, wheels, signage, or animation.
- Any change to entity sizes, positions, nav obstacles, or logic.
- Patron/worker shape changes (done in 030).
- Table/trash-can graphics beyond their existing colors.

## Testability
Every behavior is a headless test asserting on spawned entities,
mesh sizes, colors, and z-order via `World` queries after
`spawn_scene` / a direct spawn call — no window, no RNG:
- `test_truck_counter_sidewalk_spawn` (in `tests/harness.rs`):
  after `spawn_scene`, exactly one `FoodTruck` with a 512x128
  mesh at (0, 288, -2), one `Sidewalk` with a 1280x128 mesh at
  (0, -296, -2), one `Counter` with a 256x24 mesh at (0, 128, -1).
- `test_food_top_layer_per_craving` (in `tests/food_graphics.rs`):
  spawn a `Food` per craving via the food spawner path (or a
  direct spawn helper), assert each has a child with the
  craving-specific mesh size and top-layer color, and base
  `MeshMaterial2d` color equals `craving_color`.
- `test_ingredient_top_layer_per_kind` (in `tests/ingredient_graphics.rs`):
  same pattern for all 9 `IngredientKind`s, asserting child mesh
  size, top-layer color, and base color equals `ingredient_color`.

Manual verification (rendering only): `cargo run` shows the truck,
counter, sidewalk, and layered food/ingredients. Listed in
`tasks.md` as a final acceptance task, not a gating check.

## Blocking Questions
1. Truck serving-window: a dark rectangle inset in the truck front,
   or skip the window for now? (Default: dark 128x48 window
   centered on the truck front, child of the truck entity.)
2. Food/ingredient top layer: child mesh, or a second mesh on the
   same entity? (Default: child, following the 030 people-shapes
   precedent.)
3. Counter length 256 (register + 2 spawners) or 384 (through the
   cutting board)? (Default: 256.)
