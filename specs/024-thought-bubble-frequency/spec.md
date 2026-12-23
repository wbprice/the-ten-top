# Specification: Thought Bubbles Half as Frequent

## Goal
Thought bubbles appear roughly half as often as they currently do, so
patrons' craving icons are less distracting while still periodic.

## Behavior
- WHEN a patron is spawned THE SYSTEM SHALL assign an initial thought
  bubble timer with a duration drawn from 6.0 to 14.0 seconds (double
  the current 3.0 to 7.0 range).
- WHEN a patron's thought bubble timer expires and a new bubble is
  shown THE SYSTEM SHALL reset the timer with a new duration drawn
  from 6.0 to 14.0 seconds.
- WHEN a thought bubble is visible THE SYSTEM SHALL remain visible
  for exactly 2 seconds, unchanged.

## Edge Cases & Errors
- A patron whose timer was set under the old range keeps that duration
  until it next resets; only newly drawn durations use the new range.
  No migration of existing timers is needed.
- The range is doubled, not shifted: the minimum and maximum both
  double, so average frequency halves while the spread is preserved.

## Out of Scope
- Changing bubble visibility duration, bounce, or rendering.
- Speech bubbles (spec 022).
- Per-patron or hunger-dependent frequency.

## Blocking Questions
1. Halve frequency by doubling the interval range (6.0..14.0) — the
   simplest change — or by showing a bubble only every other timer
   expiry (skip one cycle in two)?
