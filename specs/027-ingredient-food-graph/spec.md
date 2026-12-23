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
- WHEN a recipe matches THE SYSTEM SHALL consume the used ingredients
  from the board's `contents` and return the matching `Craving`. The
  actual production of a `Food` entity is a separate step; this spec
  defines the graph and the match function.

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

## Decisions (answered 2026-12-23)
1. Recipes (each exactly 3 ingredients, matching board capacity 3):
   - Hamburger: Patty, Cheese, Bun
   - Taco: Shell, GroundBeef, Cheese
   - Pizza: Crust, Cheese, TomatoSauce
   - Fries: no recipe yet (matches nothing).
   This expands `IngredientKind` with `Patty`, `Shell`, `GroundBeef`,
   `Crust`, and `TomatoSauce` (existing `Tomato`, `Cheese`, `Lettuce`,
   `Bun` are kept).
2. Matching consumes: a successful match removes the used
   ingredients from the board's `contents`.
