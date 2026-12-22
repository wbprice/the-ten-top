use bevy::prelude::*;
use bevy::reflect::Reflect;

#[derive(Component, Reflect, Clone, Copy, Debug)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Component, Reflect, Clone, Copy, Debug)]
pub struct Dimensions {
    pub width: f32,
    pub height: f32,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct EntityName(pub String);

#[derive(Component)]
pub struct Despawning;

#[derive(Component)]
pub struct BubbleRendered;

#[derive(Component, Reflect, Clone, Debug)]
pub struct Movement {
    pub speed: f32,
    pub direction: f32,
    pub target: Option<Vec2>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum Role {
    Cook,
    Server,
    Host,
}

pub mod name_pool;
