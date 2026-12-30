# Tasks: Griddle Work Station

Ordered checklist; each task ships with its test first where the
behavior is testable (Task 2 is a stub enabler so Task 3's tests
compile red). Scene-test helpers follow `tests/cutting_board.rs`
(`harness::build_app`, direct entity spawns).

- [x] Task 1: `src/worker/mod.rs`, `src/worker/systems.rs`,
  `src/day/systems.rs`, `src/cooler/systems.rs`,
  `src/patron/systems.rs`, `src/plate/systems.rs`,
  `src/cutting_board/systems.rs`, `tests/harness.rs` — `Cooking {
  griddle: Entity, ingredient: Entity }` component beside `Cutting`;
  add `Option<&Cooking>` to every worker query that gates on the
  other task components (idle, delivery, cleaning, take-out,
  serving, cooler pull, cutting exchange, plate place,
  `day_close_workers_system` clears it), and
  `register_type::<Cooking>()` in `WorkerPlugin` + harness.
  | Test: — (gate enabler) | Verify: `cargo check` and
  `cargo test --test cooler`.
- [x] Task 2: `src/griddle/mod.rs` (new), `src/griddle/systems.rs`
  (new), `src/lib.rs`, `src/main.rs`, `tests/harness.rs` — stub
  `griddle_exchange_system` (no-op); `GriddlePlugin` registers it
  (Gameplay + Open) and `pub mod systems;` is declared; spawn a
  64x64 `Griddle` + `WorkStation { side: South }` at (640, 200) in
  `spawn_initial_scene` (main + harness), and the harness
  `register_systems` runs it after `cutting_exchange_system`.
  | Test: — (stub enabler) | Verify: `cargo check`.
- [x] Task 3: `tests/griddle.rs` (new) — harness tests (system
  added ungated, as in `tests/plate.rs`):
  `test_exchange_assignment` (worker carrying `Patty` away from
  the griddle: `Cooking` inserted, `is_busy` true, target
  (640, 136)), `test_exchange_execution` (worker carrying `Patty`
  in front: `Patty` despawned, new `CookedPatty` `Ingredient`
  carried at the worker's position, `Cooking` removed, `is_busy`
  false, target `home`), `test_non_patty_no_exchange` (carrying
  `Cheese` in front: no `Cooking`, no exchange),
  `test_day_close_clears_cooking` (`day_close_workers_system`
  removes `Cooking`). Must fail first (stub does nothing).
  | Test: the four named tests | Verify: `cargo test --test griddle`
  (red).
- [x] Task 4: `src/griddle/systems.rs` — implement
  `griddle_exchange_system`: assignment (free `Carrying` worker
  with a `Patty` ingredient, no other task, griddle not already
  assigned → `is_busy`, `Movement.target` = front spot, insert
  `Cooking`; track assignments locally for same-frame execution,
  as in `cutting_exchange_system`); execution in front → despawn
  the `Patty` entity, spawn a 32x32 `CookedPatty` `Ingredient` at
  the worker's position with the standard ingredient mesh, color,
  and top layer, replace `Carrying`, remove `Cooking`, `is_busy =
  false`, target `home`. Non-`Patty` kinds are never assigned.
  | Test: Task 3 tests | Verify: `cargo test --test griddle`.
- [x] Task 5: `BACKLOG.md` — check off "A griddle work station is
  implemented" and its sub-item. | Test: — | Verify:
  `grep -n -E '\[.\] (A griddle|The griddle)' BACKLOG.md` shows
  every line `[x]`.

Acceptance (Step 4): `cargo fmt`, `cargo clippy`, full
`cargo test --jobs 1` green with no window; then merge
`feature/046-griddle` into `main`.
