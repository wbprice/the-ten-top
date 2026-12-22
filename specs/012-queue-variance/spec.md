# Specification: Queue Position Variance

## Goal
Make queued patrons line up with small random positional variance instead of perfectly identical slots. Queue targets get a per-patron horizontal and vertical offset within a bounded range, assigned once when the patron joins the queue.

## Behavior
- WHEN a patron joins a `RegisterQueue` THE SYSTEM SHALL assign them a persistent variance offset: horizontal within ±8 px, vertical within ±8 px.
- WHEN computing a queued patron's `QueuePosition` THE SYSTEM SHALL add that patron's variance offset to the nominal slot position.
- WHEN a patron is already in the queue THE SYSTEM SHALL reuse their assigned offset; the target SHALL NOT change between frames except when their slot index changes.
- WHEN variance would push a patron past the midpoint between adjacent slots THE SYSTEM SHALL clamp the offset so queue order is preserved and patrons do not overlap.

## Edge Cases & Errors
- A patron leaving the queue SHALL have their variance offset cleared, so a later rejoin rolls a fresh offset.
- Empty queue: no targets computed, no offsets assigned (unchanged behavior).
- Variance offset is only applied while `Queuing`; `Ordering` patrons use their slot target unchanged.

## Out of Scope
- Changing the queue direction or spacing model.
- Collision avoidance between moving patrons outside the queue.
- Variance in movement speed or animation.

## Design Decisions
- Variance range: ±8 px on both axes (half-spacing is 28 px, so clamping never triggers at this range).
- Stability: offset assigned once at queue join, stored on the patron, reused while queued.
- Guard: offsets are clamped to half the slot pitch so order is preserved.
