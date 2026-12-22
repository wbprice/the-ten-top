# Tasks: First-in-Line Request

- [x] Task 1: `src/patron/mod.rs` — Add a `FoodRequest { pub craving: Craving }` component (`Component, Reflect, Clone, Debug`). | Verify: `cargo check` passes.
- [x] Task 2: `src/patron/systems.rs` — Add `patron_ordering_system`: iterate registers with queues, take `queue.queue.first()`, and if that patron is `Queuing` and within 1.0 px of their `QueuePosition.target`, transition them to `Ordering` and insert `FoodRequest { craving }`; if the front patron's state is no longer `Ordering`, remove `FoodRequest`. | Verify: `cargo check` passes.
- [x] Task 3: `src/main.rs` — Register `patron::systems::patron_ordering_system` in `Update`, gated to `LevelOne`, and register the `FoodRequest` type. | Verify: `cargo check` passes.
- [x] Task 4: Manual acceptance — Run `cargo run`. The first patron in line (once arrived) becomes `Ordering` (cyan thought-bubble background, per `thought_bubble_render_system`) and a `FoodRequest` is recorded; other queued patrons remain `Queuing`. | Verify: manual.
