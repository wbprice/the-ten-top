# Tasks: Worker-Only Food, Hamburgers Only

Ordered checklist. Task 2 removes the spawner code; Tasks 3-4
migrate callers; Task 5 ships the new tests.

- [x] Task 1: `specs/048-hamburger-only/{spec,tasks}.md` — spec
  and task plan (this file). | Verify: —.
- [x] Task 2: `src/food/mod.rs`, `src/food/systems.rs`,
  `src/ingredient/mod.rs`, `src/ingredient/systems.rs` — remove
  `FoodSpawner`, `FoodSpawnerTimer`, `food_spawner_system`,
  `init_food_spawner_timer` and the `IngredientSpawner`
  equivalents; `FoodPlugin` / `IngredientPlugin` register only
  `Food` / `Ingredient`. | Test: — | Verify: `cargo check` fails
  until Task 3 migrates callers.
- [x] Task 3: `src/main.rs`, `src/common/nav.rs`, `src/worker/systems.rs`,
  `src/day/systems.rs`, `tests/harness.rs` — remove spawner
  entities from `spawn_initial_scene`, spawner obstacle/query
  references, and day-close/reset spawner-timer resets; harness
  drops the spawner `register_type`s, chain systems, and init
  functions; scene counts assert no spawners. | Verify:
  `cargo check`.
- [x] Task 4: `src/main.rs`, `tests/harness.rs`,
  `src/patron/systems.rs` — register `cravings` to
  `[Hamburger]` in both scene spawns and `patron_spawning_system`.
  | Verify: `cargo check`.
- [x] Task 5: `tests/hamburger_only.rs` (new),
  `tests/food_graphics.rs`, `tests/day_time.rs`, delete
  `tests/spawners.rs` — scene / register-craving / patron-spawn
  tests. | Test: the new tests | Verify:
  `cargo test --test hamburger_only`.
- [x] Task 6: `BACKLOG.md` — check off "The only food that is
  created are those created by workers" and its three sub-items.
  | Test: — | Verify:
  `grep -n -E '\[.\] (The only food|Ingredient spawn|The initial
  register|Only patrons)' BACKLOG.md` shows every line `[x]`.

Acceptance (Step 4): `cargo fmt`, `cargo clippy`, full
`cargo test --jobs 1` green with no window; then merge
`feature/048-hamburger-only` into `main`.
