# Specification: Headless Test Harness

## Goal
Provide a reusable, display-free way to run the real game systems and
assert on ECS state, so future specs can be verified without manual
`cargo run` sessions. This replaces the throwaway `headless_probe`
binary used for 032-messes.

## Behavior
- WHEN a test harness is built THE SYSTEM SHALL provide an `App`
  configured with `MinimalPlugins` + `AssetPlugin` + `StatesPlugin`,
  `init_asset::<Mesh>()` and `init_asset::<ColorMaterial>()`, a fake
  `Window` entity (1280x720), the game's registered types, and
  `TimeUpdateStrategy::ManualDuration(1/60s)`, with no rendering or
  display.
- WHEN a test uses the harness THE SYSTEM SHALL allow registering
  the game's real `Update` systems (the same systems `main.rs`
  registers) and stepping the app one fixed 1/60s frame at a time.
- WHEN a test needs a scene THE SYSTEM SHALL provide a `spawn_scene`
  helper that creates the register, spawners, tables (with seat
  markers), workers, and patrons equivalent to `spawn_initial_scene`
  in `src/main.rs`.
- WHEN a test needs controlled state THE SYSTEM SHALL allow spawning
  individual entities (patron, worker, mess, table, food) directly
  via `Commands` and asserting on components via `World` queries —
  no debug logging required.
- WHEN the harness is used to verify the 032-messes behavior THE
  SYSTEM SHALL include tests proving: (1) a seated EatIn patron who
  leaves spawns a `Mess` (statistically, over repeated runs), (2) a
  free worker claims and cleans the mess, (3) a patron is never
  seated at a table with a mess and is seated after it is cleaned.
- WHEN `cargo test` is run THE SYSTEM SHALL run the harness tests
  without opening a window and pass deterministically (no reliance
  on the 30% / 75% random rolls for the seating/cleaning assertions).

## Edge Cases & Errors
- The game is currently a binary crate (`src/main.rs` with `mod`
  declarations, no `lib.rs`); the harness must either add a `lib.rs`
  re-exporting the modules or use `#[cfg(test)]` modules inside the
  existing modules. Decision pending (see Blocking Questions).
- `TimeUpdateStrategy::Automatic` (the default) would reset `Time`
  from the wall clock; the harness must use `ManualDuration` so
  stepped frames advance time deterministically.
- Systems that `expect("Window not found")` (movement, leaving,
  spawning, attraction) require the fake `Window` entity before
  they run.
- `worker_delivery_system` / `worker_cleaning_system` depend on
  `Position` syncing via `patron_movement_system` / `worker`
  movement; a harness that omits movement will see workers not
  arriving. (There is currently no worker movement system — workers
  set `Movement.target` but nothing moves them; out of scope here.)

## Out of Scope
- Rendering / screenshot / visual assertions.
- A `#[test]` suite for every existing system (harness only, plus
  the three 032 tests above as proof).
- Worker movement system (workers currently don't move; cleaning
  tests must place the worker at the mess position directly).
- Seeding / controlling the RNG used by `gen_bool(0.30)` /
  `gen_bool(0.75)` / `gen_range` — tests must tolerate randomness
  via repeated trials or direct state setup.
- Changing any game behavior; the harness only observes it.

## Blocking Questions (answer before tasks.md)
1. **Harness form**: (a) a shared `tests/` integration crate via a
   new `src/lib.rs` re-exporting the modules, (b) `#[cfg(test)]`
   modules inside `src/patron/systems.rs` / `src/worker/systems.rs`,
   or (c) a kept `src/bin/headless_probe.rs` that becomes the harness
   library? Recommendation: (a) — keeps tests separate from game
   code and lets every future spec reuse one `harness` module.
2. **Scene scope**: should the harness `spawn_scene` duplicate the
   full `spawn_initial_scene` (register, spawners, cutting board,
   tables, workers, patrons), or only the subset tests need
   (tables + workers + one patron)? Recommendation: full scene,
   copied once into the harness, so end-to-end tests are possible
   without per-test scaffolding.
3. **Mess-spawn test strategy**: the 30% roll makes a single-run
   assertion flaky. Options: (a) run N trials and assert at least
   one mess spawns (statistical, e.g. 20 trials), (b) directly
   spawn a seated EatIn patron with a finished `DiningTimer` and
   run `patron_leaving_system` repeatedly until a mess appears
   (still statistical), or (c) make the roll testable by adding a
   `MessSpawnChance` resource the harness can set to 1.0.
   Recommendation: (c) — deterministic, no RNG dependency.
