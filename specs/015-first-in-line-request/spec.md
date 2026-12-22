# Specification: First-in-Line Request

## Goal
The patron at the front of a register queue (index 0) transitions from `Queuing` to `Ordering` and records a request for their craving. This is the first step toward serving food; consumption and leaving are out of scope.

## Behavior
- WHEN a patron is at the front of a `RegisterQueue` (`queue.queue[0]`) AND their state is `Queuing` AND they have arrived at their queue target (within 1.0 px of their `QueuePosition.target`, the same tolerance `patron_movement_system` uses) THE SYSTEM SHALL transition them to `Ordering`.
- WHEN a patron transitions to `Ordering` THE SYSTEM SHALL record their request as a `FoodRequest { craving }` component carrying their `Patron.craving`.
- WHEN a patron is at the front of the queue but has NOT yet arrived at their target THE SYSTEM SHALL keep them in `Queuing`.
- WHEN a patron is not at the front of the queue THE SYSTEM SHALL leave their state unchanged.
- WHEN a patron leaves `Ordering` (a future step) THE SYSTEM SHALL clear their `FoodRequest` component, following the `QueueVariance` clear-on-leave pattern.

## Edge Cases & Errors
- A queue with only one patron: the sole patron is the front; arrival check still applies.
- A queue whose front patron is already `Ordering`: no re-transition, no duplicate `FoodRequest`.
- `QueuePosition` missing on the front patron: do not transition (guard on `Option`).
- The front patron's `Patron.craving` is always valid (closed enum), so no error path is needed.

## Out of Scope
- Serving / despawning food on request.
- `Ordering` → `Dining` → `Leaving` transitions.
- Removing patrons from the queue when they order.
- Worker interaction.

## Design Decisions
- Component: `FoodRequest { pub craving: Craving }` in `src/patron/mod.rs`.
- System: `patron_ordering_system` in `src/patron/systems.rs`, gated to `LevelOne`.
- Arrival threshold: 1.0 px distance from `QueuePosition.target`, matching `patron_movement_system`'s `diff.length() > 1.0` cutoff.
