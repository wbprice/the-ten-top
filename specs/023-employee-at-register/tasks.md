# Tasks: Employee Walks to Register

- [x] Task 1: `src/worker/mod.rs` — Add `Serving { patron: Entity, craving: Craving }` component. | Verify: `cargo check` passes.
- [x] Task 2: `src/patron/systems.rs` — In `patron_ordering_system`, when a patron transitions to `Ordering`, assign the first available employee (no `Delivery`, `is_busy == false`, no `Serving`) to the register: set `Movement.target` to the register's `Position` and insert `Serving`. | Verify: `cargo check` passes.
- [x] Task 3: `src/worker/systems.rs` — Add `worker_serving_system`: for each `Serving` employee within 1.0 of the register position, spawn an `OK` speech bubble above them, remove `Serving`, and clear `Movement.target`. | Verify: `cargo check` passes.
- [ ] Task 4: `src/patron/systems.rs` — In `patron_waiting_system`, when a patron moves Ordering -> Waiting, remove `Serving` from any employee still serving that patron (arrival already handled by Task 3). | Verify: `cargo check` passes.
- [ ] Task 5: `src/main.rs` — Register `worker_serving_system` in `Update` (gated to `LevelOne`), after `patron_waiting_system`. | Verify: `cargo check` passes.
- [ ] Task 6: Manual acceptance — Run `cargo run`. When a patron starts ordering, an available employee walks to the register and shows an `OK` bubble on arrival; busy employees wait. | Verify: manual.
