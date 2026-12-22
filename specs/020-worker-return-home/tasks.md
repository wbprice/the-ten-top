# Tasks: Worker Return Home

- [x] Task 1: `src/worker/mod.rs` — Add `home: Vec2` to `Worker`. `src/main.rs` — set `home: Vec2::new(x, y)` at spawn. | Verify: `cargo check` passes.
- [x] Task 2: `src/worker/systems.rs` — In `worker_delivery_system`: on delivery and on cancel, set `movement.target = Some(worker.home)` (keep `is_busy = true`); in the no-`Delivery` branch, if `movement.target == Some(worker.home)`, clear it and set `is_busy = false` once within 1.0 of home, and skip assignment until then. | Verify: `cargo check` passes.
- [x] Task 3: Manual acceptance — Run `cargo run`. After delivery, worker walks back to their starting spot and stands there; a cancelled delivery also returns home. | Verify: manual.
