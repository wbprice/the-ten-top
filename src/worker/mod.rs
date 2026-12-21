use bevy::prelude::*;
use crate::common::Role;

#[derive(Component, Reflect, Clone, Debug)]
pub struct Worker {
    pub role: Role,
    pub is_busy: bool,
}


