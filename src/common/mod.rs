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
    /// Facing: `1.0` right, `-1.0` left, `0.0` stationary (spec 004;
    /// workers stay at `0.0` so they never wander — specs 018/020).
    /// Written at spawn but **not yet read by any system**: facing
    /// rendering is deferred (spec 030 "Out of Scope" excludes
    /// "facing direction"). Kept because the spec defines the field;
    /// do not remove it without a spec change.
    pub direction: f32,
    pub target: Option<Vec2>,
}

/// Worker role. Spec 002 defines `Cook`, `Server`, `Host`; only
/// `Server` is implemented — no cooking or hosting systems exist yet,
/// so the other variants are reserved per spec and never constructed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum Role {
    /// Reserved per spec 002; no cooking system exists yet.
    Cook,
    Server,
    /// Reserved per spec 002; no hosting system exists yet.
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
