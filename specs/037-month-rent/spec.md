# Specification: Month-Time & Rent

## Goal
Track months of 30 days. At the start of each month, rent of $200 is due;
if the restaurant cannot pay in full, the bank seizes it and the game
ends.

## Behavior
- WHEN the level starts THE SYSTEM SHALL hold a `RentLedger` resource:
  `next_rent_due: u32` (first rent due at the start of day 31), `rent:
  u32` ($200), `month: u32` (starting 1).
- WHEN a new day begins (`Closing` -> `Open` advance in `day_clock_system`)
  AND `clock.day >= next_rent_due` THE SYSTEM SHALL attempt to pay rent:
  if `Money.0 >= rent`, deduct it and set `next_rent_due += 30`, `month
  += 1`; otherwise set the state to `GameOver`, spawn a `GameOverScreen`
  UI showing "The bank has seized the restaurant", and stop all
  `LevelOne` systems.
- WHEN the state is `GameOver` THE SYSTEM SHALL run only the
  `GameOverScreen` display and the `handle_input` restart path: pressing
  any key returns to `TitleScreen` and resets `Money`, `DayClock`,
  `WageLedger`, and `RentLedger`.
- WHEN the HUD clock shows the day THE SYSTEM SHALL additionally show
  "Rent due in N days" when `next_rent_due - day <= 3`.
- WHEN rent is paid THE SYSTEM SHALL log the payment (no new UI node;
  the money counter already shows the balance).

## Edge Cases & Errors
- Money exactly `rent`: paid, money becomes 0, next rent due in 30 days.
- Money one less than `rent`: seized, no deduction.
- Rent due on day 31 with payday also due (day 7/14/21/28 are paydays;
  31 is not): paydays and rent use the same day-advance hook, rent
  first, then wages.
- A worker who would quit on the same day rent is seized: seizure takes
  precedence; workers are not paid.
- GameOver reset must restore `DayClock` to day 1 so the title screen
  is clean on restart.

## Out of Scope
- Rent increases, late fees, partial rent (decided: full or seizure).
- Month HUD beyond the rent-warning suffix on the day clock.
- Saving / scoring on game over.

## Testability
Headless harness (`tests/harness.rs`, `ManualDuration(1/60s)`), no window:
- `test_rent_paid_when_funded`: day advance to 31, `Money(200)`; assert
  `Money == 0`, `next_rent_due == 61`, `month == 2`, state stays
  `LevelOne`.
- `test_rent_seizes_when_short`: day advance to 31, `Money(199)`; assert
  state becomes `GameOver` and money is unchanged.
- `test_no_rent_before_due`: day advance to 30 does not deduct or change
  `next_rent_due`.
- `test_rent_before_wages_on_same_day`: day 31 advance with `Money(200)`
  and a worker — rent takes the money, worker quits (no wage paid).
- `test_rent_warning_in_clock`: `day_clock_ui_system` shows "Rent due in
  2 days" at day 29 with `next_rent_due = 31`.

## Decisions (answered 2026-12-24)
1. Month length: 30 days.
2. Rent: $200 per month.
3. Shortfall: bank seizes the restaurant (game over).
