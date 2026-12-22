# Tasks: Food Spawner

- [ ] Task 1: `src/food/mod.rs` — Add a `FoodSpawner` component (empty marker) and a `FoodSpawnerTimer(pub Timer)` resource with a 6.0s `TimerMode::Repeating` default, mirroring `PatronSpawnerTimer`. | Verify: `cargo check` passes.
- [ ] Task 2: `src/main.rs` — Add `mod food;` (already present from 013, verify), `.register_type::<food::FoodSpawner>()`, and `.init_resource::<food::FoodSpawnerTimer>()` in the app builder. | Verify: `cargo check` passes.
- [ ] Task 3: `src/main.rs` — In `spawn_initial_scene`, spawn the 48×48 spawner at (64.0, 0.0) with `Position`, `Dimensions`, `FoodSpawner`, `Mesh2d`/`MeshMaterial2d` (distinct color, e.g. gray-green) and `Transform`. | Verify: `cargo check` passes.
- [ ] Task 4: `src/food/systems.rs` — Add `food_spawner_system` gated to `LevelOne`: tick `FoodSpawnerTimer`; on fire, if no `Food` entity exists, spawn one 32×32 `Food` centered on the spawner (64.0, 0.0) with a craving chosen randomly from the register's `cravings`, colored via `craving_color`. | Verify: `cargo check` passes.
- [ ] Task 5: `src/main.rs` — Register `food::systems::food_spawner_system` in the `Update` systems, gated to `LevelOne`. | Verify: `cargo check` passes.
- [ ] Task 6: Manual acceptance — Run `cargo run`. A food item appears beside the register ~6s after entering LevelOne; no second item appears while one is present; the item's color matches its craving (Taco orange / Pizza yellow). | Verify: manual.
