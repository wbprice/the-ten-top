# Specification: Food Entity

## Goal
Introduce a first-class food entity representing one item of a given craving. Food entities are 32×32 and visually distinguishable by craving, forming the basis for the food spawner and first-in-line requests.

## Behavior
- WHEN a food entity is spawned THE SYSTEM SHALL attach a `Food` component carrying its `Craving`.
- WHEN a food entity is spawned THE SYSTEM SHALL render it as a 32×32 placeholder rectangle whose color uniquely identifies its craving.
- WHEN a food entity is spawned THE SYSTEM SHALL give it a `Position` and `Dimensions` of 32×32, matching the rest of the scene.
- WHEN the `Food` component is registered THE SYSTEM SHALL reflect it for inspection (same pattern as `Patron` and `Register`).

## Edge Cases & Errors
- Invalid craving values are impossible: `Craving` is a closed enum (`Taco`, `Pizza`, `Hamburger`, `Fries`), one variant per food entity.
- Spawning the same craving twice is allowed; identity is by entity, not by type.
- No lifetime or consumption behavior in this spec (the spawner and request systems handle that).

## Out of Scope
- Food spawner (timing, single-item limit, 48×48 area).
- First-in-line patron requesting food.
- Eating / hunger reduction after food is served.
- Sprite textures — placeholder rectangles only.

## Design Decisions
- Module: `src/food/mod.rs`, mirroring `src/register/mod.rs` / `src/patron/mod.rs`.
- Component: `Food { pub craving: Craving }`.
- Distinct placeholder color per craving. The colors SHALL match the existing craving colors in `thought_bubble_render_system` (`src/patron/systems.rs:185-190`), so food and thought bubbles stay consistent:
  - Taco: `Color::srgb(1.0, 0.5, 0.0)`
  - Pizza: `Color::srgb(1.0, 1.0, 0.0)`
  - Hamburger: `Color::srgb(0.5, 0.2, 0.0)`
  - Fries: `Color::srgb(1.0, 1.0, 0.5)`
- The color mapping SHOULD be extracted into a shared helper (`craving_color(Craving)`) used by both the thought-bubble icon and the food entity, so the two can never drift.
