# Specification: Wage System

## Goal
Pay workers $25 each every 7 days. A worker who cannot be paid in full
quits and despawns; workers who can be paid are paid in full.

## Behavior
- WHEN the level starts THE SYSTEM SHALL hold a `WageLedger` resource:
  `next_payday: u32` (first payday is day 7), `wage: u32` ($25).
- WHEN a new day begins (the `Closing` -> `Open` transition in
  `day_clock_system`) AND `clock.day >= next_payday` THE SYSTEM SHALL
  run the payday: iterate workers in entity order; while
  `Money.0 >= wage` pay in full (`Money.0 -= wage`, insert `Paid` marker
  on that worker); the first worker that cannot be paid in full quits:
  remove their `Delivery`/`Serving`/`Cleaning`/`TakingOut`, return their
  name to the `NamePool`, despawn them, and every remaining worker quits
  the same way. Then set `next_payday += 7` (payday passes whether or
  not anyone was paid).
- WHEN a worker quits THE SYSTEM SHALL clear any queue/assignment state
  so the `WaitingQueue`/`RegisterQueue` never reference a dead entity
  (same cleanup as `patron_patience_system`).
- WHEN the HUD clock shows the day THE SYSTEM SHALL additionally show
  "Payday in N days" when `next_payday - day <= 2` (no new UI node; the
  `DayClockText` line gains a suffix).
- WHEN a worker has been paid THE SYSTEM SHALL mark them with a `Paid`
  component so the next payday is not double-counted if the system is
  stepped twice in one day (payday is a one-shot on day advance only).

## Edge Cases & Errors
- Money exactly `wage`: worker is paid, money becomes 0.
- Money one less than `wage`: worker quits, money unchanged.
- No workers: payday just advances `next_payday`.
- Day advance while `Closing` (no workers home yet): payday must wait
  until the day actually advances (same gate as the existing
  `Closing` -> `Open` transition), not fire on `Closing` entry.
- Payday on day 7 with 2 workers and $25: both paid, $50 spent.
- A worker quitting mid-`Delivery`: food stays at the spawner, same as
  a cancelled delivery.

## Out of Scope
- Rent / month-time (separate spec, 037).
- Hiring new workers after quits (no hire UI yet).
- Owner exemption — all workers are paid equally (decided).
- Wage increases, tips, satisfaction (design doc only).

## Testability
Headless harness (`tests/harness.rs`, `ManualDuration(1/60s)`), no window:
- `test_payday_pays_all_when_funded`: `Money(50)`, `next_payday=7`,
  advance day to 7 with two workers; assert both get `Paid`, `Money == 0`,
  `next_payday == 14`.
- `test_payday_partial_shortfall`: `Money(25)`, two workers; assert
  first worker paid, second despawned, `Money == 0`, `next_payday == 14`.
- `test_payday_no_funds`: `Money(10)`; both workers quit, `Money == 10`.
- `test_no_payday_before_day`: day 6 advance does not pay or advance
  `next_payday`.
- `test_payday_clears_assignments`: worker with `Delivery` quits and
  `Delivery` is removed.
- `test_clock_shows_payday_warning`: `format_clock` with
  `next_payday=7, day=5` renders `Payday in 2 days`.

## Decisions (answered 2026-12-24)
1. Wage: $25 per worker, every 7 days.
2. All workers paid equally (no owner exemption).
3. Shortfall: pay workers in order while affordable in full; unpaid
   workers quit (despawn). Partial payment is never made.
