# Specification: Order-Taking Delay

## Goal
Taking an order takes between 3 and 8 seconds instead of being instant. A patron in `Ordering` carries an `OrderTimer`; they only join the waiting queue once the timer expires.

## Behavior
- WHEN the front patron of a `RegisterQueue` arrives at their queue target THE SYSTEM SHALL transition them to `Ordering`, insert a `FoodRequest`, and start an `OrderTimer` rolled randomly between 3.0 and 8.0 seconds (`TimerMode::Once`).
- WHEN an `Ordering` patron's `OrderTimer` expires THE SYSTEM SHALL remove the `OrderTimer`, allowing `patron_waiting_system` to move them into the `WaitingQueue` (state `Waiting`).
- WHEN a patron is in `Ordering` with an active `OrderTimer` THE SYSTEM SHALL keep them in the ordering queue (no waiting-queue move).
- WHEN a patron leaves `Ordering` before the timer expires (e.g. despawned) THE SYSTEM SHALL remove their `OrderTimer` component.

## Edge Cases & Errors
- `OrderTimer` missing on an `Ordering` patron: treated as expired (move to waiting queue) — the timer is always inserted on transition, so this is a defensive guard only.
- Front patron leaves the queue before the timer expires: `patron_ordering_system` only advances the front patron; non-front patrons stay in `Queuing`.
- Only one patron orders at a time per register, enforced by the front-patron check.

## Out of Scope
- Worker delivery of food.
- `Waiting` → `Dining` transitions.
- Money on order.

## Design Decisions
- No new `PatronState` variant: `Ordering` covers both the timed and completed phases.
- `OrderTimer(pub Timer)` is a per-patron component, mirroring `BubbleTimer`/`VisibilityTimer` (random duration, `TimerMode::Once`).
- `patron_ordering_system` handles arrival → `Ordering` + `OrderTimer` roll; a separate `order_timer_system` ticks the timer and removes it on expiry.
- `patron_waiting_system` only moves `Ordering` patrons that no longer have an `OrderTimer`.
