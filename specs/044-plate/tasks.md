# Tasks: Plate Entity

Ordered checklist; each task ships with its test first where the
behavior is testable (Tasks 1–2 are type enablers). Scene-test
helpers follow `tests/workstation.rs` (`spawn_scene` +
`enter_level_one`, direct entity spawns).

- [x] Task 1: `src/ingredient/mod.rs` — add `SlicedTomato` and
  `CookedPatty` to `IngredientKind`, with `ingredient_color` and
  `ingredient_top_layer` entries (exhaustive matches). | Test: —
  | Verify: `cargo test --test ingredient_graphics`.
- [x] Task 2: `src/plate/mod.rs` (new), `src/lib.rs`, `src/main.rs` —
  `Plate { contents: Vec<IngredientKind>, capacity: usize }`
  (`Component + Reflect + Clone + Debug`, `Default` capacity 3),
  pure `Plate::place(&mut self, kind) -> bool` (append only under
  capacity), `PlatePlugin` (register_type), declare `pub mod plate;`
  in lib.rs and `mod plate;` in main.rs. | Test: — (type enabler) |
  Verify: `cargo check`.
- [x] Task 3: `tests/plate.rs` (new) — pure tests: `test_place_capacity`
  (3 appends ok, 4th no-op), `test_match_processed_vs_raw`
  (`[CookedPatty, SlicedTomato, Bun]` matches `Hamburger` and
  consumes exactly those; `[Patty, Tomato, Bun]` matches nothing),
  `test_match_extras_and_duplicates` (extra kind allowed; duplicate
  requirement needs two copies). Must fail first (`place` exists,
  recipe table still raw). | Test: the three named tests |
  Verify: `cargo test --test plate` (red).
- [x] Task 4: `src/recipe/mod.rs` — `Hamburger` becomes
  `CookedPatty + SlicedTomato + Bun`; update module docs from
  cutting-board to plate (026/027 deferral now resolved by 044).
  Taco/Pizza unchanged. | Test: Task 3 tests | Verify:
  `cargo test --test plate`.
- [x] Task 5: `src/main.rs`, `tests/harness.rs`, `src/common/nav.rs`,
  `tests/workstation.rs` — spawn one `Plate` (32x32, 512, 200,
  `WorkStation { side: South }`) in addition to the existing
  cutting board (64x64, 256, 200, `WorkStation { side: South }`);
  plate mesh is `Circle::new(16.0)` (not a rectangle),
  `Dimensions` is 32x32 so its front spot is (512, 152);
  `build_nav_grid` obstacle `With<Plate>` alongside
  `With<CuttingBoard>`; harness `register_type::<Plate>()`, spawn,
  and `count_of!` one plate and one cutting board. Update
  `test_workstation_component_presence` to expect 3 stations
  (cooler, cutting board, plate) all South; leave
  `test_idle_targets_cutting_board_front` unchanged (idle routing
  is generic over `WorkStation`). Add `test_plate_scene_presence`
  (one `Plate` at 512, 200, `Dimensions` 32x32, `WorkStation
  South`, front spot (512, 152), mesh bounds ±16 with no corner
  vertices; one `CuttingBoard` at 256, 200 — distinct positions).
  | Test:
  `test_plate_scene_presence` + updated workstation tests |
  Verify: `cargo test --test plate` and `cargo test --test workstation` and `cargo test --test nav`.
- [x] Task 6: `src/worker/mod.rs`, `src/worker/systems.rs`,
  `src/day/systems.rs`, `src/cooler/systems.rs` — `Placing {
  plate: Entity, ingredient: Entity }` component beside `Cleaning`;
  add `Option<&Placing>` to every worker query that gates on the
  other task components (idle, delivery, cleaning, take-out,
  serving, `day_close_workers_system`, cooler pull), and
  `register_type::<Placing>()` in `WorkerPlugin` + harness.
  | Test: — (gate enabler) | Verify: `cargo check` and
  `cargo test --test cooler`.
- [x] Task 7: `src/plate/systems.rs` (new), `src/main.rs`,
  `tests/harness.rs` — `plate_place_system` (assignment: free
  `Carrying` worker, no other task, plate not full → `is_busy`,
  `Movement.target` = front spot, insert `Placing`; execution:
  in front → `Plate::place`, despawn ingredient, remove
  `Carrying`/`Placing`, `is_busy = false`, target `home`; then
  `recipe::match_recipe` → spawn 32x32 `Food` at the plate with
  top layer). `PlatePlugin` registers it (Gameplay + Open); main
  and harness `register_systems` run it after `cooler_pull_system`.
  Add `test_placement_task`, `test_placement_full_plate_no_assign`,
  `test_placement_triggers_match` to `tests/plate.rs`. | Test: the
  three named tests | Verify: `cargo test --test plate`.
- [x] Task 8: `BACKLOG.md` — check off "A plate entity is
  established" and its two sub-items. | Test: — | Verify:
  `grep -n -E '\[.\] (A plate|The plate|When multiple)' BACKLOG.md`
  shows every line `[x]`.

Acceptance (Step 4): `cargo fmt`, `cargo clippy`, full
`cargo test --jobs 1` green with no window; then merge
`feature/044-plate` into `main`.
