use crate::common::{Dimensions, EntityName, Movement, Position};
use crate::food::craving_color;
use crate::game_state::PatronSpawnerTimer;
use crate::patron::{
    Bounce, BubbleTimer, Craving, DiningTimer, FoodRequest, MealChoice, MealChoiceKind, OrderTimer,
    Patron, PatronState, QueuePosition, QueueVariance, SpeechBubble, SpeechKind, ThoughtBubble,
    VisibilityTimer,
};
use crate::register::{Register, RegisterQueue, WaitingQueue};
use crate::table::{Seated, Table};
use bevy::prelude::*;
use rand::Rng;

/// Resets the patron spawner timer on `LevelOne` entry.
pub fn init_patron_spawner_timer(mut commands: Commands) {
    commands.insert_resource(PatronSpawnerTimer::default());
}

pub fn patron_movement_system(
    mut commands: Commands,
    time: Res<Time>,
    window_query: Query<&Window>,
    mut query: Query<(
        Entity,
        &mut Position,
        &mut Transform,
        &Movement,
        Option<&QueuePosition>,
        Option<&mut crate::common::nav::Path>,
    )>,
) {
    let _window = window_query.iter().next().expect("Window not found");
    let dt = time.delta_secs();

    for (entity, mut pos, mut transform, movement, queue_pos, mut path) in query.iter_mut() {
        // QueuePosition targets are assigned directly (queue slots
        // sit outside obstacles) and bypass path following.
        let target_pos = queue_pos.map(|q| q.target).or(movement.target);
        let mut arrived = false;

        if let (Some(_target), Some(mut path)) = (target_pos, path.as_mut()) {
            // Walk the stored waypoints in order. On arrival the
            // path is cleared; `Movement.target` is left for the
            // consuming systems (leaving, delivery) as before.
            if path.waypoints.is_empty() {
                commands.entity(entity).remove::<crate::common::nav::Path>();
            } else if let Some(waypoint) = path.waypoints.first() {
                let diff = *waypoint - Vec2::new(pos.x, pos.y);
                if diff.length() <= 1.0 {
                    path.waypoints.remove(0);
                    if path.waypoints.is_empty() {
                        arrived = true;
                    }
                } else {
                    let dir = diff.normalize();
                    pos.x += dir.x * movement.speed * dt;
                    pos.y += dir.y * movement.speed * dt;
                }
            }
            if arrived {
                commands.entity(entity).remove::<crate::common::nav::Path>();
            }
        } else {
            // No `Path` yet (compute_path has not run this frame):
            // wait rather than walk a direct line through the
            // wall or other obstacles.
        }

        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
    }
}

pub fn patron_leaving_system(
    mut commands: Commands,
    window_query: Query<&Window>,
    mut patron_query: Query<
        (Entity, &mut Patron, &mut Movement, &Position),
        Without<crate::common::Despawning>,
    >,
    time: Res<Time>,
    meal_choice_query: Query<&MealChoice>,
    mut dining_timer_query: Query<&mut DiningTimer>,
    seated_query: Query<&Seated>,
    table_query: Query<(&Table, &Position)>,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    mess_chance: Res<crate::game_state::MessSpawnChance>,
    mut trash_level: ResMut<crate::trash_can::TrashLevel>,
    trash_can_query: Query<&Position, With<crate::trash_can::TrashCan>>,
) {
    let window = window_query.iter().next().expect("Window not found");
    let half_width = window.width() / 2.0;
    // Trash can position; falls back to the scene default if no can is
    // spawned (tests that only exercise the split still get a target).
    let can_pos = trash_can_query
        .iter()
        .next()
        .map(|p| Vec2::new(p.x, p.y))
        .unwrap_or(Vec2::new(320.0, -120.0));

    for (entity, mut patron, mut movement, pos) in patron_query.iter_mut() {
        match patron.state {
            PatronState::Dining => {
                // Eat-in patrons stay seated until their dwell timer finishes
                // and they hold a seat; take-to-go patrons leave immediately.
                // The dwell timer only ticks once the patron has arrived at
                // the seat (within 1.0 of the movement target), so walking
                // time does not eat into the meal.
                let leave = match meal_choice_query.get(entity) {
                    Ok(choice) => match choice.0 {
                        MealChoiceKind::TakeToGo => true,
                        MealChoiceKind::EatIn => {
                            let arrived = movement
                                .target
                                .is_some_and(|t| Vec2::new(pos.x, pos.y).distance(t) <= 1.0);
                            if arrived {
                                if let Ok(mut timer) = dining_timer_query.get_mut(entity) {
                                    timer.0.tick(time.delta());
                                }
                            }
                            seated_query.get(entity).is_ok()
                                && arrived
                                && dining_timer_query
                                    .get(entity)
                                    .is_ok_and(|t| t.0.is_finished())
                        }
                    },
                    Err(_) => true,
                };
                if !leave {
                    continue;
                }
                // Capture the seat before removing Seated, so a mess can
                // be spawned there.
                let seated = seated_query.get(entity).ok().cloned();
                let is_eat_in = matches!(
                    meal_choice_query.get(entity),
                    Ok(choice) if choice.0 == MealChoiceKind::EatIn
                );
                // QueuePosition takes precedence over Movement.target in
                // patron_movement_system; drop it so the exit target is used.
                commands.entity(entity).remove::<QueuePosition>();
                commands.entity(entity).remove::<Seated>();
                commands.entity(entity).remove::<DiningTimer>();
                // EatIn diners split: MessSpawnChance (30%) leave a mess
                // and walk offscreen; the rest carry trash to the can.
                // Take-to-go / unseated patrons leave immediately as before.
                let carry_trash = is_eat_in && seated.is_some();
                let leave_mess = carry_trash && rand::thread_rng().gen_bool(mess_chance.0 as f64);
                if leave_mess {
                    if let Some(seated) = seated {
                        if let Ok((_, table_pos)) = table_query.get(seated.table) {
                            commands.spawn((
                                crate::mess::Mess::default(),
                                Position {
                                    x: table_pos.x,
                                    y: table_pos.y,
                                },
                                Dimensions {
                                    width: 16.0,
                                    height: 16.0,
                                },
                                Mesh2d(mesh_assets.add(Rectangle::new(16.0, 16.0))),
                                MeshMaterial2d(material_assets.add(Color::srgb(0.95, 0.8, 0.2))),
                                // z=1.0: above the table (z=0.0) so the
                                // mess is not covered by the table mesh.
                                Transform::from_xyz(table_pos.x, table_pos.y, 1.0),
                            ));
                            println!(
                                "DEBUG: Mess created at table {:?} ({}, {}) by patron {:?}",
                                seated.table, table_pos.x, table_pos.y, entity
                            );
                        }
                    }
                    patron.state = PatronState::Leaving;
                    movement.target = Some(Vec2::new(half_width + 100.0, pos.y));
                } else if carry_trash {
                    patron.state = PatronState::ToTrashCan;
                    movement.target = Some(can_pos);
                } else {
                    patron.state = PatronState::Leaving;
                    movement.target = Some(Vec2::new(half_width + 100.0, pos.y));
                }
            }
            PatronState::ToTrashCan => {
                // Only deposit when adjacent to the can; then walk offscreen.
                if Vec2::new(pos.x, pos.y).distance(can_pos) <= 1.0 {
                    trash_level.0 = (trash_level.0 + 10).min(100);
                    patron.state = PatronState::Leaving;
                    movement.target = Some(Vec2::new(half_width + 100.0, pos.y));
                }
            }
            PatronState::Leaving => {
                if pos.x > half_width + 32.0 {
                    commands.entity(entity).insert(crate::common::Despawning);
                }
            }
            PatronState::Idle => {
                // Unattracted patrons walk straight across the
                // screen; despawn once past the opposite edge.
                // The threshold is past the spawn point
                // (half_width + 100) so a patron is never
                // despawned on the frame it spawns.
                if pos.x > half_width + 150.0 || pos.x < -half_width - 150.0 {
                    commands.entity(entity).insert(crate::common::Despawning);
                }
            }
            _ => {}
        }
    }
}

pub fn patron_patience_system(
    mut commands: Commands,
    time: Res<Time>,
    window_query: Query<&Window>,
    mut set: ParamSet<(
        Query<(Entity, &mut Patron, &mut Movement, &Position), With<Patron>>,
        Query<
            (
                Entity,
                &mut crate::worker::Worker,
                &mut Movement,
                Option<&crate::worker::Delivery>,
                Option<&crate::worker::Serving>,
            ),
            With<crate::worker::Worker>,
        >,
    )>,
    mut register_query: Query<(&mut RegisterQueue, &mut WaitingQueue)>,
) {
    let window = window_query.iter().next().expect("Window not found");
    let half_width = window.width() / 2.0;
    let dt = time.delta_secs();

    // Collect expired patrons first so the two ParamSet queries are
    // never borrowed mutably at the same time.
    let expired: Vec<Entity> = set
        .p0()
        .iter_mut()
        .filter_map(|(entity, mut patron, mut movement, pos)| {
            if !matches!(
                patron.state,
                PatronState::Queuing | PatronState::Ordering | PatronState::Waiting
            ) {
                return None;
            }
            patron.patience = (patron.patience - 1.0 * dt).max(0.0);
            if patron.patience <= 0.0 {
                patron.state = PatronState::Leaving;
                // QueuePosition takes precedence over Movement.target in
                // patron_movement_system; drop it so the exit target is used.
                commands.entity(entity).remove::<QueuePosition>();
                commands.entity(entity).remove::<QueueVariance>();
                commands.entity(entity).remove::<FoodRequest>();
                commands.entity(entity).remove::<OrderTimer>();
                movement.target = Some(Vec2::new(half_width + 100.0, pos.y));
                commands.spawn((
                    SpeechBubble {
                        owner: entity,
                        craving: patron.craving,
                        kind: SpeechKind::TooSlow,
                    },
                    Transform::default(),
                    VisibilityTimer(Timer::from_seconds(2.0, TimerMode::Once)),
                    Visibility::Visible,
                    GlobalTransform::default(),
                ));
                Some(entity)
            } else {
                None
            }
        })
        .collect();

    for entity in expired {
        // Free the queue slots so others advance.
        for (mut order_queue, mut waiting_queue) in register_query.iter_mut() {
            order_queue.queue.retain(|&e| e != entity);
            waiting_queue.queue.retain(|&e| e != entity);
        }
        // Cancel any worker assignment referencing this patron.
        for (worker_ent, mut worker, mut worker_movement, delivery, serving) in set.p1().iter_mut()
        {
            if delivery.is_some_and(|d| d.patron == entity) {
                commands
                    .entity(worker_ent)
                    .remove::<crate::worker::Delivery>();
                // Keep is_busy until home so the worker is not
                // reassigned mid-return (same as worker_delivery_system's
                // cancel path); the food stays at the spawner.
                worker_movement.target = Some(worker.home);
            }
            if serving.is_some_and(|s| s.patron == entity) {
                commands
                    .entity(worker_ent)
                    .remove::<crate::worker::Serving>();
                worker_movement.target = None;
            }
        }
    }
}

pub fn seat_assignment_system(
    mut commands: Commands,
    mut patron_query: Query<(
        Entity,
        &Patron,
        Option<&MealChoice>,
        Option<&Seated>,
        &mut Movement,
    )>,
    table_query: Query<(Entity, &Table, &Position)>,
    mess_query: Query<(&crate::mess::Mess, &Position)>,
) {
    let mut taken: std::collections::HashSet<(Entity, usize)> = patron_query
        .iter()
        .filter_map(|(_, _, _, seated, _)| seated.map(|s| (s.table, s.seat_index)))
        .collect();
    // Messes are spawned at the table's center, so a mess blocks its
    // whole table from seating until a worker cleans it.
    let messy_positions: Vec<Vec2> = mess_query
        .iter()
        .map(|(_, pos)| Vec2::new(pos.x, pos.y))
        .collect();

    for (entity, patron, meal_choice, seated, mut movement) in patron_query.iter_mut() {
        if patron.state != PatronState::Dining || seated.is_some() {
            continue;
        }
        if !matches!(meal_choice, Some(MealChoice(MealChoiceKind::EatIn))) {
            continue;
        }
        let mut assigned = false;
        for (table_entity, table, table_pos) in table_query.iter() {
            if assigned {
                break;
            }
            if messy_positions
                .iter()
                .any(|m| m.distance(Vec2::new(table_pos.x, table_pos.y)) <= 1.0)
            {
                continue;
            }
            for seat_index in 0..table.seat_positions.len() {
                if !taken.contains(&(table_entity, seat_index)) {
                    commands.entity(entity).insert(Seated {
                        table: table_entity,
                        seat_index,
                    });
                    // Walk to the seat: Movement.target drives patron_movement_system.
                    movement.target = Some(table.seat_positions[seat_index]);
                    // QueuePosition takes precedence over Movement.target; drop it.
                    commands.entity(entity).remove::<QueuePosition>();
                    taken.insert((table_entity, seat_index));
                    assigned = true;
                    break;
                }
            }
        }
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
    mut name_pool: ResMut<crate::common::name_pool::NamePool>,
) {
    if timer.0.tick(time.delta()).just_finished() && patrons.iter().count() < 12 {
        let window = window_query.iter().next().expect("Window not found");
        let mut rng = rand::thread_rng();

        let direction = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
        // Default patrons walk at half the previous pace.
        let speed = rng.gen_range(25.0..75.0);
        let cravings = [
            Craving::Taco,
            Craving::Pizza,
            Craving::Hamburger,
            Craving::Fries,
        ];

        let half_width = window.width() / 2.0;
        let half_height = window.height() / 2.0;
        // Unattracted patrons walk straight across the screen: spawn
        // offscreen on one side and head to the opposite offscreen
        // point. Attraction overwrites the target when hunger rises.
        let x = if direction > 0.0 {
            -half_width - 100.0
        } else {
            half_width + 100.0
        };

        // Idle patrons render only in the bottom 128px of the
        // screen, but the wall's 32px thickness at the top of the
        // sidewalk band (y = -248) separates the interior from
        // the sidewalk: a patron's 64px-tall body spans y ± 32,
        // so the center must stay at y <= -296 for the body's top
        // edge to clear the wall mesh (bottom edge y = -264).
        let y_min = -half_height;
        let y_max = -half_height + 64.0;
        let y = if y_max > y_min {
            rng.gen_range(y_min..y_max)
        } else {
            y_min
        };
        // Target is past the despawn threshold (half_width + 150)
        // so the patron keeps walking until marked Despawning.
        let target = if direction > 0.0 {
            Vec2::new(half_width + 200.0, y)
        } else {
            Vec2::new(-half_width - 200.0, y)
        };

        let patron_id = commands
            .spawn((
                Position { x, y },
                Dimensions {
                    width: 32.0,
                    height: 64.0,
                },
                Patron {
                    state: PatronState::Idle,
                    hunger: 50.0,
                    patience: 50.0,
                    craving: cravings[rng.gen_range(0..4)],
                },
                Transform::from_xyz(x, y, 0.0),
                Movement {
                    speed,
                    direction,
                    target: Some(target),
                },
                Visibility::default(),
            ))
            .id();
        commands.entity(patron_id).with_children(|parent| {
            crate::common::spawn_person(
                parent,
                Color::Srgba(Srgba::new(1.0, 0.0, 0.0, 1.0)),
                &mut mesh_assets,
                &mut material_assets,
            );
        });

        let name = name_pool
            .get_unique_name(patron_id)
            .unwrap_or_else(|| format!("Patron {}", rng.gen_range(0..100)));
        commands.entity(patron_id).insert(EntityName(name));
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
        let duration = rng.gen_range(6.0..14.0);
        commands.entity(entity).insert(BubbleTimer {
            timer: Timer::from_seconds(duration, TimerMode::Repeating),
            current_bubble: None,
        });
    }

    for (patron_ent, _patron, mut bubble_timer) in patron_query.iter_mut() {
        bubble_timer.timer.tick(time.delta());

        if bubble_timer.timer.just_finished() {
            if let Some(bubble_ent) = bubble_timer.current_bubble {
                // Hide existing bubble instead of despawning
                commands.entity(bubble_ent).insert(Visibility::Hidden);
            }

            // Get or spawn persistent bubble
            let bubble_ent = if let Some(ent) = bubble_timer.current_bubble {
                ent
            } else {
                let new_bubble = commands
                    .spawn((
                        ThoughtBubble { owner: patron_ent },
                        Transform::default(),
                        Bounce {
                            amplitude: 10.0,
                            frequency: 5.0,
                        },
                        VisibilityTimer(Timer::from_seconds(2.0, TimerMode::Once)),
                        Visibility::Hidden,
                        GlobalTransform::default(),
                    ))
                    .id();
                bubble_timer.current_bubble = Some(new_bubble);
                new_bubble
            };

            // Show bubble and reset its internal timer
            commands.entity(bubble_ent).insert((
                Visibility::Visible,
                VisibilityTimer(Timer::from_seconds(2.0, TimerMode::Once)),
            ));

            let new_duration = rng.gen_range(6.0..14.0);
            bubble_timer
                .timer
                .set_duration(std::time::Duration::from_secs_f32(new_duration));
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
            // Only update position if the bubble is actually visible
            // (prevents jitter/movement for hidden bubbles)
            let elapsed = visibility_timer.0.elapsed_secs();
            let base_offset = 60.0;
            let bounce_offset = (elapsed * bounce.frequency as f32).sin() * bounce.amplitude;

            bubble_transform.translation.x = owner_transform.translation.x;
            bubble_transform.translation.y =
                owner_transform.translation.y + base_offset + bounce_offset;
            bubble_transform.translation.z = owner_transform.translation.z + 1.0;
            bubble_transform.scale = Vec3::ONE; // Lock scale to prevent stretching
        }
    }
}

pub fn thought_bubble_render_system(
    mut commands: Commands,
    _time: Res<Time>,
    bubble_query: Query<
        (Entity, &ThoughtBubble, &Transform),
        (Without<Mesh2d>, Without<crate::common::BubbleRendered>),
    >,
    patron_query: Query<(&Patron, &Transform)>,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
) {
    for (bubble_entity, bubble, _bubble_transform) in bubble_query.iter() {
        let Ok((patron, _owner_transform)) = patron_query.get(bubble.owner) else {
            continue;
        };

        let state_color = match patron.state {
            PatronState::Idle => Color::WHITE,
            PatronState::SeekingRegister => Color::srgb(1.0, 1.0, 0.0),
            PatronState::Queuing => Color::srgb(0.0, 1.0, 0.0),
            PatronState::Ordering => Color::srgb(0.0, 1.0, 1.0),
            PatronState::Waiting => Color::srgb(0.6, 0.0, 0.6),
            PatronState::Dining => Color::srgb(1.0, 0.75, 0.8),
            PatronState::ToTrashCan => Color::srgb(0.9, 0.6, 0.2),
            PatronState::Leaving => Color::srgb(0.5, 0.5, 0.5),
        };

        let craving_color = craving_color(patron.craving);

        commands
            .entity(bubble_entity)
            .insert(crate::common::BubbleRendered)
            .with_children(|parent| {
                // Background
                parent.spawn((
                    Mesh2d(mesh_assets.add(Rectangle::new(48.0, 48.0))),
                    MeshMaterial2d(material_assets.add(state_color)),
                    Transform::from_xyz(0.0, 0.0, 0.0),
                ));
                // Icon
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
    mut query: Query<(Entity, &mut VisibilityTimer, &Visibility)>,
) {
    for (entity, mut visibility_timer, visibility) in query.iter_mut() {
        if *visibility != Visibility::Visible {
            continue;
        }
        visibility_timer.0.tick(time.delta());
        if visibility_timer.0.just_finished() {
            commands.entity(entity).insert(Visibility::Hidden);
        }
    }
}

pub fn speech_bubble_render_system(
    mut commands: Commands,
    bubble_query: Query<
        (Entity, &SpeechBubble, &Transform),
        (Without<Mesh2d>, Without<crate::common::BubbleRendered>),
    >,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
) {
    for (bubble_entity, bubble, _transform) in bubble_query.iter() {
        let mark = match bubble.kind {
            SpeechKind::Question => "?",
            SpeechKind::Ok => "OK",
            SpeechKind::ToGo => "TO GO",
            SpeechKind::TooSlow => "too slow",
        };
        commands
            .entity(bubble_entity)
            .insert(crate::common::BubbleRendered)
            .with_children(|parent| {
                parent.spawn((
                    Mesh2d(mesh_assets.add(Rectangle::new(48.0, 48.0))),
                    MeshMaterial2d(material_assets.add(Color::WHITE)),
                    Transform::from_xyz(0.0, 0.0, 0.0),
                ));
                parent.spawn((
                    Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
                    MeshMaterial2d(material_assets.add(craving_color(bubble.craving))),
                    Transform::from_xyz(-10.0, 0.0, 1.0),
                ));
                parent.spawn((
                    Text2d::new(mark),
                    TextFont {
                        font_size: FontSize::Px(20.0),
                        ..Default::default()
                    },
                    TextColor(Color::BLACK),
                    Transform::from_xyz(12.0, 0.0, 1.0),
                ));
            });
    }
}

pub fn speech_bubble_follow_system(
    mut bubble_query: Query<(&SpeechBubble, &mut Transform)>,
    owner_query: Query<&Transform, Without<SpeechBubble>>,
) {
    for (bubble, mut bubble_transform) in bubble_query.iter_mut() {
        if let Ok(owner_transform) = owner_query.get(bubble.owner) {
            bubble_transform.translation.x = owner_transform.translation.x;
            bubble_transform.translation.y = owner_transform.translation.y + 60.0;
            bubble_transform.translation.z = owner_transform.translation.z + 1.0;
            bubble_transform.scale = Vec3::ONE;
        }
    }
}

pub fn entity_name_render_system(
    mut commands: Commands,
    query: Query<(Entity, &EntityName, Option<&Children>)>,
    text_query: Query<(Entity, &Text2d)>,
) {
    for (entity, name, children) in query.iter() {
        let mut name_text_entity = None;
        if let Some(children) = children {
            for child in children.iter() {
                if text_query.get(child).is_ok() {
                    name_text_entity = Some(child);
                    break;
                }
            }
        }

        if name_text_entity.is_none() {
            commands.entity(entity).with_children(|parent| {
                parent.spawn((
                    Text2d::new(name.0.clone()),
                    Transform::from_xyz(0.0, -50.0, 1.0),
                ));
            });
        }
    }
}

pub fn hunger_gain_system(time: Res<Time>, mut query: Query<&mut Patron>) {
    let dt = time.delta_secs();
    for mut patron in query.iter_mut() {
        if patron.state != PatronState::Idle {
            continue;
        }
        patron.hunger = (patron.hunger + 5.0 * dt).min(100.0);
    }
}

pub fn patron_attraction_system(
    mut patron_query: Query<(Entity, &mut Patron, &mut Movement, &Position)>,
    register_query: Query<(Entity, &Register, &Position), With<RegisterQueue>>,
) {
    for (patron_ent, mut patron, mut movement, patron_pos) in patron_query.iter_mut() {
        if patron.state != PatronState::Idle {
            continue;
        }
        if patron.hunger < 75.0 {
            continue;
        }

        let mut closest_reg: Option<(Vec2, Entity)> = None;
        let mut min_dist = 500.0;

        for (reg_ent, register, reg_pos) in register_query.iter() {
            if register.cravings.contains(&patron.craving) {
                let dist = ((patron_pos.x - reg_pos.x).powi(2)
                    + (patron_pos.y - reg_pos.y).powi(2))
                .sqrt();
                if dist < min_dist {
                    min_dist = dist;
                    closest_reg = Some((Vec2::new(reg_pos.x, reg_pos.y), reg_ent));
                }
            }
        }

        if let Some((reg_pos, reg_ent)) = closest_reg {
            let dist = Vec2::new(patron_pos.x, patron_pos.y).distance(reg_pos);
            patron.state = PatronState::SeekingRegister;
            movement.target = Some(reg_pos);
            println!(
                "DEBUG: Patron {:?} ({:?}) attracted to Register {:?} (dist: {:.1})",
                patron.craving, patron_ent, reg_ent, dist
            );
        }
    }
}

pub fn name_cleanup_system(
    mut commands: Commands,
    mut name_pool: ResMut<crate::common::name_pool::NamePool>,
    query: Query<(Entity, &EntityName, &crate::common::Despawning)>,
) {
    for (entity, name, _) in query.iter() {
        name_pool.return_name(entity);
        commands.entity(entity).despawn();
    }
}

pub fn register_queue_system(
    mut commands: Commands,
    mut patron_query: Query<(Entity, &mut Patron, &mut Movement, &Position)>,
    mut register_query: Query<(Entity, &Register, &Position, &mut RegisterQueue)>,
    variance_query: Query<&QueueVariance>,
) {
    // 1. Handle patrons seeking registers
    for (patron_ent, mut patron, _, patron_pos) in patron_query.iter_mut() {
        if patron.state != PatronState::SeekingRegister {
            continue;
        }

        for (reg_ent, register, reg_pos, mut queue) in register_query.iter_mut() {
            if register.cravings.contains(&patron.craving) {
                let dist =
                    Vec2::new(patron_pos.x, patron_pos.y).distance(Vec2::new(reg_pos.x, reg_pos.y));
                if dist < 150.0 {
                    // Join range
                    if !queue.queue.contains(&patron_ent) {
                        queue.queue.push(patron_ent);
                        patron.state = PatronState::Queuing;
                        let mut rng = rand::thread_rng();
                        commands.entity(patron_ent).insert(QueueVariance {
                            offset: Vec2::new(rng.gen_range(-8.0..=8.0), rng.gen_range(-8.0..=8.0)),
                        });
                        println!(
                            "DEBUG: Patron {:?} ({:?}) joined Register {:?} queue (size: {})",
                            patron.craving,
                            patron_ent,
                            reg_ent,
                            queue.queue.len()
                        );
                    }
                    break;
                }
            }
        }
    }

    // 2. Update queue positions
    for (_reg_ent, _register, reg_pos, mut queue) in register_query.iter_mut() {
        let mut current_offset = 0.0;
        for &patron_ent in &queue.queue {
            if let Ok((_, patron, _, _)) = patron_query.get(patron_ent) {
                if patron.state != PatronState::Queuing {
                    commands.entity(patron_ent).remove::<QueueVariance>();
                }
            }
            let half_pitch = (32.0 + queue.spacing) / 2.0;
            let variance = variance_query
                .get(patron_ent)
                .ok()
                .map(|v| {
                    Vec2::new(
                        v.offset.x.clamp(-half_pitch, half_pitch),
                        v.offset.y.clamp(-half_pitch, half_pitch),
                    )
                })
                .unwrap_or(Vec2::ZERO);
            let target = Vec2::new(reg_pos.x - current_offset, reg_pos.y - 32.0) + variance;

            if let Ok((_, _, mut movement, _)) = patron_query.get_mut(patron_ent) {
                commands.entity(patron_ent).insert(QueuePosition { target });
                movement.target = Some(target);
            }

            current_offset += 32.0 + queue.spacing;
        }
    }
}

pub fn patron_ordering_system(
    mut commands: Commands,
    register_query: Query<(&RegisterQueue, &Position)>,
    mut patron_query: Query<(Entity, &mut Patron, &Position, Option<&QueuePosition>)>,
    mut worker_query: Query<(
        Entity,
        &mut crate::worker::Worker,
        &mut Movement,
        &Position,
        Option<&crate::worker::Delivery>,
        Option<&crate::worker::Serving>,
        Option<&crate::worker::Placing>,
        Option<&crate::worker::Cutting>,
        Option<&crate::worker::Cooking>,
    )>,
) {
    for (queue, _reg_pos) in register_query.iter() {
        let Some(&front_ent) = queue.queue.first() else {
            continue;
        };
        let Ok((_, mut patron, patron_pos, queue_position)) = patron_query.get_mut(front_ent)
        else {
            continue;
        };
        if patron.state == PatronState::Queuing {
            let arrived = queue_position
                .is_some_and(|q| Vec2::new(patron_pos.x, patron_pos.y).distance(q.target) <= 1.0);
            if arrived {
                patron.state = PatronState::Ordering;
                commands.entity(front_ent).insert((
                    FoodRequest {
                        craving: patron.craving,
                    },
                    OrderTimer(Timer::from_seconds(
                        rand::thread_rng().gen_range(3.0..=8.0),
                        TimerMode::Once,
                    )),
                ));
                commands.spawn((
                    SpeechBubble {
                        owner: front_ent,
                        craving: patron.craving,
                        kind: SpeechKind::Question,
                    },
                    Transform::default(),
                    VisibilityTimer(Timer::from_seconds(2.0, TimerMode::Once)),
                    Visibility::Visible,
                    GlobalTransform::default(),
                ));
                // Assign the first available employee to the register.
                if let Some((_, reg_pos)) = register_query.iter().next() {
                    for (
                        worker_ent,
                        mut worker,
                        mut movement,
                        _worker_pos,
                        delivery,
                        serving,
                        placing,
                        cutting,
                        cooking,
                    ) in worker_query.iter_mut()
                    {
                        if !worker.is_busy
                            && delivery.is_none()
                            && serving.is_none()
                            && placing.is_none()
                            && cutting.is_none()
                            && cooking.is_none()
                        {
                            movement.target = Some(Vec2::new(reg_pos.x, reg_pos.y));
                            commands.entity(worker_ent).insert(crate::worker::Serving {
                                patron: front_ent,
                                craving: patron.craving,
                            });
                            break;
                        }
                    }
                }
            }
        } else if patron.state != PatronState::Ordering {
            commands.entity(front_ent).remove::<FoodRequest>();
        }
    }
}

pub fn order_timer_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &Patron, &mut OrderTimer)>,
) {
    for (entity, patron, mut timer) in query.iter_mut() {
        if patron.state != PatronState::Ordering {
            commands.entity(entity).remove::<OrderTimer>();
            continue;
        }
        timer.0.tick(time.delta());
        if timer.0.just_finished() {
            commands.entity(entity).remove::<OrderTimer>();
        }
    }
}

pub fn patron_waiting_system(
    mut commands: Commands,
    mut register_query: Query<(Entity, &Position, &mut RegisterQueue, &mut WaitingQueue)>,
    mut patron_query: Query<(
        Entity,
        &mut Patron,
        &mut Movement,
        Option<&QueuePosition>,
        Option<&OrderTimer>,
    )>,
    worker_query: Query<(Entity, &crate::worker::Serving), With<crate::worker::Worker>>,
) {
    for (_reg_ent, reg_pos, mut order_queue, mut waiting_queue) in register_query.iter_mut() {
        // 1. Move Ordering patrons from the ordering queue into the waiting queue.
        for &patron_ent in &order_queue.queue.clone() {
            let Ok((_, patron, _, _, timer)) = patron_query.get(patron_ent) else {
                continue;
            };
            if patron.state == PatronState::Ordering
                && timer.is_none()
                && !waiting_queue.queue.contains(&patron_ent)
            {
                order_queue.queue.retain(|&e| e != patron_ent);
                waiting_queue.queue.push(patron_ent);
                if let Ok((_, mut patron, _, _, _)) = patron_query.get_mut(patron_ent) {
                    patron.state = PatronState::Waiting;
                }
                // Release any employee still serving this patron; the OK bubble
                // already fired on register arrival (worker_serving_system).
                for (worker_ent, serving) in worker_query.iter() {
                    if serving.patron == patron_ent {
                        commands
                            .entity(worker_ent)
                            .remove::<crate::worker::Serving>();
                    }
                }
            }
        }
        // 2. Assign waiting slots: first at (reg.x + 64, reg.y), stepping right.
        let mut current_x = reg_pos.x + 64.0;
        for &patron_ent in &waiting_queue.queue {
            let target = Vec2::new(current_x, reg_pos.y);
            if let Ok((_, _, mut movement, _, _)) = patron_query.get_mut(patron_ent) {
                commands.entity(patron_ent).insert(QueuePosition { target });
                movement.target = Some(target);
            }
            current_x += 32.0 + waiting_queue.spacing;
        }
    }
}

/// Registers the patron domain: components, spawner timer, and the
/// Update chain in the original order. Speech bubbles run after the
/// worker and day systems, which also spawn them.
pub struct PatronPlugin;

impl Plugin for PatronPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Patron>()
            .register_type::<ThoughtBubble>()
            .register_type::<BubbleTimer>()
            .register_type::<QueueVariance>()
            .register_type::<FoodRequest>()
            .register_type::<OrderTimer>()
            .register_type::<MealChoice>()
            .register_type::<DiningTimer>()
            .add_systems(
                OnEnter(crate::game_state::GameStates::LevelOne),
                init_patron_spawner_timer,
            )
            .add_systems(
                Update,
                (
                    patron_movement_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne))
                        .after(crate::common::nav::compute_path),
                    patron_patience_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    (
                        seat_assignment_system
                            .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                        patron_leaving_system
                            .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    )
                        .chain(),
                    patron_spawning_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne))
                        .run_if(resource_equals::<crate::day::DayPhase>(
                            crate::day::DayPhase::Open,
                        )),
                    thought_bubble_timer_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    thought_bubble_follow_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    thought_bubble_render_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    thought_bubble_visibility_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    entity_name_render_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    name_cleanup_system.run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    hunger_gain_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne))
                        .run_if(resource_equals::<crate::day::DayPhase>(
                            crate::day::DayPhase::Open,
                        )),
                    patron_attraction_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    register_queue_system.run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    (
                        patron_ordering_system
                            .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                        order_timer_system
                            .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                        patron_waiting_system
                            .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    )
                        .chain(),
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    speech_bubble_render_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    speech_bubble_follow_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                )
                    .chain()
                    .after(crate::worker::systems::worker_serving_system)
                    .after(crate::day::systems::day_clock_system),
            );
    }
}
