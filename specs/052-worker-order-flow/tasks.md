# Tasks: Worker Order Fulfillment (Hamburger)

Decisions (from spec.md, approved by backlog intent):
single worker end-to-end; stall at cooler on stock-out;
delivery by the same order worker.

- [ ] Task 1: `src/worker/mod.rs`, `tests/worker_order.rs` (new)
  — `FulfillingOrder { patron, step }` + `OrderStep` enum
  (PullBun/PlaceBun/PullPatty/GrillPatty/PlacePatty/
  PullTomato/CutTomato/PlaceTomato/Deliver) + helpers
  `needed_ingredient(step)` and `next_step(step)`. Test:
  `test_order_step_helpers`. Verify:
  `cargo test --test worker_order`.
- [ ] Task 2: `src/worker/systems.rs` — new
  `worker_order_assignment_system`: first waiting
  hamburger patron + first free worker → `FulfillingOrder`
  (PullBun), `is_busy`, cooler-front target; one per pass.
  `worker_idle_system` returns idle workers home instead
  of farthest station. Tests: `test_order_assignment`,
  `test_idle_worker_returns_home` in `tests/worker_order.rs`;
  update `tests/nav.rs` + `tests/workstation.rs` idle
  expectations. Verify: `cargo test --test worker_order
  --test nav --test workstation`.
- [ ] Task 3: `src/cooler/systems.rs` — pull only the
  kind the order's current `Pull*` step needs, advance
  to the matching placement step, keep `is_busy` and
  target the next station (plate/griddle/cutting board).
  Tests: `test_cooler_pulls_needed_kind`,
  `test_cooler_no_pull_wrong_step` in
  `tests/worker_order.rs`; update `tests/cooler.rs`
  helpers to spawn order workers. Verify:
  `cargo test --test worker_order --test cooler`.
- [ ] Task 4: `src/griddle/systems.rs`,
  `src/cutting_board/systems.rs` — assignment/execution
  only for order workers at `GrillPatty`/`CutTomato`
  carrying the right ingredient; on success advance to
  `PlacePatty`/`PlaceTomato` and target the plate.
  Tests in `tests/griddle.rs` / `tests/cutting_board.rs`
  updated with `FulfillingOrder`. Verify:
  `cargo test --test griddle --test cutting_board`.
- [ ] Task 5: `src/plate/systems.rs` — placement only
  for order workers at `Place*` carrying the matching
  ingredient; on placement advance (`PlaceBun`→
  `PullPatty`, `PlacePatty`→`PullTomato`,
  `PlaceTomato`→`Deliver`, target food at plate).
  Tests in `tests/plate.rs` updated. Verify:
  `cargo test --test plate`.
- [ ] Task 6: `src/worker/systems.rs` — `worker_delivery_system`
  assigns delivery only to the order worker at `Deliver`
  with the patron's matching food; on delivery remove
  `FulfillingOrder` and return home. Test:
  `test_full_hamburger_order_sequence` (drives all
  stages headlessly, asserts `Food` spawned and patron
  `Dining`). Verify: `cargo test --test worker_order
  --test worker_delivery`.
- [ ] Task 7: `src/day/systems.rs` — `day_close_workers_system`
  removes `FulfillingOrder`. Verify: `cargo test --test day_time`.
- [x] Task 8: `src/worker/mod.rs` (plugin registration),
  `tests/harness.rs` (register `worker_order_assignment_system`
  in harness chain) — wire the new system into
  `WorkerPlugin`. Verify: `cargo fmt`, `cargo clippy`,
  full `cargo test --jobs 1` green, then merge
  `feature/052-worker-order-flow` into `main`.
