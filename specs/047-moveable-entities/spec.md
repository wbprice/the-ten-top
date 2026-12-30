# Specification: Moveable Entities

**Slug:** `047-moveable-entities`

## Goal
Establish movable entities — furniture and work stations that can be
picked up by clicking and dragging. Initially only tables are
moveable. Moveable entities slot into a 32x32 grid, and while one
is being dragged a solid ghost shape follows the cursor; on release
the entity moves to the (snapped) cursor location.

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL mark every table
  with `Moveable` (tables are the only moveable entities
  initially). Tables keep their spawned positions and seat
  positions until dragged.
- WHEN the left mouse button is just pressed with the cursor over
  a `Moveable` entity (its `Position` + `Dimensions` bounds contain
  the world cursor position) THE SYSTEM SHALL start a drag:
  insert `Dragging { ghost }` on that entity and spawn a `DragGhost`
  entity — a solid rectangle of the dragged entity's dimensions
  at the snapped cursor position.
- WHILE dragging, THE SYSTEM SHALL move the ghost to the snapped
  cursor position each frame, leaving the original entity in place.
- WHEN the left mouse button is just released THE SYSTEM SHALL end
  the drag: move the dragged entity to the snapped cursor position,
  recompute its `Table.seat_positions` relative to the new center
  (if it is a table), remove `Dragging`, and despawn the ghost.
- WHEN the left mouse button is just pressed with no `Moveable`
  entity under the cursor THE SYSTEM SHALL start no drag.
- `Moveable` / `Dragging` gate nothing else: dragging is a player
  action, not a worker task. The system is gated to `LevelOne` +
  `DayPhase::Open`, like the other task systems.

## Edge Cases & Errors
- Pressing with no moveable under the cursor: no `Dragging`, no
  ghost.
- Releasing with no active drag: no-op.
- Cursor outside the window: no drag starts (cursor position is
  `None`).
- Grid snapping: positions snap to multiples of 32 (nearest,
  halves round up). A 64x64 table can take up 2x2 grid spaces; a
  96x64 table 3x2, etc. (`grid_cells`).
- `Table.seat_positions` must follow the table after a move, so
  `seat_assignment_system` sees the new seats.

## Out of Scope
- Making work stations or other entities moveable.
- Collision / overlap checks between entities while dragging
  (placement is cursor-driven only).
- Persisting layout across days.
- Right/middle button drags.

## Testability
All behaviors are automated through the headless harness
(`tests/harness.rs`: `MinimalPlugins` + fake `Window` +
`ManualDuration(1/60s)`). Cursor position is set via
`Window::set_cursor_position` and buttons via
`ButtonInput<MouseButton>::press` / `release` — no picking
needed. In a new `tests/moveable.rs`:

1. **Scene** — all 3 tables have `Moveable`.
2. **Pick helper** — `pick_moveable` finds the table under a
   cursor inside its bounds, returns `None` outside.
3. **Snap helper** — `snap_to_grid` rounds to multiples of 32.
4. **Drag start** — press left over a table: `Dragging` inserted,
   a `DragGhost` entity exists, original table unmoved.
5. **Release** — press over a table then release at a new snapped
   location: table `Position` is the snapped position, `Dragging`
   removed, ghost despawned, `seat_positions` recomputed.
6. **No drag on empty space** — press with cursor over no
   moveable: no `Dragging`.

## Decisions
1. **Input without picking**: `ButtonInput<MouseButton>` +
   `Window::cursor_position()` (logical pixels, top-left origin);
   world position = `(x - width/2, height/2 - y)`. Both resources
   are directly settable in headless tests.
2. **Ghost is a separate entity**: `DragGhost` (solid rectangle of
   the dragged entity's dimensions), spawned on press, despawned
   on release; the original stays put until release.
3. **Grid = 32px**: `snap_to_grid` rounds to nearest multiple of
   32; `grid_cells` derives cell counts from `Dimensions`.
4. **Tables only initially**: `Moveable` is added to table spawns
   in `src/main.rs` and `tests/harness.rs` only.
5. **New `src/moveable/` module** (`Moveable`, `Dragging`,
   `DragGhost`, helpers, `MoveablePlugin`, drag system), declared
   in `src/lib.rs` and `src/main.rs`, registered in the harness —
   mirroring `cutting_board` / `griddle`.
