# Specification: Ingredient Purchasing

**Slug:** `049-purchasing`

## Goal
The player buys ingredients to be used by the workers before the
day starts: an interstital screen with a table of numerical
inputs for hamburger patties, buns, tomatoes, and cheese
(default 50 each, $1 each), adjustable with `+`/`-` keys, and a
"Start Day" button that locks in the choices and adds the
quantities to the cooler. A cheeseburger recipe (hamburger plus
cheese) is added.

## Behavior
- WHEN the player presses any key on the title screen THE
  SYSTEM SHALL enter the new `Shopping` game state instead of
  `LevelOne`; the title screen despawns on `Shopping` entry.
- WHILE in `Shopping` THE SYSTEM SHALL show a purchase table:
  one row per ingredient (Hamburger Patty, Bun, Tomato,
  Cheese), each with a quantity display, a `$` cost label
  (`quantity * $1`), a "Total" line, and a "Start Day" button
  at the bottom.
- WHEN the player presses `1`–`4` THE SYSTEM SHALL select that
  ingredient row; `+`/`-` adjust the selected row's quantity by
  1 (never below 0); the total cost updates.
- WHEN the player presses `Enter` (the "Start Day" action) THE
  SYSTEM SHALL enter `LevelOne`, despawn the purchase UI, and
  set the `Cooler` stock to the purchased quantities (Patty,
  Bun, Tomato, Cheese in that order).
- The default quantity for every ingredient is 50 and the unit
  cost is $1, so the initial total is $200.
- A `Cheeseburger` recipe is added: `CookedPatty` +
  `SlicedTomato` + `Bun` + `Cheese` (4 ingredients), satisfied
  by `Craving::Cheeseburger`; `Plate` capacity becomes 4.

## Edge Cases & Errors
- Decreasing below 0 is a no-op (quantity clamps at 0).
- `Shopping` systems do not run outside `Shopping`; pressing
  keys during `LevelOne` does nothing (gated by state).
- Pressing `Enter` with all quantities at 0 is allowed — the
  cooler stock is empty and the day still starts.
- Cheeseburger requires 4 slots; `Plate::place` allows up to
  capacity 4, and `match_recipe` matches the 4-ingredient
  cheeseburger multiset.

## Out of Scope
- Mouse clicking on the `+`/`-`/`Start Day` buttons (keyboard
  is the input path; no picking feature is enabled).
- Deducting `Money` for purchases (no starting balance is
  specified; cost is displayed only).
- Repeating the purchase screen between days (next day starts
  from `Announce` as today).
- `Craving::Cheeseburger` patron orders (patrons only want
  hamburgers, spec 048) — the recipe is matchable on the
  plate only.

## Testability
All behaviors are automated through the headless harness
(`tests/harness.rs`: `MinimalPlugins` + fake `Window` +
`ManualDuration(1/60s)`). Keys are simulated via
`ButtonInput<KeyCode>::press` (inserted manually in tests).
In a new `tests/purchase.rs`:

1. **Pure helpers** — `default_quantities()` is all 50;
   `total_cost` sums quantity * $1; `adjust` increments /
   decrements the selected row, clamping at 0.
2. **UI spawn** — entering `Shopping` spawns a `PurchaseUI`
   root with 4 ingredient rows and a "Start Day" node.
3. **Key adjustment** — pressing `1` then `+` increments
   patties to 51 and updates the total display.
4. **Start Day** — pressing `Enter` sets `NextState` to
   `LevelOne`, despawns the purchase UI, and the cooler stock
   equals the purchased quantities.
5. **Cheeseburger** — `match_recipe` on
   `[CookedPatty, SlicedTomato, Bun, Cheese]` returns
   `Some(Craving::Cheeseburger)`; plate capacity is 4.

## Decisions
1. **New `Shopping` state**: `TitleScreen` any-key goes to
   `Shopping` instead of `LevelOne`; `Shopping` Enter goes to
   `LevelOne`. Title despawn moves to `Shopping` entry.
2. **Keyboard input**: `1`–`4` select, `+`/`-` adjust,
   `Enter` starts the day. No picking feature is enabled, so
   mouse clicks on buttons are out of scope; the Start Day
   button is a UI node that Enter activates.
3. **Cooler stock on entry**: an `OnEnter(LevelOne)` system in
   `purchase` applies `PurchaseState` quantities to the
   `Cooler` entity (spawned by `spawn_initial_scene`).
4. **Cheeseburger = 4 ingredients**: plate capacity 3 → 4;
   `Plate::place` and plate tests updated accordingly.
5. **New `src/purchase/` module** (`PurchaseState`, pure
   helpers, `PurchasePlugin`, UI systems), declared in
   `src/lib.rs` and `src/main.rs`, registered in the harness
   — mirroring `cutting_board` / `griddle`.
