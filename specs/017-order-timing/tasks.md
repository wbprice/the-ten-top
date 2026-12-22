# Tasks: Order-Taking Delay

- [x] Task 1: `src/patron/mod.rs` — Add an `OrderTimer(pub Timer)` component (`Component, Reflect, Clone, Debug`). | Verify: `cargo check` passes.
- [x] Task 2: `src/patron/systems.rs` — In `patron_ordering_system`, on arrival insert `OrderTimer(Timer::from_seconds(rng.gen_range(3.0..=8.0), TimerMode::Once))` alongside the `FoodRequest`. | Verify: `cargo check` passes.
- [ ] Task 3: `src/patron/systems.rs` — Add `order_timer_system`: tick each `Ordering` patron's `OrderTimer`; on `just_finished()`, remove the component. | Verify: `cargo check` passes.
- [ ] Task 4: `src/patron/systems.rs` — In `patron_waiting_system`, only move `Ordering` patrons that have no `OrderTimer`. | Verify: `cargo check` passes.
- [ ] Task 5: `src/main.rs` — Register `order_timer_system` in `Update` (gated to `LevelOne`, before `patron_waiting_system`) and register the `OrderTimer` type. | Verify: `cargo check` passes.
- [ ] Task 6: Manual acceptance — Run `cargo run`. The front patron stays in the ordering queue for 3–8 seconds (cyan bubble), then moves to the waiting queue. | Verify: manual.
