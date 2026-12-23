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
