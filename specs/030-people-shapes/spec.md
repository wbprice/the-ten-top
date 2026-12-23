# Specification: People-Shaped Characters

## Goal
Replace the single-rectangle placeholders for patrons and workers with
people-shaped figures: a distinct head and body, so characters read as
people rather than colored blocks.

## Behavior
- WHEN a patron or worker entity is spawned THE SYSTEM SHALL render
  them as two child meshes: a circular head above a rectangular body,
  parented to the character entity so they move with it.
- WHEN a patron is rendered THE SYSTEM SHALL use red for both head
  and body (matching the current patron color).
- WHEN a worker is rendered THE SYSTEM SHALL use blue for both head
  and body (matching the current worker color).
- WHEN a character moves THE SYSTEM SHALL keep the head and body
  positioned relative to the character origin (head above body), with
  no drift or independent motion.

## Edge Cases & Errors
- The character entity's existing `Position` / `Transform` and
  `Dimensions` (32x64) remain the hitbox / movement anchor; children
  are purely visual.
- The body mesh replaces the current single rectangle; no duplicate
  rectangle may remain on the character entity.
- Bubbles and name text are unaffected and continue to follow the
  character entity.

## Out of Scope
- Distinct head/body colors or clothing.
- Arms, legs, or facing direction.
- Animation (walking, idle bob).
- Carried food rendering changes.
- Character graphics beyond placeholder head/body shapes.

## Decisions (answered 2026-12-23)
1. Proportions: head circle radius 16 at y = +18, body rectangle
   32x36 centered at y = -10 — total height 64, matching the
   current `Dimensions`.
2. Implementation: two child meshes (`Circle` + `Rectangle`)
   parented to the character entity via `with_children`.
3. Same head/body template for patrons and workers; color only
   (red patrons, blue workers).
