# Specification: Interstital Food Ordering Level Defects

**Slug:** `051-purchase-ui-defects`

## Goal
Fix the purchase interstital's visual defects and make it
mouse-clickable: a gridded table with white-bordered cells,
left-aligned text, literal `+`/`-` buttons next to each price,
a total-cost label at the bottom, and a rounded "Start Day"
button underneath the table whose click starts the next scene
(deprecating any-key-to-start). Purchasing also decrements a
persistent dollar amount.

## Behavior
- WHEN the game enters `Shopping` THE SYSTEM SHALL render a
  gridded table: each ingredient row is a bordered flex
  container (white `BorderColor`, 1px `UiRect` border) with
  cells for label, quantity, price, and `+`/`-` buttons.
- All text SHALL be left-aligned (`TextLayout::justify(Justify::Left)`).
- WHEN the player clicks a row's `+`/`-` Button THE SYSTEM
  SHALL adjust that row's quantity by 1 (clamped at 0) and
  refresh the price/total texts. Keyboard `+`/`-` for the
  selected row also still works.
- At the bottom of the table THE SYSTEM SHALL show a total
  cost label ("Total: $X") that updates on every adjustment.
- A rounded "Start Day" `Button` SHALL appear underneath the
  table (rounded corners via `BorderRadius`, gray background).
- WHEN the player clicks "Start Day" (an `Activate` event) OR
  presses `Enter` THE SYSTEM SHALL lock in the choices,
  enter `Gameplay`, despawn the purchase UI, and apply the
  quantities to the `Cooler` (spec 049).
- WHEN "Start Day" is activated THE SYSTEM SHALL decrement
  the `Money` resource by the total cost
  (`saturating_sub`, so money never goes negative). Money
  persists between days: it is not reset at day boundaries
  (only on GameOver restart), so the decrement carries over
  to the next day.
- THE GAME'S STARTING AMOUNT SHALL BE $500 (`Money::default`
  returns 500).
- No other key starts the day from `Shopping` (the old
  any-key behavior is deprecated).

## Edge Cases & Errors
- Decreasing below 0 is a no-op (clamped).
- Clicking `+`/`-`/`Start Day` with no `Shopping` UI
  present is a no-op.
- Insufficient money: decrement saturates at 0; the day
  still starts (no starting balance is specified; `Money`
  starts at 0 in the harness and tests set it explicitly).
- `Activate` events require the `picking` feature; the
  `Button` widget is registered via `bevy_ui_widgets`. Headless
  tests simulate clicks by triggering `Activate` events
  directly / using `Enter` as the fallback.

## Out of Scope
- Persisting money across a GameOver restart (existing
  behavior resets `Money` on GameOver).
- Selecting rows by clicking on them (Digit1-4 selection
  remains).
- Deduction for quantities bought on days other than Start
  Day.

## Testability
In a new `tests/purchase_ui.rs` (extending `tests/purchase.rs`
helpers):

1. **Gridded table** — on `Shopping`, 4 `PurchaseRow` nodes
   each have `BorderColor` white and a 1px border; each row
   has 2 `PurchaseButton` nodes (`+` and `-`).
2. **Left-aligned text** — every `Text` under the purchase UI
   has `TextLayout.justify == Justify::Left`.
3. **+/- buttons** — triggering `Activate` on a row's `+`
   button increments that row; on `-` decrements (clamped at 0).
4. **Rounded Start Day** — the `PurchaseStartDay` node has
   `Button` and non-zero `BorderRadius`.
5. **Click starts day** — `Activate` on Start Day sets
   `NextState` to `Gameplay`, despawns the UI, and locks in.
6. **Money decrement** — with `Money(250)`, activating Start
   Day with the default $200 purchase leaves `Money(50)`.

## Decisions
1. **White-bordered grid**: rows are flex containers with
   `BorderColor::all(Color::WHITE)` and `border: UiRect::all(Val::Px(1.0))`.
2. **Left alignment**: `TextLayout::justify(Justify::Left)` on
   every purchase text.
3. **Real buttons**: `bevy_ui_widgets::Button` + `Activate`
   events, enabled by the `picking` feature. `Enter` remains
   the headless-testable Start Day path.
4. **Money decrement on Start Day**: `purchase_ui_system`
   deducts `total_cost` from `Money` (saturating) when locking
   in; `Money` is not reset at day boundaries.
5. **New `PurchaseButton { index, action }`** marker for the
   `+`/`-` buttons, registered in `PurchasePlugin`.
