use bevy::prelude::*;
use crate::patron::Craving;

#[derive(Component, Reflect, Clone, Debug)]
pub struct Food {
    pub craving: Craving,
}

pub fn craving_color(craving: Craving) -> Color {
    match craving {
        Craving::Taco => Color::srgb(1.0, 0.5, 0.0),
        Craving::Pizza => Color::srgb(1.0, 1.0, 0.0),
        Craving::Hamburger => Color::srgb(0.5, 0.2, 0.0),
        Craving::Fries => Color::srgb(1.0, 1.0, 0.5),
    }
}
