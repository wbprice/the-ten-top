# Tasks: Food Entity

- [x] Task 1: `src/food/mod.rs` — Create the food module with a `Food { pub craving: Craving }` component (`Component, Reflect, Clone, Debug`) and a shared `pub fn craving_color(craving: Craving) -> Color` helper holding the pinned palette (Taco orange, Pizza yellow, Hamburger brown, Fries pale yellow). | Verify: `cargo check` passes.
- [x] Task 2: `src/patron/systems.rs` — Replace the inline craving-color match in `thought_bubble_render_system` with the shared `craving_color` helper. | Verify: `cargo check` passes; colors unchanged.
- [x] Task 3: `src/main.rs` — Add `mod food;` and register `Food` with `.register_type::<food::Food>()`. | Verify: `cargo check` passes.
- [x] Task 4: Manual acceptance — Run `cargo run`. The game still starts with no food spawned (spawner is a separate backlog item); verify no panics, and that the `Food` component exists and compiles. | Verify: manual.
