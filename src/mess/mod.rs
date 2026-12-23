use bevy::prelude::*;

#[derive(Component, Reflect, Clone, Debug, Default)]
pub struct Mess {
    pub claimed: bool,
}
