# Specification: Waiting Queue

## Goal
When a patron places an order, they leave the ordering queue and join a separate waiting queue, taking a `Waiting` state. The waiting queue sits to the right of the register and stacks upward.

## Behavior
- WHEN a patron is in `Ordering` (with a `FoodRequest`) THE SYSTEM SHALL remove them from the `RegisterQueue` and append them to the register's `WaitingQueue`, and transition their state to `Waiting`.
- WHEN a patron is in the `WaitingQueue` THE SYSTEM SHALL assign them a waiting slot — first slot at (register.x + 64, register.y + 32), successive slots stepping up by 32 + waiting spacing — and move them there via `QueuePosition` / `PatronMovement.target`.
- WHEN a patron joins the `WaitingQueue` THE SYSTEM SHALL retain their `FoodRequest` until served (future step); it is not cleared on leaving `Ordering`.
- WHEN a patron is in `Waiting` THE SYSTEM SHALL render their thought-bubble background in a distinct color (purple, `Color::srgb(0.6, 0.0, 0.6)`), distinct from `Ordering` (cyan, `Color::srgb(0.0, 1.0, 1.0)`).

## Edge Cases & Errors
- Patron already in the waiting queue: no duplicate entry.
- `WaitingQueue` empty: no-op.
- Patron in `Ordering` without a `FoodRequest`: still moves (state is authoritative); a future serve step should guard on `FoodRequest`.
- Ordering queue empties after the front patron waits: the next patron becomes front and can order normally.

## Out of Scope
- Serving food to a waiting patron (`Waiting` → `Dining`).
- Removing a patron from the waiting queue on serve.
- Variance offsets on waiting slots.
- Worker interaction.

## Design Decisions
- `Waiting` is a new `PatronState` variant.
- `WaitingQueue { pub queue: Vec<Entity>, pub spacing: f32 }` is a separate component on the register entity, spawned alongside `RegisterQueue` (spacing 24.0).
- Waiting slots: x = register.x + 64.0, y = register.y + 32.0 + index * (32.0 + spacing) — a vertical stack to the right of the register.
- System: `patron_waiting_system` in `src/patron/systems.rs`, gated to `LevelOne`, run after `patron_ordering_system` so a patron can order and start waiting in the same frame.
