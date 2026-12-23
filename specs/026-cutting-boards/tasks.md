# Tasks: Cutting Boards

- [x] Task 1: Create `src/cutting_board/mod.rs` — `CuttingBoard` component with `contents: Vec<crate::ingredient::IngredientKind>` and `capacity: usize` (default 3). Declare `mod cutting_board;` in `src/main.rs`. | Verify: `cargo check` passes.
- [ ] Task 2: `src/main.rs` — Register `CuttingBoard` type; spawn one 64x64 cutting board at (256, 200) in `spawn_initial_scene` with `contents` empty and `capacity` 3. | Verify: `cargo check` passes.
- [ ] Task 3: Manual acceptance — Run `cargo run`. A cutting board placeholder appears beside the ingredient spawner. | Verify: manual.
- [ ] Task 4: `BACKLOG.md` — Check off "Create cutting boards...". | Verify: `grep` shows the item checked.
