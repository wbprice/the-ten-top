# Specification: A* Navigation

## Goal
Route all characters around impassable objects (tables, register, spawners,
cutting board, trash can) using an A* pathfinder on a 32px grid, instead of
walking straight through them. Workers also gain a movement system so
their `Movement.target` assignments (delivery, cleaning, take-out,
return-home) actually move them.

## Behavior
- WHEN the level starts THE SYSTEM SHALL hold a `NavGrid` resource
  built from all entities with `Position` + `Dimensions` that are
  impassable (tables, register, food/ingredient spawners, cutting board,
  trash can): a 32px grid over the 1280×720 window, cells blocked where
  the cell center falls inside the obstacle rect inflated by 16px.
- WHEN a character's `Movement.target` is set THE SYSTEM SHALL compute
  an A* path from the character's cell to the target's cell and store
  it in a `Path { waypoints: Vec<Vec2> }` component (empty path = direct
  line). The path is recomputed only when the target changes; moving
  along an existing path does not recompute.
- WHEN a character moves THE SYSTEM SHALL walk the stored `Path`
  waypoints in order (speed as today), clearing the path and the
  `Movement.target` when the final waypoint is reached (within 1.0).
- WHEN no path exists (target cell blocked or unreachable) THE SYSTEM
  SHALL leave the character at its current position and clear the
  `Movement.target`; it does not fall back to walking through obstacles.
- WHEN a new `Movement.target` is set WHILE a path already exists THE
  SYSTEM SHALL discard the old path and recompute from the current
  position.
- WHEN the grid is built THE SYSTEM SHALL treat the window bounds
  (x: -640..640, y: -360..360) as the walkable area; cells outside are
  blocked.
- WHEN a worker is assigned a target THE SYSTEM SHALL move the worker
  via `worker_movement_system` using the same `Path` mechanism as
  patrons (shared `common::nav` module). Workers with no `Path` but a
  `Movement.target` use direct line movement as a fallback until the
  path is computed.
- WHEN a patron reaches a queue target THE SYSTEM SHALL continue to
  use `QueuePosition` for queue slots (unchanged); A* applies only to
  `Movement.target`-driven movement (seats, trash can, exit, register).
- WHEN a character has no `Movement.target` (idle) THE SYSTEM SHALL
  give it a useful destination instead of a random one: unattracted
  patrons spawn offscreen on one side and walk straight across to
  the opposite offscreen point (despawning past the far edge), and
  idle workers are assigned the farthest useful station (register,
  cutting board, food/ingredient spawner, or home) via
  `worker_idle_system`. Off-window targets skip `compute_path` so
  patrons actually enter the window; in-window idle targets route
  via A* instead of walking straight through obstacles.

## Hatch Rendering
- WHEN a character has a `Path` THE SYSTEM SHALL render hatched
  lines along the path polyline: 8px dashes with 8px gaps, drawn as
  1px-wide gray `Mesh2d` rectangles rotated to each segment's angle,
  at z = -1 (below characters). The hatch is a world-space route
  preview: it does not follow the character.
- WHEN the `Path` changes (new target) THE SYSTEM SHALL rebuild the
  hatch for that character; WHEN the `Path` is cleared (arrival) THE
  SYSTEM SHALL despawn the hatch.
- WHEN a hatch entity is spawned THE SYSTEM SHALL record its `owner`
  (the character entity) and the `waypoints` it was drawn from, so a
  stale hatch can be detected without recomputing the path.

## Edge Cases & Errors
- Target inside an obstacle rect: the path is empty; the character
  stops and `Movement.target` is cleared.
- Start inside a blocked cell: treat the start cell as walkable for the
  search (character is already there); the path may still be empty if
  the goal is blocked.
- Path crosses only blocked cells: A* returns no path; no movement.
- Grid rebuild: rebuilt once at `LevelOne` entry from the spawned
  scene; obstacles do not move after spawn, so no rebuild is needed.
- Empty `Path` component (no target): movement system does nothing.

## Out of Scope
- Dynamic obstacles (moving patrons/workers blocking each other);
  characters do not collide with each other.
- Smooth corner-cutting / path simplification; waypoints are cell
  centers plus the exact target.
- A* for the offscreen exit target (half_width + 100): the exit walk
  goes straight out and is not pathfinding (no obstacles past the
  window edge).

## Testability (hatches)
- `test_hatch_draws_for_path`: spawn a character with a `Path` of
  3 waypoints; step `hatch_render_system`; assert a `Hatch` entity
  exists with one child per segment and dash positions along the
  segment.
- `test_hatch_rebuilt_on_new_path`: change the character's `Path`;
  step again; assert the old hatch is despawned and the new hatch
  matches the new waypoints.
- `test_hatch_removed_on_arrival`: clear the `Path`; step; assert no
  hatch remains for that character.

## Testability
Headless harness (`tests/harness.rs`, `ManualDuration(1/60s)`), no
window, deterministic grid built from explicit obstacle lists:
- `test_nav_grid_blocks_obstacle_rect`: build `NavGrid` from a table
  at (0, -140) 96×64; assert cells inside the inflated rect are
  blocked, cells just outside are walkable.
- `test_astar_avoids_obstacle`: start (-300, 0), goal (300, 0), wall
  obstacle blocking the direct row; assert the path is non-empty and
  every waypoint is walkable.
- `test_astar_no_path_when_goal_blocked`: goal inside an obstacle;
  assert `find_path` returns `None`.
- `test_patrons_walk_around_table`: spawn a patron west of a table
  with target east of it; step `patron_movement_system`; assert the
  patron's y changes (detours) and eventually reaches the target.
- `test_worker_movement_system_moves`: spawn a worker with a target;
  step `worker_movement_system`; assert the worker's `Position`
  moves toward the target.
- `test_path_recomputed_only_on_target_change`: set target A, step,
  assert `Path` exists; set target B, assert the path is recomputed
  from the current position.

## Decisions (answered 2026-12-24)
1. Scope: patrons + workers (adds `worker_movement_system`).
2. Obstacles: axis-aligned rects from `Position` + `Dimensions`,
   inflated by 16px.
3. Grid: 32px cells over 1280×720.
4. Recompute: only when `Movement.target` changes.
