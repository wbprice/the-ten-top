# Tasks: Ingredient -> Food Graph

- [x] Task 1: `src/ingredient/mod.rs` — Add `Patty`, `Shell`, `GroundBeef`, `Crust`, `TomatoSauce` variants to `IngredientKind` and give each a placeholder color in `ingredient_color`. | Verify: `cargo check` passes.
- [ ] Task 2: Create `src/recipe/mod.rs` — `Recipe { craving: Craving, ingredients: Vec<IngredientKind> }` and a static `RECIPES` table: Hamburger = [Patty, Cheese, Bun], Taco = [Shell, GroundBeef, Cheese], Pizza = [Crust, Cheese, TomatoSauce], Fries = none. Declare `mod recipe;` in `src/main.rs`. | Verify: `cargo check` passes.
- [ ] Task 3: `src/recipe/mod.rs` — Implement `match_recipe(contents: &mut Vec<IngredientKind>) -> Option<Craving>`: find a recipe whose ingredients are a sub-multiset of `contents`, remove those ingredients, and return its craving. | Verify: `cargo check` passes.
- [ ] Task 4: Manual acceptance — Run `cargo run`. No visible change (the graph is only consulted by future production systems); build is clean. | Verify: manual.
- [ ] Task 5: `BACKLOG.md` — Check off "Create ingredient -> food graph so recipes can be performed". | Verify: `grep` shows the item checked.
