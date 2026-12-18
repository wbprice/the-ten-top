use bevy::prelude::*;
use bevy::reflect::Reflect;
use rand::Rng;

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

#[derive(Component, Reflect, Clone, Debug)]
pub struct Worker {
    pub role: Role,
    pub is_busy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum PatronState {
    Waiting,
    Dining,
    Leaving,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum Craving {
    Taco,
    Pizza,
    Hamburger,
    Fries,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Register {
    pub cravings: Vec<Craving>,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Patron {
    pub state: PatronState,
    pub hunger: u8,
    pub patience: u8,
    pub craving: Craving,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct PatronMovement {
    pub speed: f32,
    pub direction: f32,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct ThoughtBubble {
    pub owner: Entity,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct VisibilityTimer(pub Timer);

#[derive(Component, Reflect, Clone, Debug)]
pub struct Bounce {
    pub amplitude: f32,
    pub frequency: f32,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct BubbleTimer {
    pub timer: Timer,
    pub current_bubble: Option<Entity>,
}

pub fn spawn_initial_scene(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    window_query: Query<&Window>,
) {
    let _window = window_query.iter().next().expect("Window not found");
    // Create a rectangle mesh
    let rect = Rectangle::new(32.0, 64.0);
    let mesh_handle = mesh_assets.add(rect);

    // Spawn the Register in the center of the screen
    commands.spawn((
        Register {
            cravings: vec![Craving::Taco, Craving::Pizza, Craving::Hamburger, Craving::Fries],
        },
        Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
        MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(1.0, 0.7, 0.7, 1.0)))),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Spawn 2 workers in the top half
    for i in 0..2 {
        commands.spawn((
            Position { x: -100.0 + (i as f32 * 100.0), y: 100.0 },
            Dimensions { width: 32.0, height: 64.0 },
            Worker {
                role: Role::Server,
                is_busy: false,
            },
            Mesh2d(mesh_handle.clone()),
            MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.0, 0.0, 1.0, 1.0)))),
            Transform::from_xyz(-100.0 + (i as f32 * 100.0), 100.0, 0.0),
        ));
    }

    // Spawn 3 patrons in the bottom half
    let mut rng = rand::thread_rng();
    let cravings = [Craving::Taco, Craving::Pizza, Craving::Hamburger, Craving::Fries];
    for i in 0..3 {
        let direction = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
        let speed = rng.gen_range(50.0..150.0);
        commands.spawn((
            Position { x: -100.0 + (i as f32 * 100.0), y: -100.0 },
            Dimensions { width: 32.0, height: 64.0 },
            Patron {
                state: PatronState::Waiting,
                hunger: 50,
                patience: 50,
                craving: cravings[rng.gen_range(0..4)],
            },
            PatronMovement { speed, direction },
            Mesh2d(mesh_handle.clone()),
            MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.0, 1.0, 1.0, 1.0)))),
            Transform::from_xyz(-100.0 + (i as f32 * 100.0), -100.0, 0.0),
        ));
    }
}
