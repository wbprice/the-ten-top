# Specification: Ingredient -> Food Graph

## Goal
Define the recipe graph mapping ingredient combinations to food cravings,
so a cutting board's contents can be matched against recipes to produce
a specific food item.

## Behavior
- WHEN the game starts THE SYSTEM SHALL provide a static recipe table
  mapping each `Craving` to the multiset of `IngredientKind`s required
  to make it (e.g. `Hamburger` requires `Bun`, `Cheese`, and one more).
- WHEN a cutting board's `contents` is checked against a recipe THE
  SYSTEM SHALL match when the contents contain at least the required
  ingredients (extras allowed), treating `contents` as a multiset.
- WHEN a recipe matches THE SYSTEM SHALL be able to produce a `Food`
  entity of that craving (the actual production step is a separate
  system; this spec defines the graph and the match function).

## Edge Cases & Errors
- A board with fewer ingredients than a recipe requires does not match
  that recipe.
- Duplicates matter: a recipe requiring two of the same kind needs two
  copies in `contents`.
- No recipe matches a board whose contents are empty.

## Out of Scope
- Workers placing ingredients on boards or producing food.
- Changing existing `Food` spawning (the food spawner still spawns
  food directly; this graph is consulted only by future production
  systems).
- Recipe pricing / money values per food.

## Blocking Questions
1. What are the recipes? The ingredient set is `Tomato`, `Cheese`,
   `Lettuce`, `Bun` (4 kinds) and the cravings are `Taco`, `Pizza`,
   `Hamburger`, `Fries`. Proposed defaults:
   - Hamburger: Bun, Cheese, Tomato (3)
   - Taco: Tomato, Lettuce, Bun (3)
   - Pizza: Cheese, Tomato, Bun (3)
   - Fries: (no ingredients — or requires nothing; Fries is a side)
   Are these acceptable, or should recipes differ / all require exactly
   3 ingredients (matching board capacity)?
2. Should a match consume the used ingredients from the board, or
   leave them in place (matching only)?
