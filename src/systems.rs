use bevy::prelude::*;
use rand::Rng;
use crate::entities::{Patron, PatronMovement, Position, Dimensions, Craving, PatronState};
use crate::game_state::PatronSpawnerTimer;

pub fn patron_movement_system(
    time: Res<Time>,
    window_query: Query<&Window>,
    mut query: Query<(&mut Position, &mut Transform, &PatronMovement)>,
) {
    let window = window_query.iter().next().expect("Window not found");
    let half_width = window.width() / 2.0;
    let dt = time.delta_secs();

    for (mut pos, mut transform, movement) in query.iter_mut() {
        pos.x += movement.direction * movement.speed * dt;

        if pos.x > half_width {
            pos.x = -half_width;
        } else if pos.x < -half_width {
            pos.x = half_width;
        }

        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
    }
}

pub fn patron_spawning_system(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<PatronSpawnerTimer>,
    window_query: Query<&Window>,
    patrons: Query<&Patron>,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
) {
    if timer.0.tick(time.delta()).just_finished() && patrons.iter().count() < 12 {
        let window = window_query.iter().next().expect("Window not found");
        let mut rng = rand::thread_rng();
        
        let direction = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
        let speed = rng.gen_range(50.0..150.0);
        let cravings = [Craving::Taco, Craving::Pizza, Craving::Hamburger, Craving::Fries];
        
        let half_width = window.width() / 2.0;
        let half_height = window.height() / 2.0;
        let x = if direction > 0.0 { -half_width } else { half_width };
        
        // Ensure the entire patron (height 64) is within the bottom 25% of the screen.
        // The bottom 25% range is [-half_height, -half_height + height/4].
        // To keep the center y such that the patron's bounds [y-32, y+32] are within this range:
        let y_min = -half_height + 32.0;
        let y_max = -half_height + (window.height() / 4.0) - 32.0;
        let y = if y_max > y_min {
            rng.gen_range(y_min..y_max)
        } else {
            -half_height + 32.0
        };

        commands.spawn((
            Position { x, y },
            Dimensions { width: 32.0, height: 64.0 },
            Patron {
                state: PatronState::Waiting,
                hunger: 50,
                patience: 50,
                craving: cravings[rng.gen_range(0..4)],
            },
            PatronMovement { speed, direction },
            Mesh2d(mesh_assets.add(Rectangle::new(32.0, 64.0))),
            MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.0, 1.0, 1.0, 1.0)))),
            Transform::from_xyz(x, y, 0.0),
        ));
    }
}
