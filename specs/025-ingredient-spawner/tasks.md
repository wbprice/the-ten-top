# Tasks: Ingredient Spawner

- [x] Task 1: Create `src/ingredient/mod.rs` — `IngredientKind` enum (`Tomato`, `Cheese`, `Lettuce`, `Bun`), `Ingredient { kind: IngredientKind }` component, `IngredientSpawner` component, `IngredientSpawnerTimer` resource (6.0s repeating), and an `ingredient_color` helper. Declare `mod ingredient;` and `pub mod systems;`. | Verify: `cargo check` passes.
- [x] Task 2: Create `src/ingredient/systems.rs` — `ingredient_spawner_system` mirroring `food_spawner_system`: on timer fire, if no `Ingredient` exists, spawn a 32x32 `Ingredient` at the spawner's `Position` with a randomly chosen kind and `ingredient_color`. | Verify: `cargo check` passes.
- [x] Task 3: `src/main.rs` — Register `Ingredient` and `IngredientSpawner` types; add `init_ingredient_spawner_timer` to `OnEnter(LevelOne)`; spawn a 48x48 `IngredientSpawner` at (128, 200) in `spawn_initial_scene`; register `ingredient_spawner_system` in `Update` gated to `LevelOne`. | Verify: `cargo check` passes.
- [x] Task 4: Manual acceptance — Run `cargo run`. An ingredient appears on the spawner every ~6s if none is present, and no second ingredient appears while one is there. | Verify: manual.
- [ ] Task 5: `BACKLOG.md` — Check off "Create ingredient spawners...". | Verify: `grep` shows the item checked.
