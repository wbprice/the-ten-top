use bevy::prelude::*;
use bevy::reflect::Reflect;

/// Registers the shared primitives: `Position`, `Dimensions`,
/// `Movement`, the `NamePool` resource, and the `Role` enum.
pub struct CommonPlugin;

impl Plugin for CommonPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Position>()
            .register_type::<Dimensions>()
            .register_type::<Movement>()
            .register_type::<Role>()
            .init_resource::<name_pool::NamePool>();
    }
}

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
pub mod nav;

/// Spawns a person-shaped figure as children of the given parent:
/// a circular head above a rectangular body. Children inherit the
/// parent's `Transform`, so the figure moves with it.
pub fn spawn_person(
    parent: &mut bevy::ecs::relationship::RelatedSpawnerCommands<bevy::ecs::hierarchy::ChildOf>,
    color: Color,
    mesh_assets: &mut Assets<Mesh>,
    material_assets: &mut Assets<ColorMaterial>,
) {
    parent.spawn((
        Mesh2d(mesh_assets.add(Circle::new(16.0))),
        MeshMaterial2d(material_assets.add(color)),
        Transform::from_xyz(0.0, 18.0, 0.0),
    ));
    parent.spawn((
        Mesh2d(mesh_assets.add(Rectangle::new(32.0, 36.0))),
        MeshMaterial2d(material_assets.add(color)),
        Transform::from_xyz(0.0, -10.0, 0.0),
    ));
}
