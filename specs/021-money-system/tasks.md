# Tasks: Money System

- [x] Task 1: `src/game_state.rs` — Add `Money(pub u32)` resource with `Default` = 0. `src/main.rs` — register `Money` type, init on `OnEnter(LevelOne)`. | Verify: `cargo check` passes.
- [x] Task 2: `src/main.rs` — Add `setup_money_counter` on `OnEnter(LevelOne)`: spawn a top-left anchored UI `Text` (`"$0"`) with a `MoneyCounter` marker component. | Verify: `cargo check` passes.
- [x] Task 3: `src/worker/systems.rs` — In `worker_delivery_system` delivery branch, add `ResMut<Money>` and `money.0 += 10`. | Verify: `cargo check` passes.
- [x] Task 4: `src/main.rs` — Add `money_counter_system` in `Update` (gated to `LevelOne`): update the counter text to `format!("${}", money.0)` whenever it changes. | Verify: `cargo check` passes.
- [ ] Task 5: Manual acceptance — Run `cargo run`. Counter shows `$0` top left; after each delivery it increases by $10; cancelled deliveries do not change it. | Verify: manual.
