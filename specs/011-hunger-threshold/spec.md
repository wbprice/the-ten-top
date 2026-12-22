# Specification: Hunger Threshold Gate for Patron Attraction

## Goal
Gate the `Idle → SeekingRegister` transition on a hunger threshold so patrons only seek a register once hungry enough. Hunger currently never changes (fixed at 50 at spawn), so this feature also gives hunger a time-based gain while Idle, making the gate meaningful.

## Behavior (EARS)

- WHEN a patron is in `Idle` state THE SYSTEM SHALL increase their `hunger` by 5 per second.
- WHEN a patron in `Idle` has `hunger` at or above the threshold (75) AND a register with a matching craving exists within range THE SYSTEM SHALL transition the patron to `SeekingRegister` and set their movement target to the register.
- WHEN a patron in `Idle` has `hunger` below the threshold (75) THE SYSTEM SHALL NOT transition the patron to `SeekingRegister`, even if a matching register is in range.
- WHEN a patron has `hunger` at or above the threshold THE SYSTEM SHALL stop increasing their hunger (cap at 100).
- WHEN a patron is not in `Idle` THE SYSTEM SHALL NOT increase their hunger.

## Edge Cases & Errors

- A patron already above the threshold at spawn (e.g. if initial hunger is changed) SHALL be treated as hungry immediately and gated normally.
- `hunger` is stored as a `float`; the gain SHALL cap at 100.0 (no per-patron timers).
- A patron with `hunger` above the threshold but no matching craving register in range SHALL remain in `Idle` (unchanged from current behavior).
- The gain system SHALL run in the same state gate as the attraction system (`LevelOne`).

## Out of Scope

- Hunger decrease or satisfaction (e.g. after dining) — no dining behavior exists yet.
- Hunger effects on other states (Queuing, Ordering, Leaving).
- Hunger display or UI.
- Hunger-based movement speed or patience changes.
- Configurability of the threshold or rate (constants, not resources).

## Design Decisions

- Threshold: 75 (spawn value 50, so ~5s of Idle hunger gain before seeking).
- Gain rate: +5/sec, applied continuously while `Idle`.
- Cap: 100 (no overflow, no overshoot behavior).
- The hunger gain lives in a single system `hunger_gain_system` that accumulates hunger continuously (`5.0 * dt`) for `Idle` patrons; the threshold check lives in the existing `patron_attraction_system`.
