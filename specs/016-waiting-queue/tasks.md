# Tasks: Waiting Queue

- [x] Task 1: `src/patron/mod.rs` — Add a `Waiting` variant to `PatronState`. | Verify: `cargo check` passes.
- [x] Task 2: `src/patron/systems.rs` — Add `PatronState::Waiting => Color::srgb(0.6, 0.0, 0.6)` to the state-color match in `thought_bubble_render_system`. | Verify: `cargo check` passes.
- [x] Task 3: `src/register/mod.rs` — Add a `WaitingQueue { pub queue: Vec<Entity>, pub spacing: f32 }` component. | Verify: `cargo check` passes.
- [x] Task 4: `src/main.rs` — Register `crate::register::WaitingQueue` as a type and spawn it (spacing 24.0) alongside `RegisterQueue` in `spawn_initial_scene`. | Verify: `cargo check` passes.
- [ ] Task 5: `src/patron/systems.rs` — Add `patron_waiting_system`: move `Ordering` patrons out of `RegisterQueue` into `WaitingQueue` (state → `Waiting`), then assign waiting slots at (reg.x + 64.0, reg.y + 32.0 + index * (32.0 + spacing)) via `QueuePosition` / `PatronMovement.target`. | Verify: `cargo check` passes.
- [ ] Task 6: `src/main.rs` — Register `patron_waiting_system` in `Update`, gated to `LevelOne`, after `patron_ordering_system`. | Verify: `cargo check` passes.
- [ ] Task 7: Manual acceptance — Run `cargo run`. After the front patron orders, they move to the waiting stack on the right of the register (purple bubble) and the next patron becomes front of the ordering queue. | Verify: manual.
