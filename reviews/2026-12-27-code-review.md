# Code review — 2026-12-27

**Scope**: full repository — `src/` (~3,300 lines, 24 files), `tests/` (~3,300 lines, 11 files), `specs/001`–`040` + `DESIGN_DOCUMENT.md`, `BACKLOG.md`, `Cargo.toml`, and the prior review `reviews/2026-12-21-code-review.md`.
**Focus**: maintainability and readability, for both humans and LLM agents. Per repo rules, findings are judged against the spec-driven workflow and Bevy ECS conventions in `AGENTS.md`.
**Method**: every `src/` file and every test file read in full; findings cross-checked with `rg` (dead code, duplication, magic numbers) and corroborated with `cargo clippy --all-targets` and `cargo test` (see *Verification* at the end). Review only — no source files were modified.

## Scorecard

| Area | Grade | One-line rationale |
|:---|:---:|:---|
| Structure & layout | Good | Uniform domain modules (`mod.rs` + `systems.rs`), plugin-per-domain, clear project map |
| Documentation | Good | Dense doc comments on constants, z-layering, phases; spec-numbered test headers |
| Testability | Good | Headless harness with manual time, deterministic spawn-chance resource |
| Dead code | Poor | Whole recipe→cutting-board pipeline is data-only; several never-read fields/components |
| Duplication / drift | Poor | Scene construction and system wiring exist in two places that must agree by hand |
| Comment accuracy | Fair | One actively false comment; inconsistent UI-update guarding |
| Correctness risk | Fair | Game-over restart duplicates the scene; unbounded queue; split window-absence policy |

## Strengths

These materially aid both human and LLM maintenance — keep them:

- **Uniform domain layout.** Every gameplay domain is `mod.rs` (components + `Plugin` with a doc comment) + `systems.rs`; plugins are registered in two `add_plugins` tuples in `src/main.rs` (`src/main.rs:43` documents Bevy's 16-tuple cap). A new domain has an obvious home and shape.
- **Dense explanatory comments where they matter.** `src/common/nav.rs` names every grid constant (`CELL_SIZE`, `DOOR_ROW_Y`, `HALF_WIDTH`, `INFLATE`, `COLS`, `ROWS`); `src/scene/mod.rs` documents the z-layering (`z=-2` truck/sidewalk, `-1` counter/hatch, `0` characters/walls); `src/day/mod.rs` documents `DayPhase::{Open, Closing, Intermission}` and `DAY_LENGTH`/`FADE_DURATION`/`INTERMISSION_DURATION`. This is exactly the context an LLM needs before editing.
- **Pure logic isolated from systems.** `pay_rent` (`src/rent/systems.rs`), `run_payday` (`src/wages/systems.rs`), `format_clock`/`intermission_banner_text` (`src/day/mod.rs`), `find_path`/`NavGrid::from_obstacles` (`src/common/nav.rs`), `match_recipe` (`src/recipe/mod.rs`), `seat_positions` (`src/table/mod.rs`) are testable functions decoupled from ECS wiring.
- **Headless test harness.** `tests/harness.rs` provides `build_app` (fake `Window`, `TimeUpdateStrategy::ManualDuration(1/60s)`), `register_systems`, `enter_level_one`, `spawn_scene`, `step`, plus `mesh_bounds`/`material_color` inspectors. Eleven test files carry spec-numbered doc headers (e.g. "Deterministic tests for the 035-day-time behavior"), and determinism is achieved via `MessSpawnChance(0.0/1.0)`. `tests/nav.rs` even has property-style wall checks (`in_wall_mesh` helper).

## Findings

### P1 — structural (highest maintainability leverage)

**1. Scene construction is duplicated between the game and the test harness.**
`src/main.rs:65` `spawn_initial_scene` (~300 lines, ending just before `handle_input` at `src/main.rs:366`) and `tests/harness.rs:317` `spawn_scene_system` (~260 lines) both build the walls, tables, spawners, trash can, register, hatch, and their colors. `tests/harness.rs:208` claims the harness scene is "equivalent to `spawn_initial_scene`", but it already diverges: the harness spawns patrons at `(-100 + i*100, -100)` with no target, while the game spawns them offscreen with crossing targets (`src/main.rs:389`–`415`). The harness scene also draws patron direction/speed/craving from `rand::thread_rng()` (`tests/harness.rs:533`), so even the "deterministic" tests start from a nondeterministic scene. Every scene change (new table, moved wall, new obstacle) requires two synchronized edits, and drift is silent — the harness keeps passing while testing a scene that no longer matches the game.
*Fix*: extract one scene builder into `src/` (e.g. `scene::spawn_scene` taking a spawn policy or resources) and call it from both `main.rs` and the harness. If the harness must differ, parameterize the differences instead of copying.

**2. `tests/harness.rs:117` `register_systems` hand-mirrors the `main.rs` plugin chain.**
System order matters here (several tests rely on `.chain()` semantics), and the mirror is maintained by hand. Same root cause as #1: two sources of truth for "what the game is". A shared `configure(app)` function used by both `main.rs` and the harness would eliminate this class of drift.

**3. The recipe → cutting-board → food pipeline is dead scaffolding.**
`src/recipe/mod.rs` defines `Recipe`, `RECIPES`, and `match_recipe` — clippy reports all three as never constructed/used. `CuttingBoard.contents` (`src/cutting_board/mod.rs`) is never written by any system. The ingredient spawner only spawns `Tomato, Cheese, Lettuce, Bun` (`src/ingredient/systems.rs:39`–`44`), while the recipe ingredients `Patty/Shell/GroundBeef/Crust/TomatoSauce` (specs 026/027) are never spawned anywhere. Specs 026/027 do explicitly defer placement and production ("Out of Scope"), so the code technically matches its specs — but to a reader (human or LLM) this looks like implemented behavior, and the pub API invites use. Dead `pub` surface plus specs saying "THE SYSTEM SHALL" is a trap.
*Fix*: either implement the pipeline, or mark it explicitly (spec cross-reference comment, `#[doc = "...not yet wired..."]`, or a feature flag) so its status is unambiguous.

**4. Never-read component/enum surface.**
- `Movement.direction` (`src/common/mod.rs:42`): written at every spawn (`src/main.rs`, `src/patron/systems.rs:437`), never read by any system.
- `common::Role::{Cook, Host}`: only `Role::Server` is ever constructed.
- `wages::Paid`: inserted/removed by `run_payday`, never read by any system — only tests assert its presence (`tests/wages.rs`, `tests/rent.rs`).
Each is a "what is this for?" trap; delete or document the intent.

### P2 — accuracy and clarity traps

**5. Actively false comment.** `src/patron/systems.rs:528`–`529` claims "Only update position if the bubble is actually visible (prevents jitter/movement for hidden bubbles)" — but the code contains no `Visibility` check; every bubble is repositioned every frame. A wrong comment is worse than none: LLMs (and humans) trust it and will "fix" code around it. Either implement the guard the comment describes or delete the comment. (The prior review flagged the wasted work; the comment has since been made to contradict the code.)

**6. `day_banner_system` rebuilds its text every frame.** `src/day/systems.rs:352` assigns `text.0 = intermission_banner_text(...)` unconditionally, while sibling UI systems guard writes with `if text.0 != expected` (`src/day/systems.rs:497`, `src/game_state.rs:93`). The guard pattern already exists in the codebase; apply it here for consistency (and to avoid per-frame `Text` dirtying).

**7. Inconsistent window-absence policy.** Four systems panic with `expect("Window not found")` (`src/patron/systems.rs:32`, `:92`, `:233`, `:376`; `src/main.rs:72`), while others fall back: `.unwrap_or(640.0)` (`src/worker/systems.rs:266`, `src/day/systems.rs:398`). Both are defensible (the harness inserts a fake window, so the panicking paths never run headless), but the split is undocumented — pick one policy and note it.

**8. Debug `println!` spam.** `src/patron/systems.rs:170`, `:733`, `:777` print mess-created, attraction, and queue-join events unconditionally. Persists from the 2026-12-21 review. Remove or gate behind a debug/verbose resource.

**9. God-functions with long parameter lists.** Clippy's `too_many_arguments` fires on six functions: `day_clock_system` (16 params, `src/day/systems.rs:114` — an in-code comment admits staying "under Bevy's param limit", and one param, `name_pool` at `src/day/systems.rs:130`, is never used), `patron_leaving_system` (13, `src/patron/systems.rs:74`), `day_close_patrons_system` (11, `src/day/systems.rs:378`), `handle_game_over_input` (9, `src/main.rs:375`), `patron_spawning_system` (8, `src/patron/systems.rs:365`), `food_spawner_system` (8, `src/food/systems.rs:12`). `day_clock_system` additionally couples time-keeping, rent, wages, and scene reset into one schedule point (it calls `pay_rent`/`run_payday` directly). Split into stages, or extract param structs; at minimum document the ordering contract the parameter lists imply.

**10. Game-over restart duplicates the scene.** `handle_game_over_input` (`src/main.rs:375`) despawns only the `GameOverScreen` and resets `Money`/`DayClock`/`DayPhase`/ledgers. When the state re-enters `LevelOne`, `spawn_initial_scene` runs again — but nothing despawns the previous game's patrons, workers, register, spawners, tables, or hatch, so the new game inherits stale entities. Compounding it: `reset_scene_system`'s `Local<u32> last_reset_day` (`src/day/systems.rs:246`, guarded at `:260`) persists across restarts while `DayClock.day` resets to 1, so the "already reset this day" gate can misfire on the new game's first day. The restart path has no test coverage. This is the clearest correctness risk found.

**11. `register_queue_system` is unbounded.** The queue extends left without a cap (`src/patron/systems.rs:768`–`818`; join threshold `dist < 150.0` at `:768`). Persists from the 2026-12-21 review. With the 12-patron cap it degrades gracefully, but there is no overflow policy (reject? despawn? wait?).

**12. Name pool fragility.** `src/common/name_pool.rs` holds a 200-name literal with ragged formatting (multiple names per line, inconsistent spacing); `active_names: HashSet` duplicates information already in `entity_to_name` values; `return_name`'s nested `if` is clippy-flagged as collapsible (`src/common/name_pool.rs:104`); and the exhaustion fallback `format!("Patron {}", rng.gen_range(0..100))` (`src/patron/systems.rs:454`; splash variant at `src/main.rs:361`) can silently collide. Persists from the prior review; the 12-patron cap makes exhaustion unlikely, but the collision is undetected.

### P3 — hygiene

**13. Inline gameplay magic numbers.** Nav constants were extracted (`src/common/nav.rs`), but gameplay numbers remain literals: join range `150.0` (`src/patron/systems.rs:768`), queue pitch `32.0 + spacing` (`:800`, `:818`, `:954`), attraction threshold `75.0` (`:710`), hunger `+5.0/s`, patience `-1.0/s`, order timer `3.0..8.0s`, meal-choice `0.75`, dwell `10.0..20.0s`, bubble duration `2.0s` repeated at `:266`, `:498`, `:510`, `:865`, offscreen exit `half_width + 100.0` repeated six times (`src/patron/systems.rs:177`, `:183`, `:191`, `:258`, `:397`; `src/worker/systems.rs:291`; `src/day/systems.rs:436`). Give them names in the owning module, as `nav.rs` already does.

**14. Module declared twice.** `src/lib.rs:4`–`20` re-declares every `pub mod` that `src/main.rs:3`–`19` declares privately; every new module requires editing both files (the `lib.rs` comment admits this). Since the lib crate already exists, `main.rs` could use `ten_top::` paths and drop the private mirror.

**15. Harness re-implements `pub` startup systems.** `tests/harness.rs` re-declares local `setup_day_clock` (`:232`), `init_rent` (`:309`), `init_food_spawner_timer` (`:305`), `init_ingredient_spawner_timer` (`:313`), `init_patron_spawner_timer` (`:228`) although `pub` equivalents exist (`src/day/systems.rs:37`, `src/rent/systems.rs:7`, `src/food/systems.rs:8`, `src/ingredient/systems.rs:10`, `src/patron/systems.rs:15`). Use the real ones — they are the behavior under test.

**16. Duplicated movement/bubble-follow logic.** `patron_movement_system` and `worker_movement_system` (`src/worker/systems.rs`) contain near-identical waypoint-following blocks; `thought_bubble_follow_system` and `speech_bubble_follow_system` duplicate the follow math with the `60.0` offset hardcoded twice (`src/patron/systems.rs:531`, `:658`). Extract a shared helper (e.g. `follow_path(pos, path, speed) -> Position` and `bubble_follow(owner, bubble, offset)`).

**17. `Cargo.toml` redundancy.** `bevy_sprite` and `bevy_state` (`Cargo.toml`) are listed separately although both are included in Bevy 0.20's default features — redundant direct deps that invite feature drift. `rand = "0.8"` is outdated (0.9 changes `gen_range`/`thread_rng` APIs); an upgrade is a mechanical migration but should be deliberate.

**18. Test-suite hygiene.**
- `spawn_patron`/`spawn_worker` are re-implemented with slightly different signatures across `tests/nav.rs`, `tests/day_time.rs`, `tests/trash_can.rs`, `tests/worker_delivery.rs`, `tests/rent.rs`, `tests/wages.rs` — extract into `tests/harness.rs`.
- `tests/wages.rs:178` `test_clock_shows_payday_warning` tests a feature that does not exist: it asserts literal arithmetic (`ledger.next_payday - 5 <= 2`) with no system under test, and its comment claims the warning "lives in day_clock_ui_system" — but `day_clock_ui_system` (`src/day/systems.rs`) contains no warning logic at all; it renders time only (which `tests/rent.rs:212` `test_clock_shows_time_only` correctly asserts). Either implement the warning or delete the test.
- Dead test helpers: `count_messes` (`tests/day_time.rs:112`) and `has_mess` (`tests/worker_delivery.rs:115`) are never called (both compiler-flagged); audit the other per-file helpers for the same.
- `tests/day_time.rs:175` `test_next_day_starts_when_empty` and `tests/day_time.rs:280` `test_next_day_resets_scene` overlap heavily.
- Clippy noise in tests: manual `RangeInclusive::contains` (`tests/nav.rs:1003`, `:1006`), collapsible `if`s (`tests/nav.rs:1058`, `:1098`), deref-after-reference (`tests/day_time.rs:699`; `tests/nav.rs:1139`, `:1166`; both graphics tests), `clone()` on `Copy` (`tests/rent.rs:58`), very complex types (both graphics tests). `cargo clippy --fix` clears most.

**19. Uncontrolled randomness forces step-heavy tests.** `rand::thread_rng()` is used at 13 sites in `src/` (name pool 1, day 1, food 1, ingredient 1, main 1, patron 5, worker 3) plus one in the harness itself (`tests/harness.rs:533`). The harness controls only `MessSpawnChance`, so order-timer, meal-choice, and dwell randomness cannot be pinned — tests resort to 600/3000-step polling loops (`tests/day_time.rs`, `tests/worker_delivery.rs`). A seeded `Rng` resource would let tests assert exact timing and shrink those loops.

**20. Untriaged clippy noise (~100 warnings, zero errors).** `cargo clippy --all-targets` exits 0 but emits ~52 warnings in `src/` and ~50 more across the 10 test targets. Breakdown by class: `too_many_arguments` ×6 (finding 9), dead code ×6 (findings 3–4, 18), unused imports ×7 (`EntityName`/`NamePool`/`Worker` at `src/wages/systems.rs:1`, `:2`, `:6`; test imports in `tests/nav.rs`, `tests/day_time.rs`), unused variables ×3 (`name_pool` `src/day/systems.rs:130`, `name` `src/patron/systems.rs:746`, `commands` `src/worker/systems.rs:356`), needless `mut` ×5, collapsible `if`s ×8, "very complex type" ×18 (mostly Bevy query tuples — idiomatic, but noisy), manual range checks ×3 (`src/common/nav.rs:122`, `src/table/mod.rs:27`), deref-after-reference ×22 (mostly `app.world()` in tests), `unwrap` after `is_some` ×2 (`src/worker/systems.rs:68`, `:210`), `clone` on `Copy` ×1 (`tests/rent.rs:58`), plus one-offs (`src/common/nav.rs:317` empty doc-comment line, `src/patron/systems.rs:346` index-in-loop, `:532` no-op `f32` cast). The prior review's two warnings have survived untouched for six days. A permanently noisy build hides real signals — for humans and for LLMs running checks. `cargo clippy --fix` clears most mechanically; the rest are covered by findings 3, 4, 9, and 18.

## Status of the 2026-12-21 findings

| Prior finding | Status | Evidence |
|:---|:---:|:---|
| `println!` debug spam | Persists | `src/patron/systems.rs:170`, `:733`, `:777` |
| Name-exhaustion collision fallback | Persists | `src/patron/systems.rs:454`, `src/main.rs:361` |
| `Despawning` → `name_cleanup_system` dead wiring | Fixed | `patron_leaving_system` and `run_payday` now insert `Despawning` |
| Magic numbers | Partial | `src/common/nav.rs` constants extracted; gameplay numbers still inline (finding 13) |
| "No test files" | Fixed | 11 test files, ~3,300 lines, spec-numbered |
| Pre-existing compiler warnings (unused `name`, unused `mut queue` in `src/patron/systems.rs`) | Persists (line numbers shifted) | unused `name` now at `src/patron/systems.rs:746` (`name_cleanup_system`), needless `mut queue` at `:792` (`register_queue_system`) |

## Test-suite assessment

Genuinely strong for a game of this size: deterministic manual time, direct state setup instead of waiting on timers, boundary tests (trash level exactly 80 vs 90, deposit cap at 100, fade clamps at 0.0/1.0), end-to-end delivery tests, and graphics tests that assert mesh bounds and material colors per kind. The weaknesses are the duplication and tautology listed in finding 18, plus two coverage gaps: the game-over → restart path (finding 10) is untested, and the window-absence paths (finding 7) are untestable by construction given the panic policy.

## Ranked recommendations

1. **P1** Unify scene construction and system wiring between `src/main.rs` and `tests/harness.rs` (shared builder/configurator). Highest leverage: removes the largest silent-drift surface.
2. **P1** Resolve the dead recipe/cutting-board pipeline: implement or explicitly mark as unwired (finding 3); delete `Movement.direction`, unused `Role` variants, and `wages::Paid` or document their purpose (finding 4).
3. **P2** Fix the false visibility comment (`src/patron/systems.rs:528`), guard the banner-text rebuild, unify window-absence handling, remove `println!` spam, split the six `too_many_arguments` god-functions, and design + test the game-over restart path (findings 5–10).
4. **P2** Cap or policy-ize `register_queue_system` overflow; tidy `name_pool.rs` formatting and the collision fallback (findings 11–12).
5. **P3** Extract gameplay constants; dedupe module declarations; use the `pub` startup systems in the harness; extract shared movement/bubble helpers; clean `Cargo.toml`; dedupe test spawn helpers, delete the tautological wages test and the dead helpers; `cargo clippy --fix` the warning noise; consider a seeded RNG resource (findings 13–20).

## Verification

Checks run after the final read (no source files were modified, so no behavior needed re-verification):

- `cargo clippy --all-targets`: exit 0 (warnings only, no errors) — ~52 warnings in `src/`, ~50 across the 10 test targets; class breakdown in finding 20. Notably confirms the dead-code items (findings 3–4) and the six `too_many_arguments` sites (finding 9).
- `cargo test` (full suite, `cargo test -j 2`): **green — 94 tests, 0 failures**, across all 11 integration targets and both unit-test/doc-test targets:

| Target | Tests | Result |
|:---|:---:|:---|
| `day_time` | 17 | ok |
| `nav` | 29 | ok |
| `rent` | 10 | ok |
| `trash_can` | 8 | ok |
| `wages` | 9 | ok |
| `spawners` | 7 | ok |
| `messes` | 6 | ok |
| `food_graphics` | 5 | ok |
| `worker_delivery` | 5 | ok |
| `ingredient_graphics` | 3 | ok |
| lib / main unit tests, doc-tests | 0 | ok (no `#[cfg(test)]` in `src/`) |

Note: an earlier full-suite attempt crashed mid-compile (`rustc` exited `0xc0000409` / `STATUS_STACK_BUFFER_OVERRUN` while linking the `rent` test target, with several `rlib format` errors). That was environment resource exhaustion, not a code defect: the machine has 31 GB RAM and cargo had launched 12 parallel Bevy debug links (~1 GB each); capping to `-j 2` made the whole suite compile and pass. The `rent` target — the one that crashed — passes 10/10 in the clean run.