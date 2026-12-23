use crate::ingredient::IngredientKind;
use crate::patron::Craving;

#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub craving: Craving,
    pub ingredients: &'static [IngredientKind],
}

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

pub fn match_recipe(contents: &mut Vec<IngredientKind>) -> Option<Craving> {
    for recipe in RECIPES {
        if !recipe.ingredients.iter().all(|need| contents.contains(need)) {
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
