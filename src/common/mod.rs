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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum Role {
    Cook,
    Server,
    Host,
}
