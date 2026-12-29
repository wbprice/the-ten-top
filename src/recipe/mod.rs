//! Recipe data model for the ingredient → dish pipeline.
//!
//! **Status: intentionally unwired.** Specs 026/027 define this data
//! model (each recipe is exactly 3 ingredients, matching the cutting
//! board's capacity of 3 — spec 027 decision 1) but explicitly defer
//! the behavior that would use it: spec 026 "Out of Scope" lists
//! "Recipe matching or food creation (spec 027)", and spec 027 defers
//! "Workers placing ingredients on boards or producing food", noting
//! the graph "is consulted only by future production systems".
//!
//! So no system constructs a `Recipe` or calls `match_recipe` yet.
//! The items are kept, not deleted, so the specified shape stays
//! reviewable; when the future production systems land, `match_recipe`
//! is the intended matching entry point. Do not wire these up without
//! a spec change — the deferral is deliberate.

use crate::ingredient::IngredientKind;
use crate::patron::Craving;

/// A dish's recipe: the craving it satisfies plus its ingredients.
/// Unwired pending spec 026/027 production systems — see module docs.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub craving: Craving,
    pub ingredients: &'static [IngredientKind],
}

/// The recipes, each exactly 3 ingredients (spec 026/027 decision 1).
/// Unwired — see module docs.
#[allow(dead_code)]
pub const RECIPES: &[Recipe] = &[
    Recipe {
        craving: Craving::Hamburger,
        ingredients: &[
            IngredientKind::Patty,
            IngredientKind::Cheese,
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

/// Matches a cutting board's contents against `RECIPES`, consuming
/// one occurrence of each required ingredient on match. Unwired —
/// see module docs.
#[allow(dead_code)]
pub fn match_recipe(contents: &mut Vec<IngredientKind>) -> Option<Craving> {
    for recipe in RECIPES {
        if !recipe
            .ingredients
            .iter()
            .all(|need| contents.contains(need))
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
