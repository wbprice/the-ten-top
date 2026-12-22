# Tasks: Queue Position Variance

- [x] Task 1: `src/patron/mod.rs` — Add a `QueueVariance` component (`Vec2` offset) to store a patron's persistent queue offset. | Verify: `cargo check` passes.
- [x] Task 2: `src/patron/systems.rs` — In `register_queue_system`, when a patron joins the queue (state becomes `Queuing`), roll a random `QueueVariance` within ±4 px on both axes and insert it; clear it when the patron leaves the queue. | Verify: `cargo check` passes.
- [x] Task 3: `src/patron/systems.rs` + `src/main.rs` — Use the patron's `QueueVariance` when computing their `QueuePosition` target (add offset to the nominal slot, clamp to half the slot pitch); register `QueueVariance` as a type. | Verify: `cargo check` passes; `cargo run` shows queued patrons with slightly varied positions.
- [ ] Task 4: Manual acceptance — Run `cargo run` and verify: (a) queued patrons are not perfectly aligned, (b) offsets stay stable while queued, (c) queue order is preserved (no overlaps). | Verify: manual run of `cargo run`.
