# Tasks: Moveable Entities

Ordered checklist; each task ships with its test first where the
behavior is testable (Task 2 is a stub enabler so Task 3's tests
compile red). Scene-test helpers follow `tests/griddle.rs`
(`harness::build_app`, direct entity spawns). Cursor/button state
is set directly on the `Window` / `ButtonInput<MouseButton>`
resources — no picking.

- [x] Task 1: `src/moveable/mod.rs` (new) — `Moveable` marker
  component, `Dragging { ghost: Entity }` component, `DragGhost`
  marker, and pure helpers `grid_cells(dims) -> (usize, usize)`,
  `snap_to_grid(pos) -> Vec2`, `cursor_to_world(cursor, window) ->
  Vec2`, `pick_moveable(cursor, tables: &[(Entity, Position,
  Dimensions)]) -> Option<Entity>`; `MoveablePlugin` registers the
  components. | Test: — (type enabler) | Verify: `cargo check`.
- [x] Task 2: `src/moveable/systems.rs` (new), `src/moveable/mod.rs`,
  `src/lib.rs`, `src/main.rs`, `tests/harness.rs` — stub
  `moveable_drag_system` (no-op); `MoveablePlugin` registers it
  (LevelOne + Open); `Moveable` added to every table spawn in
  `spawn_initial_scene` (main + harness); harness
  `register_systems` runs it after `plate_place_system`.
  | Test: — (stub enabler) | Verify: `cargo check`.
- [x] Task 3: `tests/moveable.rs` (new) — harness tests (system
  added ungated, as in `tests/plate.rs`), setting the cursor via
  `Window::set_cursor_position` and buttons via
  `ButtonInput<MouseButton>::press` / `release`:
  `test_scene_tables_have_moveable`, `test_pick_moveable`,
  `test_snap_to_grid`, `test_drag_start`, `test_drag_release`,
  `test_no_drag_on_empty_space`. Must fail first (stub does
  nothing). | Test: the six named tests | Verify:
  `cargo test --test moveable` (red).
- [x] Task 4: `src/moveable/systems.rs` — implement
  `moveable_drag_system`: on left just-pressed, pick the
  `Moveable` entity under the cursor (first match), insert
  `Dragging`, spawn a `DragGhost` rectangle of the entity's
  dimensions at the snapped cursor position; while pressed and
  `Dragging`, move the ghost to the snapped cursor; on left
  just-released, move the entity to the snapped cursor position,
  recompute `Table.seat_positions` if a table, remove `Dragging`,
  despawn the ghost. | Test: Task 3 tests | Verify:
  `cargo test --test moveable`.
- [x] Task 5: `BACKLOG.md` — check off "A concept of a movable
  entity is established" and its drag/ghost/release sub-items.
  | Test: — | Verify:
  `grep -n -E '\[.\] (A concept|Moveable entities can|When a
  moveable|On release|Initially)' BACKLOG.md` shows every line
  `[x]`.

Acceptance (Step 4): `cargo fmt`, `cargo clippy`, full
`cargo test --jobs 1` green with no window; then merge
`feature/047-moveable-entities` into `main`.
