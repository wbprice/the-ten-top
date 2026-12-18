use bevy::prelude::*;
use crate::patron::Craving;

#[derive(Component, Reflect, Clone, Debug)]
pub struct Register {
    pub cravings: Vec<Craving>,
}
