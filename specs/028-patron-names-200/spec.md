# Specification: Patron Names to 200

## Goal
Expand the `NamePool` from 24 names to 200 unique names so patrons and
workers can be named without exhaustion as the scene grows.

## Behavior
- WHEN the `NamePool` is constructed THE SYSTEM SHALL hold exactly 200
  unique first names, split half American / half international
  (Japanese, Arabic, Hebrew, Indian, Chinese, Thai), keeping the
  existing 24 names.
- WHEN a name is requested THE SYSTEM SHALL return a name that is not
  currently in use, as before (pop from `available_names`).
- WHEN a name is returned THE SYSTEM SHALL make it available again, as
  before.
- WHEN all 200 names are in use THE SYSTEM SHALL return `None` (same
  fallback as today; callers already handle it).

## Edge Cases & Errors
- Duplicate names are not allowed; the list must contain 200 distinct
  strings.
- The pool is still shuffled on construction, so order is not
  predictable by index.
- Name quality: names should be plausible first names; no generated
  filler like "Patron 42".

## Out of Scope
- Last names, full names, or name generation algorithms.
- Changing how names are displayed (`EntityName` rendering).
- Changing the half/half distribution beyond rounding.

## Decisions (answered 2026-12-23)
1. Generate the 200 names with a half American / half international
   mix (100 American + 100 international). Keep the existing 24 (16
   American, 8 international: 2 each of Japanese, Arabic, Hebrew,
   Indian) and add 84 American + 92 international — 15 more each for
   Japanese, Arabic, Hebrew, Indian (bringing each to 17), 16
   Chinese, 16 Thai. All 200 names distinct first names.
