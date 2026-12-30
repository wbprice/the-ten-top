# Tasks: Cutting Board Work Station

Ordered checklist; each task ships with its test first where the
behavior is testable (Task 2 is a stub enabler so Task 3's tests
compile red). Scene-test helpers follow `tests/plate.rs`
(`harness::build_app`, direct entity spawns).

- [x] Task 1: `src/worker/mod.rs`, `src/worker/systems.rs`,
  `src/day/systems.rs`, `src/cooler/systems.rs`,
  `src/patron/systems.rs`, `src/plate/systems.rs`,
  `tests/harness.rs` — `Cutting { board: Entity, ingredient:
  Entity }` component beside `Placing`; add `Option<&Cutting>`
  to every worker query that gates on the other task components
  (idle, delivery, cleaning, take-out, serving, cooler pull,
  plate place, `day_close_workers_system` clears it), and
  `register_type::<Cutting>()` in `WorkerPlugin` + harness.
  | Test: — (gate enabler) | Verify: `cargo check` and
  `cargo test --test cooler`.
- [x] Task 2: `src/cutting_board/systems.rs` (new),
  `src/cutting_board/mod.rs`, `tests/harness.rs` — stub
  `cutting_exchange_system` (no-op); `CuttingBoardPlugin`
  registers it (Gameplay + Open) and `pub mod systems;` is
  declared; harness `register_systems` runs it after
  `cooler_pull_system`, before `plate_place_system`.
  | Test: — (stub enabler) | Verify: `cargo check`.
- [x] Task 3: `tests/cutting_board.rs` (new) — harness tests
  (system added ungated, as in `tests/plate.rs`):
  `test_exchange_assignment` (worker carrying `Tomato` away
  from the board: `Cutting` inserted, `is_busy` true, target
  (256, 136)), `test_exchange_execution` (worker carrying
  `Tomato` in front: `Tomato` despawned, new `SlicedTomato`
  `Ingredient` carried at the worker's position, `Cutting`
  removed, `is_busy` false, target `home`),
  `test_non_tomato_no_exchange` (carrying `Cheese` in front:
  no `Cutting`, no exchange), `test_day_close_clears_cutting`
  (`day_close_workers_system` removes `Cutting`).
  Must fail first (stub does nothing). | Test: the four named
  tests | Verify: `cargo test --test cutting_board` (red).
- [x] Task 4: `src/cutting_board/systems.rs` — implement
  `cutting_exchange_system`: assignment (free `Carrying`
  worker with a `Tomato` ingredient, no other task, board not
  already assigned → `is_busy`, `Movement.target` = front
  spot, insert `Cutting`; track assignments locally for
  same-frame execution, as in `plate_place_system`);
  execution in front → despawn the `Tomato` entity, spawn a
  32x32 `SlicedTomato` `Ingredient` at the worker's position
  with the standard ingredient mesh, color, and top layer,
  replace `Carrying`, remove `Cutting`, `is_busy = false`,
  target `home`. Non-`Tomato` kinds are never assigned.
  | Test: Task 3 tests | Verify: `cargo test --test cutting_board`.
- [x] Task 5: `BACKLOG.md` — check off "A cutting board work
  station is implemented" and its sub-item. | Test: — |
  Verify: `grep -n -E '\[.\] (A cutting board|The cutting board)'
  BACKLOG.md` shows every line `[x]`.

Acceptance (Step 4): `cargo fmt`, `cargo clippy`, full
`cargo test --jobs 1` green with no window; then merge
`feature/045-cutting-board` into `main`.
