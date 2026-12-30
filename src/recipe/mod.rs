//! Recipe data model for the ingredient → dish pipeline.
//!
//! Specs 026/027 define this data model (each recipe is exactly 3
//! ingredients, matching the plate's capacity of 3). Spec 044 makes
//! the plate the assembly surface: `Hamburger` now requires
//! processed ingredients (`CookedPatty` + `SlicedTomato` + `Bun`),
//! resolved by the plate's `Placing` task. `match_recipe` is the
//! matching entry point: it treats contents as a multiset, requires
//! at least the required count of each kind (extras allowed), and
//! consumes one occurrence of each required ingredient on a match.
//! The cutting board keeps its own role as the exchange station
//! (spec 045); it no longer assembles food.

use crate::ingredient::IngredientKind;
use crate::patron::Craving;

/// A dish's recipe: the craving it satisfies plus its ingredients.
/// See module docs.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub craving: Craving,
    pub ingredients: &'static [IngredientKind],
}

/// The recipes, each exactly 3 ingredients except the cheeseburger
/// (spec 026/027 decision 1, spec 049). `Hamburger` uses processed
/// ingredients (spec 044). Cheeseburger is listed first so a
/// 4-ingredient plate matches it before the plain hamburger.
#[allow(dead_code)]
pub const RECIPES: &[Recipe] = &[
    // Cheeseburger: a regular hamburger with cheese (spec 049).
    // 4 ingredients — the plate capacity is 4.
    Recipe {
        craving: Craving::Cheeseburger,
        ingredients: &[
            IngredientKind::CookedPatty,
            IngredientKind::SlicedTomato,
            IngredientKind::Bun,
            IngredientKind::Cheese,
        ],
    },
    Recipe {
        craving: Craving::Hamburger,
        ingredients: &[
            IngredientKind::CookedPatty,
            IngredientKind::SlicedTomato,
            IngredientKind::Bun,
        ],
    },
    Recipe {
        craving: Craving::Taco,
        ingredients: &[
            IngredientKind::Shell,
            IngredientKind::GroundBeef,
            IngredientKind::Cheese,
        ],
    },
    Recipe {
        craving: Craving::Pizza,
        ingredients: &[
            IngredientKind::Crust,
            IngredientKind::Cheese,
            IngredientKind::TomatoSauce,
        ],
    },
];

/// Matches a plate's contents against `RECIPES`, consuming one
/// occurrence of each required ingredient on match. Contents are a
/// multiset: a recipe requiring two of the same kind needs two
/// copies present.
#[allow(dead_code)]
pub fn match_recipe(contents: &mut Vec<IngredientKind>) -> Option<Craving> {
    for recipe in RECIPES {
        // Multiset check: each kind must appear at least as many
        // times as the recipe requires it.
        let mut required: Vec<(IngredientKind, usize)> = Vec::new();
        for need in recipe.ingredients {
            if let Some(entry) = required.iter_mut().find(|(kind, _)| *kind == *need) {
                entry.1 += 1;
            } else {
                required.push((*need, 1));
            }
        }
        if !required
            .iter()
            .all(|(need, count)| contents.iter().filter(|k| *k == need).count() >= *count)
        {
            continue;
        }
        // Consume one occurrence of each required ingredient.
        for need in recipe.ingredients {
            if let Some(pos) = contents.iter().position(|k| k == need) {
                contents.remove(pos);
            }
        }
        return Some(recipe.craving);
    }
    None
}
