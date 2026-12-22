use bevy::prelude::*;
use crate::patron::Craving;

#[derive(Component, Reflect, Clone, Debug)]
pub struct Register {
    pub cravings: Vec<Craving>,
}
#[derive(Component, Reflect, Clone, Debug)]
pub struct RegisterQueue {
    pub queue: Vec<Entity>,
    pub spacing: f32,
}
#[derive(Component, Reflect, Clone, Debug)]
pub struct WaitingQueue {
    pub queue: Vec<Entity>,
    pub spacing: f32,
}
