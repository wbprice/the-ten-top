# Tasks: Work Station Concept

Ordered checklist; each task ships with its test (Task 1 is a type
enabler verified by `cargo check`; Task 2 writes the first failing
tests). Scene-test helpers follow the precedents in `tests/cooler.rs`
(`spawn_scene` + `enter_level_one`, direct entity spawns).

- [ ] Task 1: `src/workstation/mod.rs` (new), `src/lib.rs`, `src/main.rs` —
  `WorkStationSide` enum (`North | South | East | West`,
  `Reflect + Clone + Copy + Debug`), `WorkStation { side: WorkStationSide }`
  component (`Reflect + Clone + Debug`, doc comment: stations exchange a
  raw ingredient for a processed ingredient and are accessible from
  exactly one cardinal side), `WorkStationPlugin` (register_type for
  both, mirroring `CuttingBoardPlugin`); declare `pub mod workstation;`
  in lib.rs and `mod workstation;` in main.rs. | Test: — (type enabler) |
  Verify: `cargo check`.
- [ ] Task 2: `tests/workstation.rs` (new) — pure-geometry tests against
  `ten_top::workstation::{station_front_spot, is_in_front}`:
  `test_front_spot_all_sides` (South/North/East/West offsets on a 64x64
  station), `test_in_front_boundary_inclusive` (exactly 32px true,
  32.001px false), `test_wrong_side_not_in_front` (north of a
  South-facing station, within 32px: false),
  `test_corner_and_overshoot` (30px down within span: true; 30px down
  but 100px east of span: false), `test_east_facing_geometry` (30px
  east of right edge within vertical span: true; 30px north of top
  edge: false). Must fail (functions not yet implemented). | Test: the
  five named tests | Verify: `cargo test --test workstation` (red).
- [ ] Task 3: `src/workstation/mod.rs` — implement
  `IN_FRONT_MAX_DIST = 32.0`, `station_front_spot(pos, dims, side)`
  (32px beyond the facing edge along the facing normal), and
  `is_in_front(worker_pos, station_pos, dims, side)`: distance to the
  facing edge segment (horizontal at `y ∓ height/2` for North/South,
  vertical at `x ± width/2` for East/West, nearest endpoint when outside
  the span) ≤ 32px AND the worker lies beyond the facing edge line
  (South: `worker.y ≤ edge_y`, etc.). Generalizes the cooler-local
  formula (spec 042). | Test: the Task 2 tests | Verify:
  `cargo test --test workstation` (green).
- [ ] Task 4: `src/main.rs`, `tests/harness.rs`, `tests/workstation.rs` —
  register `workstation::WorkStationPlugin` in main.rs; add
  `WorkStation { side: South }` to the cooler and cutting board spawn
  bundles in `spawn_initial_scene` and mirror both in the harness
  `spawn_scene_system`; `register_type::<WorkStation>()` +
  `register_type::<WorkStationSide>()` in harness `build_app`. Add
  `test_workstation_component_presence` (test first, red): after
  `enter_level_one`, exactly two `WorkStation` entities — one paired
  with `Cooler`, one with `CuttingBoard`, both `South`; register, both
  spawners, tables, and patrons carry none. | Test:
  `test_workstation_component_presence` | Verify:
  `cargo test --test workstation test_workstation_component_presence`.
- [ ] Task 5: `tests/cooler.rs`, `src/cooler/systems.rs` — migrate
  `cooler_pull_system` onto the shared gate: read `&WorkStation` from
  the cooler query, call `workstation::is_in_front`, delete the local
  `dist_to_bottom_edge` and `IN_FRONT_MAX_DIST` (clean cutover). Add
  `test_pull_wrong_side_no_pull` first (red): worker 10px north of the
  cooler's bottom edge (inside the cooler body) — current code pulls,
  shared gate does not; stock unchanged after one frame. Add
  `test_pull_horizontal_overshoot_no_pull` as an equivalence pin (30px
  down, 100px east of span: no pull, before and after). | Test: the two
  named tests plus the existing 10 | Verify:
  `cargo test --test cooler`.
- [ ] Task 6: `src/worker/systems.rs`, `tests/workstation.rs` —
  `worker_idle_system`: replace the five hand-rolled front-spot
  computations with `station_front_spot` — register, food spawner, and
  ingredient spawner as `South` (explicit queries, unchanged);
  work stations (cooler, cutting board) from a `With<WorkStation>`
  query using each station's side. Station membership unchanged; the
  cooler's position in the candidate list shifts after the cutting
  board (query order), which only affects exact-distance ties. Add
  `test_idle_targets_cutting_board_front` (equivalence test, green
  before and after the refactor): cutting board + one idle worker,
  nothing else → after the idle pass `Movement.target` equals the
  board's front spot. | Test: the named test | Verify:
  `cargo test --test workstation` and `cargo test --test cooler`
  (idle-routing cooler test unaffected).
- [ ] Task 7: `BACKLOG.md` — check off "A concept of a work station is
  established" and its three sub-items. | Test: — | Verify:
  `rg -n "\[.\] A concept|\[.\] (Every work station|In general|\"In front" BACKLOG.md`
  shows every line `[x]`.

Acceptance (Step 4): `cargo fmt`, `cargo clippy`, full `cargo test`
green with no window; then merge `feature/043-work-stations` into
`main`.