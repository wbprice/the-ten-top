# Specification: Money System

## Goal
Track total earnings and display them in the top left. Each completed
delivery earns $10, starting from $0.

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL initialize a `Money`
  resource to `0` and spawn a money counter UI (Text) anchored to the top
  left of the screen.
- WHEN a worker completes a delivery (patron reaches `Dining` in
  `worker_delivery_system`) THE SYSTEM SHALL add `10` to `Money`.
- WHEN `Money` changes THE SYSTEM SHALL update the counter text to
  `"$<amount>"` (e.g. `"$0"`, `"$10"`, `"$20"`).
- WHEN a delivery is cancelled THE SYSTEM SHALL NOT award money.

## Edge Cases & Errors
- Counter must update on the same frame as the delivery (no stale `$0`).
- Counter remains visible while in `LevelOne`; it is not shown on the title
  screen (spawned only on `OnEnter(LevelOne)`).
- No persistence across restarts — counter resets to `$0` on a new run.

## Out of Scope
- Per-food pricing (all orders are $10 for now).
- Spending money, shop, or score persistence.
- Display of money on patrons or workers.

## Open Questions (blocking)
1. Award $10 on delivery completion (patron -> `Dining`) — or on pickup?
2. Display format: `"$10"` vs `"10"` vs `"$10.00"`?
3. Should the counter show only on `LevelOne`, or stay on screen permanently?
