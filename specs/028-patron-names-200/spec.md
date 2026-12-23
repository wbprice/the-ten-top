# Specification: Patron Names to 200

## Goal
Expand the `NamePool` from 24 names to 200 unique names so patrons and
workers can be named without exhaustion as the scene grows.

## Behavior
- WHEN the `NamePool` is constructed THE SYSTEM SHALL hold exactly 200
  unique first names, preserving the existing ~70% American / ~30%
  diverse distribution (Japanese, Arabic, Hebrew, Indian) and the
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
- Changing the 70/30 distribution percentages beyond rounding.

## Decisions (answered 2026-12-23)
1. Generate the 200 names: keep the existing 24 (16 American, 8
   diverse) and add 140 American + 56 diverse (Japanese, Arabic,
   Hebrew, Indian), all distinct first names.
