use bevy::prelude::*;
use rand::Rng;
use crate::common::{Position, Dimensions};
use crate::patron::{Patron, PatronMovement, Craving, PatronState, ThoughtBubble, BubbleTimer, Bounce, VisibilityTimer};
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

pub fn thought_bubble_timer_system(
    mut commands: Commands,
    time: Res<Time>,
    mut patron_query: Query<(Entity, &Patron, &mut BubbleTimer)>,
    missing_timer_query: Query<(Entity, &Patron), Without<BubbleTimer>>,
    _mesh_assets: ResMut<Assets<Mesh>>,
    _material_assets: ResMut<Assets<ColorMaterial>>,
) {
    let mut rng = rand::thread_rng();

    for (entity, _) in missing_timer_query.iter() {
        let duration = rng.gen_range(3.0..7.0);
        commands.entity(entity).insert(BubbleTimer {
            timer: Timer::from_seconds(duration, TimerMode::Repeating),
            current_bubble: None,
        });
    }

    for (entity, _patron, mut bubble_timer) in patron_query.iter_mut() {
        bubble_timer.timer.tick(time.delta());

        if bubble_timer.timer.just_finished() {
            if let Some(old_bubble) = bubble_timer.current_bubble {
                let _ = commands.get_entity(old_bubble).map(|mut e| e.despawn());
            }

            let new_bubble = commands.spawn((
                ThoughtBubble { owner: entity },
                Transform::default(),
                Bounce { amplitude: 10.0, frequency: 5.0 },
                VisibilityTimer(Timer::from_seconds(2.0, TimerMode::Once)),
            )).id();

            bubble_timer.current_bubble = Some(new_bubble);

            let new_duration = rng.gen_range(3.0..7.0);
            bubble_timer.timer.set_duration(std::time::Duration::from_secs_f32(new_duration));
            bubble_timer.timer.reset();
        }
    }
}

pub fn thought_bubble_follow_system(
    mut bubble_query: Query<(&ThoughtBubble, &mut Transform, &Bounce, &VisibilityTimer)>,
    owner_query: Query<&Transform, Without<ThoughtBubble>>,
) {
    for (bubble, mut bubble_transform, bounce, visibility_timer) in bubble_query.iter_mut() {
        if let Ok(owner_transform) = owner_query.get(bubble.owner) {
            let elapsed = visibility_timer.0.elapsed_secs();
            let base_offset = 60.0;
            let bounce_offset = (elapsed * bounce.frequency as f32).sin() * bounce.amplitude;
            
            bubble_transform.translation.x = owner_transform.translation.x;
            bubble_transform.translation.y = owner_transform.translation.y + base_offset + bounce_offset;
            bubble_transform.translation.z = owner_transform.translation.z + 1.0;
        }
    }
}

pub fn thought_bubble_render_system(
    mut commands: Commands,
    _time: Res<Time>,
    bubble_query: Query<(Entity, &ThoughtBubble, &Transform), Without<Mesh2d>>,
    patron_query: Query<(&Patron, &Transform)>,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
) {
    for (bubble_entity, bubble, _bubble_transform) in bubble_query.iter() {
        let Ok((patron, _owner_transform)) = patron_query.get(bubble.owner) else {
            continue;
        };

        // 1. Spawn the white bubble (puffy-ish circle)
        // We use a slightly larger circle as the base
        commands.entity(bubble_entity).insert((
            Mesh2d(mesh_assets.add(Rectangle::new(48.0, 48.0))), // Fallback to rectangle if circle isn't preferred
            MeshMaterial2d(material_assets.add(Color::WHITE)),
        ));

        // 2. Spawn the craving icon as a child
        let craving_color = match patron.craving {
            Craving::Taco => Color::Srgba(Srgba::new(1.0, 0.5, 0.0, 1.0)),
            Craving::Pizza => Color::Srgba(Srgba::new(1.0, 1.0, 0.0, 1.0)),
            Craving::Hamburger => Color::Srgba(Srgba::new(0.5, 0.2, 0.0, 1.0)),
            Craving::Fries => Color::Srgba(Srgba::new(1.0, 1.0, 0.5, 1.0)),
        };

        commands.entity(bubble_entity).with_children(|parent| {
            parent.spawn((
                Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
                MeshMaterial2d(material_assets.add(craving_color)),
                Transform::from_xyz(0.0, 0.0, 1.0),
            ));
        });
    }
}

pub fn thought_bubble_visibility_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut VisibilityTimer)>,
) {
    for (entity, mut visibility_timer) in query.iter_mut() {
        visibility_timer.0.tick(time.delta());
        if visibility_timer.0.just_finished() {
            commands.entity(entity).despawn();
        }
    }
}
