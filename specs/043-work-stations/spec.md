# Specification: Work Station Concept

**Slug:** `043-work-stations`

## Goal
Establish the work station as a first-class concept: a marker component
for stations that exchange a raw ingredient for a processed ingredient,
plus the shared "in front of" geometry (within 32px of the bottom edge)
that gates worker interaction. Migrate the cooler's local copy of this
logic onto the shared definition; runtime behavior is unchanged.

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL mark the cooler and
  the cutting board with a `WorkStation` marker component, added to
  their existing spawn bundles in `main.rs` and mirrored in
  `tests/harness.rs`'s `spawn_scene_system`. No other entity carries
  the marker: the register, food spawner, and ingredient spawner are
  service points, not work stations (they do not exchange ingredients;
  the register's interaction gate is center-proximity by design,
  `src/patron/systems.rs:874` + `worker_serving_system`).
- WHEN a worker's position is within 32px of a work station's bottom
  edge THE SYSTEM SHALL treat that worker as "in front of" the
  station. Formally: distance from the worker position to the
  bottom-edge segment (horizontal segment at `y - height/2`, spanning
  the station's width) is ≤ 32px. This is the shared definition from
  the work-station backlog item, replacing the cooler-local copy
  (spec 042).
- WHEN any system needs a station's standing spot THE SYSTEM SHALL use
  `station_front_spot(pos, dims) = (pos.x, pos.y - height/2 - 32)` —
  32px below the bottom edge, so an idle worker that arrives at its
  station spot always qualifies as in front.
- WHEN a worker is in front of the cooler AND stock is available AND
  the worker is not busy THE SYSTEM SHALL pull exactly as spec 042
  defines: `cooler_pull_system` now calls the shared `is_in_front`
  helper; the cooler-local `dist_to_bottom_edge` and `IN_FRONT_MAX_DIST`
  are removed (clean cutover, no shim).
- WHEN `worker_idle_system` collects candidate stations THE SYSTEM
  SHALL compute every front spot via `station_front_spot` (register,
  cutting board, food spawner, ingredient spawner, cooler — membership
  and priority order unchanged) and collect work-station spots from a
  `With<WorkStation>` query. Distinct workers still take distinct
  stations; `home` remains the fallback.

## Edge Cases & Errors
- A worker at exactly 32px from the bottom edge is in front (the
  comparison is inclusive; the idle standing spot sits exactly there).
- A worker 32.001px away, or horizontally outside the station's span
  whose nearest-endpoint distance exceeds 32px, is NOT in front.
- No side check: a worker north of the station within 32px of the
  bottom edge also counts (distance-only semantics, identical to
  spec 042's tested behavior).
- The cutting board has no interaction yet (spec 026 deferred
  placement); the marker and shared gate exist for the cutting-board,
  griddle, and plate exchange backlog items (044/045) to build on.
  Nothing consumes the marker on the board until then.
- The marker is purely additive: no query conflicts, no day-reset
  state to restore.
- Tables, patrons, messes, food, and ingredients never gain the
  marker.

## Out of Scope
- Implementing exchanges (tomato → sliced tomato, patty → cooked
  patty, plate combining): backlog items 044/045/046.
- Redefining the register's serving gate or making spawners work
  stations: they are service points, not ingredient-exchange stations.
- Unifying scene construction between `main.rs` and the harness
  (code-review finding P1-1): separate refactor.
- Graphics, movement, or collision changes for stations.

## Testability
All behaviors are automated through the headless harness
(`tests/harness.rs`: `MinimalPlugins` + fake `Window` +
`ManualDuration(1/60s)`, no wall-clock, no display), in a new
`tests/workstation.rs`:

1. **Front spot** — `station_front_spot` returns `(x, y - h/2 - 32)`
   for the cutting board's dimensions. Pure function, deterministic.
2. **In-front boundary** — worker exactly 32px below the bottom edge:
   `is_in_front` true; 32.001px: false. Pure geometry.
3. **Horizontal overshoot** — worker 30px below the bottom edge but
   100px east of the station span (nearest endpoint > 32px away):
   false. Pure geometry.
4. **Marker presence** — after `enter_level_one`: cooler and cutting
   board carry `WorkStation`; register, both spawners, tables, and
   patrons do not. Fixed scene, no RNG.
5. **Idle targets a work station** — cutting board + one idle worker
   and nothing else: after the idle pass the worker's `Movement.target`
   equals the cutting board's front spot (single-candidate choice is
   deterministic). Proves the marker query feeds idle assignment.
6. **Cooler equivalence** — the existing `tests/cooler.rs` suite (10
   tests, including the front-spot pull at exactly 32px and the 64px
   negative) passes unchanged after the migration; one test added
   there: a worker 30px below the bottom edge but horizontally
   outside the cooler span does not pull.

No behavior is untestable; the marker's presence is asserted via
components, not pixels.

## Decisions (proposed — confirm at approval)
1. **Work station = ingredient-exchange station.** The marker goes on
   the cooler and cutting board only. The backlog defines work
   stations as "for exchanging a raw ingredient with some processed
   ingredient"; the register and spawners do not exchange ingredients,
   and the register's center-proximity serving gate stays as designed.
2. **Marker + free functions** in a new `src/workstation/` module
   (`WorkStation`, `station_front_spot`, `is_in_front`), following the
   domain-module pattern (`mod.rs` + plugin); declared in both
   `src/lib.rs` and `src/main.rs`, registered in the harness.
3. **Clean cutover:** the cooler's local geometry copy
   (`dist_to_bottom_edge`, `IN_FRONT_MAX_DIST`) is deleted, not kept
   as a compatibility shim.
4. **No side check** in `is_in_front` — preserves spec 042's exact
   tested semantics rather than silently tightening the gate.