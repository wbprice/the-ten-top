# Specification: Patience Runs Out — Walk Off

## Goal
Patrons waiting in line lose patience over time; when it reaches zero
they abandon the queue and walk off screen, despawning like a
post-meal `Leaving` patron.

## Behavior
- WHEN a patron is in `Queuing`, `Ordering`, or `Waiting` state THE
  SYSTEM SHALL decrease `patience` continuously (units: patience
  points per second, rate decided below) so a patron who is never
  served eventually reaches zero.
- WHEN `patience` reaches 0 in `Queuing`/`Ordering`/`Waiting` THE
  SYSTEM SHALL transition the patron to `Leaving` and give them a
  movement target outside the window, reusing the existing
  `patron_leaving_system` exit path (target `half_width + 100`,
  despawn at `x > half_width + 32` via `Despawning`).
- WHEN a patron leaves with patience expired THE SYSTEM SHALL remove
  them from the `RegisterQueue` and `WaitingQueue` they are in,
  remove `QueuePosition`/`QueueVariance`/`FoodRequest`/`OrderTimer`,
  and cancel any `Delivery`/`Serving` that references them, so the
  worker is freed and the food is not stranded on a dead patron.
- WHEN a patron is `Idle`, `SeekingRegister`, `Dining`, or `Leaving`
  THE SYSTEM SHALL NOT decrease their patience.

## Edge Cases & Errors
- Patience must never go below 0; the decrement clamps at zero and
  triggers the exit once.
- A patron in `Queuing` whose entry is removed from the queue must
  not be re-added by `register_queue_system` (state is `Leaving`,
  not `SeekingRegister`, so re-queueing is impossible).
- A patron in `Ordering` with an `OrderTimer`: the timer is removed
  on transition (defensive; `order_timer_system` also cleans up on
  state change).
- A worker already carrying food for a patron who just left: the
  delivery is cancelled (`Delivery` removed, `is_busy` reset via
  the existing cancel path in `worker_delivery_system` when the
  patron is no longer in the `WaitingQueue`).
- Patience is a `f32` starting at 50.0; the rate and any
  `Queuing`-only vs all-waiting-states scope are decided below.

## Out of Scope
- Patience display / UI for remaining patience.
- Patience recovery (e.g. eating restores patience).
- Patience affecting bubble color or other state.
- Different patience rates per craving or per queue position.
- Walking off the left edge or vertically.

## Decisions (answered 2026-12-23)
1. Scope: all waiting states — `Queuing`, `Ordering`, and `Waiting`.
2. Rate: 2 patience points per second (50 points = ~25s max wait).
3. Exit path: reuse `Leaving` + `patron_leaving_system` (right edge),
   consistent with 019.
