use bevy::prelude::*;

/// Registers the scene dressing components. The entities themselves
/// are spawned by `spawn_initial_scene` in `main.rs`.
pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<FoodTruck>()
            .register_type::<Sidewalk>()
            .register_type::<Counter>()
            .register_type::<Wall>();
    }
}

/// Purely visual scene dressing spawned by `spawn_initial_scene`.
///
/// These markers carry no `Position`/`Dimensions` and are never
/// queried by `build_nav_grid`, so they do not block A* and do not
/// enter the nav obstacle set. Their meshes are spawned at
/// `z = -2` (truck, sidewalk) / `z = -1` (counter), below all
/// character meshes (`z = 0`) and hatch lines (`z = -1`).
///
/// The food truck behind the counter: a 512x128 rectangle at
/// (0, 288), with a dark serving-window child on its front face.
#[derive(Component, Reflect)]
pub struct FoodTruck;

/// The sidewalk strip: a 1280x128 light-gray rectangle at
/// (0, -296), the bottom 128px band patrons walk across.
#[derive(Component, Reflect)]
pub struct Sidewalk;

/// The counter: a 256x24 rectangle at (0, 128), in front of the
/// food truck, spanning the register and spawner row.
#[derive(Component, Reflect)]
pub struct Counter;

/// The restaurant wall: a 32px-thick border around the interior
/// (window bounds on the north/west/east sides; the south wall sits
/// at the top of the sidewalk band, y = -248). The front entrance
/// is a 32px gap in the south wall at x = 0, the only way traffic
/// crosses between the sidewalk and the interior. Walls carry
/// `Position` + `Dimensions` so they enter the nav obstacle set
/// and block A*; the wall segments do not move after spawn.
#[derive(Component, Reflect)]
pub struct Wall;
