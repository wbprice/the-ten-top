# Tasks: Ingredient Purchasing

Ordered checklist; each task ships with its test first where the
behavior is testable. Task 2 is a stub enabler so Task 3's tests
compile red. Scene-test helpers follow `tests/griddle.rs`
(`harness::build_app`, direct entity spawns). Keys are simulated
via `ButtonInput<KeyCode>::press`.

- [x] Task 1: `src/purchase/mod.rs` (new), `src/lib.rs`,
  `src/main.rs`, `src/game_state.rs` — `Shopping` state;
  `PurchaseState { quantities: [u32; 4], unit_cost: u32,
  selected: usize }` resource (default 50 each, $1, selected 0);
  pure helpers `default_quantities()`, `total_cost`,
  `adjust`; `PurchasePlugin` registers the resource and state
  systems (stub UI). | Test: — (type enabler) | Verify:
  `cargo check`.
- [x] Task 2: `src/purchase/systems.rs` (new),
  `src/purchase/mod.rs`, `src/main.rs`, `tests/harness.rs` —
  stub `purchase_ui_system` (no-op); `Shopping` entry spawns
  the purchase UI (rows for Patty/Bun/Tomato/Cheese, total,
  Start Day button); `PurchasePlugin` registers it; harness
  registers `PurchaseState`. | Test: — (stub enabler) |
  Verify: `cargo check`.
- [x] Task 3: `tests/purchase.rs` (new) — harness tests
  (system added ungated): `test_default_quantities_and_total`,
  `test_adjust_clamps_at_zero`, `test_ui_spawned_on_shopping`,
  `test_key_adjust_updates_total`, `test_start_day_enters_level_one`
  (cooler stock = purchased quantities). Must fail first (stub
  does nothing). | Test: the five named tests | Verify:
  `cargo test --test purchase` (red).
- [x] Task 4: `src/purchase/systems.rs` — implement
  `purchase_ui_system`: `1`–`4` select, `+`/`-` adjust the
  selected row (clamp at 0), refresh quantity/cost/total
  texts; `Enter` sets `NextState(Gameplay)`, despawns the
  purchase UI, and applies quantities to the `Cooler` on
  `Gameplay` entry. | Test: Task 3 tests | Verify:
  `cargo test --test purchase`.
- [x] Task 5: `src/recipe/mod.rs`, `src/patron/mod.rs`,
  `src/plate/mod.rs`, `tests/plate.rs` — add
  `Craving::Cheeseburger` and the 4-ingredient cheeseburger
  recipe; plate capacity 3 → 4; `match_recipe` returns
  `Cheeseburger` for `[CookedPatty, SlicedTomato, Bun, Cheese]`.
  | Test: Task 3 includes cheeseburger match | Verify:
  `cargo test --test plate --test purchase`.
- [x] Task 6: `BACKLOG.md` — check off "The player buys
  ingredients to be used by the workers before the day starts"
  and its sub-items (patties/buns/tomatoes/cheese, cheeseburger
  recipe, interstital table, +/- keys, default 50, cost
  labels, total, Start Day lock-in). | Test: — | Verify:
  `grep -n -E '\[.\] (The player buys|The starting ingredients|The
  only food)' BACKLOG.md` — check the purchasing lines `[x]`.

Acceptance (Step 4): `cargo fmt`, `cargo clippy`, full
`cargo test --jobs 1` green with no window; then merge
`feature/049-purchasing` into `main`.
