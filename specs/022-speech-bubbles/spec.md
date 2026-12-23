# Specification: Speech Bubbles

## Goal
Show a conversation when a patron orders: the patron asks for their craving
with a question mark, and the worker answers with the craving and an OK mark.

## Behavior
- WHEN a patron transitions to `Ordering` (in `patron_ordering_system`) THE
  SYSTEM SHALL spawn a speech bubble above the patron showing the craving
  icon plus a `?` mark.
- WHEN the patron's `OrderTimer` finishes (patron moves to `Waiting` in
  `patron_waiting_system`) THE SYSTEM SHALL show a speech bubble above the
  first available worker showing the same craving icon plus an `OK` mark.
- WHEN either speech bubble has been visible for 2 seconds THE SYSTEM SHALL
  hide it (reuse the `VisibilityTimer` + `thought_bubble_visibility_system`
  pattern).

## Edge Cases & Errors
- No worker available at order completion: the worker bubble is skipped
  (no crash, no stale bubble).
- Patron despawns while a bubble is visible: the bubble follows the owner
  only while the owner exists; despawn the bubble when the owner is gone
  (reuse `thought_bubble_follow_system` guard).
- Multiple patrons ordering at once: each gets their own bubble; bubbles do
  not share state.
- Speech bubbles do not replace thought bubbles; both may be visible at the
  same time.

## Out of Scope
- Speech bubbles for other conversations (greetings, thanks, etc.).
- Worker movement toward the register to speak.

## Decisions (answered 2026-12-22)
1. Render `?` / `OK` as `Text2d` beside the craving icon (true to backlog).
2. Worker responds when the `OrderTimer` finishes (patron -> `Waiting`).
3. Patron bubble is brief: visible 2s at order start, not the full timer.
