use bevy::prelude::*;
use crate::common::Role;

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


