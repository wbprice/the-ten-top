use bevy::prelude::*;
use crate::common::Role;
use crate::patron::Craving;

pub mod systems;

#[derive(Component, Reflect, Clone, Debug)]
pub struct Worker {
    pub role: Role,
    pub is_busy: bool,
    pub home: Vec2,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Delivery {
    pub food: Entity,
    pub patron: Entity,
    pub carried: bool,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Cleaning {
    pub mess: Entity,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Serving {
    pub patron: Entity,
    pub craving: Craving,
}


