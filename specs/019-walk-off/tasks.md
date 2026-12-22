# Tasks: Walk Off After Eating

- [x] Task 1: `src/patron/systems.rs` — Add `patron_leaving_system`: for each patron in `Dining` state, set state to `Leaving` and `Movement.target` to `(half_width + 100.0, current y)`; for each patron in `Leaving` state whose position x > `half_width + 32.0`, insert `Despawning` (handled by existing `name_cleanup_system`). | Verify: `cargo check` passes.
- [x] Task 2: `src/main.rs` — Register `patron_leaving_system` in `Update` (gated to `LevelOne`), running after `patron_movement_system` (so the patron actually moves before the edge check). | Verify: `cargo check` passes.
- [ ] Task 3: Manual acceptance — Run `cargo run`. After a worker delivers food, the patron (grey bubble) walks off the right edge and despawns; the worker stays and can deliver again. | Verify: manual.
