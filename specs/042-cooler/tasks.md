# Tasks: Cooler Entity

Ordered checklist; each task ships with its test (Task 1–2, 6 are type/
system enablers verified by `cargo check`; Task 3 writes the first
failing test). No manual verification steps. Worker/cooler test helpers
follow the precedents in `tests/spawners.rs` and
`tests/worker_delivery.rs` (`spawn_worker`, direct entity spawns).

- [x] Task 1: `src/cooler/mod.rs` (new), `src/lib.rs`, `src/main.rs` —
  `Cooler { stock: Vec<(IngredientKind, u32)> }` component
  (`Reflect + Clone + Debug`), `Default` = one entry
  `(IngredientKind::Patty, 50)`; declare `pub mod cooler;` in lib.rs and
  `mod cooler;` in main.rs. | Test: — (type enabler) |
  Verify: `cargo check`.
- [x] Task 2: `src/worker/mod.rs` — `Carrying { ingredient: Entity }`
  component (`Reflect + Clone + Debug`), documented like `Delivery`. |
  Test: — (type enabler) | Verify: `cargo check`.
- [x] Task 3: `tests/cooler.rs` (new) — helpers `spawn_cooler(app,
  stock)`, `spawn_worker(app, x, y)` (worker_delivery.rs style),
  `stock_of(app) -> Vec<(IngredientKind, u32)>`,
  `count_ingredients(app) -> usize`; write
  `test_cooler_spawns_with_patty_stock`: after `spawn_scene` +
  `enter_level_one`, a `Cooler` entity exists at (384, 200) with
  `Dimensions` 64x64 and stock exactly `[(Patty, 50)]`. Must fail
  (scene has no cooler yet). | Test:
  `test_cooler_spawns_with_patty_stock` | Verify:
  `cargo test --test cooler test_cooler_spawns_with_patty_stock` (red).
- [x] Task 4: `src/main.rs`, `tests/harness.rs` — spawn the cooler in
  `spawn_initial_scene` (64x64 rectangle at (384, 200), placeholder
  ice-blue `Color::srgb(0.35, 0.55, 0.75)`, `Position` + `Dimensions` +
  `Cooler::default()`, `Transform` z = 0); mirror the spawn in the
  harness `spawn_scene_system`; `register_type::<Cooler>()` and
  `register_type::<Carrying>()` in harness `build_app`. | Test:
  `test_cooler_spawns_with_patty_stock` | Verify:
  `cargo test --test cooler test_cooler_spawns_with_patty_stock` (green).
- [x] Task 5: `src/common/nav.rs`, `tests/cooler.rs` — add
  `With<crate::cooler::Cooler>` to the `build_nav_grid` obstacle `Or`
  filter; add `test_cooler_blocks_nav`: with the cooler in the scene,
  the `NavGrid` resource blocks the cell at the cooler's center, and a
  path from below the cooler to above it detours around it. | Test:
  `test_cooler_blocks_nav` | Verify:
  `cargo test --test cooler test_cooler_blocks_nav`.
- [ ] Task 6: `src/cooler/systems.rs` (new), `src/cooler/mod.rs` —
  `cooler_pull_system`: for each worker in front of a cooler (distance
  to the bottom-edge segment ≤ 32px, inclusive) with stock available,
  not holding `Delivery`/`Serving`/`Cleaning`/`TakingOut`/`Carrying`
  and `!Worker.is_busy`: decrement the first stocked entry by 1 (drop
  the entry at 0), spawn a 32x32 `Ingredient` of that kind at the
  worker's position with `ingredient_color` mesh +
  `spawn_ingredient_top_layer`, insert `Carrying { ingredient }` on the
  worker. `CoolerPlugin` (mirroring `IngredientPlugin`):
  `register_type` + system in `Update`, gated `LevelOne` +
  `DayPhase::Open`. Declare `pub mod systems;` in cooler/mod.rs. |
  Test: — (system enabler) | Verify: `cargo check`.
- [ ] Task 7: `src/main.rs`, `tests/harness.rs`, `tests/cooler.rs` —
  register `cooler::CoolerPlugin` in main.rs; mirror
  `cooler_pull_system` (same gating) in harness `register_systems`
  (worker chain, before `worker_carry_sync_system`); write
  `test_pull_decrements_stock_and_spawns_carried_ingredient`: worker at
  the front spot, one frame → stock 49, one `Ingredient` at the worker
  position, worker has `Carrying` referencing it. Test first (red),
  then wire (green). | Test:
  `test_pull_decrements_stock_and_spawns_carried_ingredient` | Verify:
  `cargo test --test cooler test_pull_decrements`.
- [ ] Task 8: `tests/cooler.rs` — edge tests against the Task 6/7
  system: `test_pull_range_64px_no_pull` (worker 64px below the bottom
  edge), `test_empty_stock_no_pull`, `test_busy_workers_no_pull`
  (`Delivery` and `Carrying` holders at the front spot),
  `test_carry_gate_blocks_second_pull` (after one pull, 10s of steps:
  stock stays 49, one ingredient). | Test: the four named tests |
  Verify: `cargo test --test cooler`.
- [ ] Task 9: `src/worker/systems.rs`, `tests/cooler.rs` — carry sync:
  `worker_carry_sync_system` also syncs `Carrying.ingredient`
  `Position`/`Transform` to the carrier (same pass pattern as
  `Delivery.carried` food); `day_close_workers_system` query gains
  `Option<&Carrying>` and removes it at close (the ingredient entity is
  despawned by `reset_scene_system`, so the reference must not survive).
  Write `test_carried_ingredient_follows_worker`: after a pull, move
  the worker; next frame the ingredient matches its position. | Test:
  `test_carried_ingredient_follows_worker` | Verify:
  `cargo test --test cooler test_carried_ingredient_follows_worker`
  and `cargo test` (day-close suites unaffected).
- [ ] Task 10: `src/worker/systems.rs`, `tests/cooler.rs` —
  `worker_idle_system`: cooler query added, front spot
  `(x, y - height/2 - 32)` pushed into the station list; `Carrying`
  added to the busy-skip filter. Write
  `test_idle_worker_targets_cooler_front`: cooler + one idle worker,
  nothing else → after the idle pass `Movement.target` equals the front
  spot. | Test: `test_idle_worker_targets_cooler_front` | Verify:
  `cargo test --test cooler test_idle_worker_targets_cooler_front`.
- [ ] Task 11: `src/day/systems.rs`, `tests/cooler.rs` —
  `reset_scene_system`: new `Query<&mut Cooler>` pass resetting stock
  to `Cooler::default()` on the day-advance frame (existing
  `Local<u32>` gate). Write `test_day_advance_restores_stock` using the
  day-advance pattern from `tests/day_time.rs`: pull once (stock 49),
  advance the day, stock is `[(Patty, 50)]` again. | Test:
  `test_day_advance_restores_stock` | Verify:
  `cargo test --test cooler test_day_advance_restores_stock`.
- [ ] Task 12: `BACKLOG.md` — check off "A cooler entity is implemented"
  and its three sub-items. | Test: — | Verify:
  `rg -n "\[.\] A cooler|\[.\] (The cooler|Workers need)" BACKLOG.md`
  shows every cooler line `[x]`.

Acceptance (Step 4): `cargo fmt`, `cargo clippy`, full `cargo test`
green with no window; then merge `feature/042-cooler` into `main`.