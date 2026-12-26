# Task List

- [x] Task 1: `src/common/mod.rs` - Create common module and move `Position`, `Dimensions`, `Role` | Verify: `cargo check` (done in `daeb216`, verified)
- [x] Task 2: `src/patron/mod.rs` - Create patron module and move patron components | Verify: `cargo check` (done in `daeb216`, verified)
- [x] Task 3: `src/patron/systems.rs` - Create patron systems module and move patron systems | Verify: `cargo check` (done in `daeb216`, verified)
- [x] Task 4: `src/worker/mod.rs` - Create worker module and move worker components | Verify: `cargo check` (done in `daeb216`, verified)
- [x] Task 5: `src/worker/systems.rs` - Create worker systems module and move worker systems | Verify: `cargo check` (done in `daeb216`, verified)
- [x] Task 6: `src/register/mod.rs` - Create register module and move register components | Verify: `cargo check` (done in `daeb216`, verified)
- [x] Task 7: `src/register/systems.rs` - Create register systems module and move register systems | Verify: `cargo check` (n/a — no register systems; queue behavior lives in `patron::systems`, verified)
- [x] Task 8: `src/main.rs` - Update to register plugins and remove old imports | Verify: `cargo check` + `cargo test` (done — every domain now has a `Plugin`; `main.rs` only adds plugins and `spawn_initial_scene`)
- [x] Task 9: Cleanup - Delete `src/entities.rs` and `src/systems.rs` | Verify: `cargo check` (files never re-created; modular split already in place, verified)
