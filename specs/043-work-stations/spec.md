# Specification: Work Station Concept

**Slug:** `043-work-stations`

## Goal
Establish the work station as a first-class concept: a component marking
stations that exchange a raw ingredient for a processed ingredient, each
accessible from exactly one cardinal side, plus the shared "in front of"
geometry (within 32px of the facing edge) that gates worker interaction.
Migrate the cooler's local copy of this logic onto the shared definition;
runtime behavior is unchanged.

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL give the cooler and
  the cutting board a `WorkStation { side: WorkStationSide }` component,
  added to their existing spawn bundles in `main.rs` and mirrored in
  `tests/harness.rs`'s `spawn_scene_system`. Both face `South` in this
  scene. `WorkStationSide` is `North | South | East | West`: a station
  is accessible from exactly one cardinal direction, and access from a
  diagonal or the station's back is impossible by construction (access
  is measured only against the facing edge). No other entity carries
  the component: the register, food spawner, and ingredient spawner are
  service points, not work stations (they do not exchange ingredients;
  the register's interaction gate is center-proximity by design,
  `src/patron/systems.rs:874` + `worker_serving_system`).
- WHEN a worker is within 32px of a work station's facing edge AND on
  the facing side of that edge THE SYSTEM SHALL treat the worker as "in
  front of" the station. Formally, for side S: distance from the worker
  position to S's edge segment (horizontal at `y ∓ height/2` for
  North/South, vertical at `x ± width/2` for East/West, spanning the
  station's extent on the other axis) is ≤ 32px, and the worker lies in
  the open half-plane beyond that edge (South: `worker.y ≤ edge_y`;
  North: `worker.y ≥ edge_y`; East: `worker.x ≥ edge_x`; West:
  `worker.x ≤ edge_x`). This is the shared definition from the
  work-station backlog item, generalizing the cooler-local copy
  (spec 042, south-facing).
- WHEN any system needs a station's standing spot THE SYSTEM SHALL use
  `station_front_spot(pos, dims, side)`: 32px beyond the facing edge
  along the facing normal (South: `(x, y - height/2 - 32)`, North:
  `(x, y + height/2 + 32)`, East: `(x + width/2 + 32, y)`, West:
  `(x - width/2 - 32, y)`), so an idle worker that arrives at its
  station spot always qualifies as in front.
- WHEN a worker is in front of the cooler AND stock is available AND
  the worker is not busy THE SYSTEM SHALL pull exactly as spec 042
  defines: `cooler_pull_system` now calls the shared `is_in_front`
  helper with the cooler's side; the cooler-local `dist_to_bottom_edge`
  and `IN_FRONT_MAX_DIST` are removed (clean cutover, no shim). The
  cooler faces South and every spec-042 test places workers south of
  the bottom edge, so observable behavior is identical.
- WHEN `worker_idle_system` collects candidate stations THE SYSTEM
  SHALL compute every front spot via `station_front_spot` with the
  station's side (work stations from the `WorkStation` query; register,
  food spawner, and ingredient spawner as `South`). Membership and
  priority order are unchanged; distinct workers still take distinct
  stations; `home` remains the fallback.

## Edge Cases & Errors
- A worker at exactly 32px from the facing edge is in front (the
  comparison is inclusive; the idle standing spot sits exactly there).
  32.001px is not.
- Corner access: a worker south of a South-facing station near a
  bottom-edge corner whose nearest-endpoint distance is ≤ 32px is in
  front (spec 042 semantics preserved).
- Side check: a worker on the wrong side of the facing edge line (e.g.
  north of a South-facing station's bottom edge, inside or above the
  station) is NOT in front, even within 32px. This is stricter than
  spec 042's distance-only formula, which no spec-042 test exercises on
  that side.
- The cutting board has no interaction yet (spec 026 deferred
  placement); the component and shared gate exist for the cutting-board,
  griddle, and plate exchange backlog items (044/045) to build on.
  Nothing consumes them on the board until then.
- One cardinal side per station for now: a station usable from two
  cardinal directions would need a side set — not built until a spec
  needs it.
- The component is additive: no query conflicts, no day-reset state.
- Tables, patrons, messes, food, and ingredients never carry it.

## Out of Scope
- Implementing exchanges (tomato → sliced tomato, patty → cooked
  patty, plate combining): backlog items 044/045/046.
- Multi-side stations (side sets); north/east/west-facing stations in
  the current scene (both existing stations face South).
- Redefining the register's serving gate or making spawners work
  stations: service points, not ingredient-exchange stations.
- Unifying scene construction between `main.rs` and the harness
  (code-review finding P1-1): separate refactor.
- Graphics, movement, or collision changes for stations.

## Testability
All behaviors are automated through the headless harness
(`tests/harness.rs`: `MinimalPlugins` + fake `Window` +
`ManualDuration(1/60s)`, no wall-clock, no display), in a new
`tests/workstation.rs`:

1. **Front spot, all sides** — `station_front_spot` returns the 32px
   offset spot for South/North/East/West on a 64x64 station. Pure
   functions, deterministic.
2. **In-front boundary, South** — worker exactly 32px below the bottom
   edge: `is_in_front` true; 32.001px: false. Pure geometry.
3. **Side check** — worker north of a South-facing station's bottom
   edge: false, even within 32px. Pure geometry.
4. **Corner + overshoot** — south of a South-facing station: 30px down
   within the span is in front; 30px down but 100px east of the span
   (nearest endpoint > 32px) is not. Pure geometry.
5. **East-facing geometry** — worker 30px east of the right edge within
   the station's vertical span: true; 30px north of the top edge:
   false. Proves non-South sides work. Pure geometry.
6. **Component presence** — after `enter_level_one`: cooler and cutting
   board carry `WorkStation { side: South }`; register, both spawners,
   tables, and patrons do not. Fixed scene, no RNG.
7. **Idle targets a work station** — cutting board + one idle worker
   and nothing else: after the idle pass the worker's `Movement.target`
   equals the cutting board's front spot (single-candidate choice is
   deterministic). Proves the query feeds idle assignment.
8. **Cooler equivalence** — the existing `tests/cooler.rs` suite (10
   tests, including the front-spot pull at exactly 32px and the 64px
   negative) passes unchanged after the migration; one test added
   there: a worker 30px below the bottom edge but horizontally outside
   the cooler span does not pull.

No behavior is untestable; presence and side are asserted via
components, not pixels.

## Decisions (proposed — confirm at approval)
1. **Work station = ingredient-exchange station.** The component goes
   on the cooler and cutting board only. The backlog defines work
   stations as "for exchanging a raw ingredient with some processed
   ingredient"; the register and spawners do not exchange ingredients,
   and the register's center-proximity serving gate stays as designed.
2. **One cardinal side per station** (`WorkStationSide` enum), per the
   2026-12-28 clarification: a station may face any cardinal direction,
   but is accessible from a cardinal direction only. Both current
   stations face South, preserving spec 042 and the existing idle
   spots. Multi-side stations deferred until a spec needs them.
3. **Side check added** to `is_in_front` (worker must lie beyond the
   facing edge line). Stricter than spec 042's distance-only formula,
   but no spec-042 test places a worker on the wrong side, so
   equivalence holds for all covered behavior — and wrong-side access
   is exactly what the clarification excludes.
4. **New `src/workstation/` module** (`WorkStation`, `WorkStationSide`,
   `station_front_spot`, `is_in_front`), following the domain-module
   pattern; declared in both `src/lib.rs` and `src/main.rs`, registered
   in the harness. The cooler's local geometry copy is deleted (clean
   cutover, no shim).