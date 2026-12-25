use bevy::prelude::*;
use bevy::ui::{AlignItems, Display, FlexDirection, JustifyContent, Node, UiRect, Val};
use rand::Rng;
mod common;
mod cutting_board;
mod day;
mod food;
mod game_state;
mod ingredient;
mod mess;
mod patron;
mod recipe;
mod register;
mod rent;
mod splash_page;
mod table;
mod trash_can;
mod wages;
mod worker;

use common::EntityName;
use common::{Dimensions, Movement, Position, Role, name_pool::NamePool};
use game_state::{GameStates, MessSpawnChance, Money, PatronSpawnerTimer};
use patron::{BubbleTimer, Craving, OrderTimer, Patron, PatronState, ThoughtBubble};
use register::{Register, RegisterQueue};
use rent::{GameOverScreen, RentLedger};
use worker::{Worker, systems as worker_systems};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<GameStates>()
        .init_resource::<NamePool>()
        // DayPhase must exist from startup: `resource_equals::<DayPhase>`
        // conditions are evaluated every frame, including TitleScreen,
        // before `init_day_clock` runs on LevelOne entry.
        .init_resource::<day::DayPhase>()
        .register_type::<Position>()
        .register_type::<Dimensions>()
        .register_type::<Worker>()
        .register_type::<worker::Delivery>()
        .register_type::<Patron>()
        .register_type::<Register>()
        .register_type::<RegisterQueue>()
        .register_type::<register::WaitingQueue>()
        .register_type::<common::Movement>()
        .register_type::<ThoughtBubble>()
        .register_type::<BubbleTimer>()
        .register_type::<crate::patron::QueueVariance>()
        .register_type::<crate::patron::FoodRequest>()
        .register_type::<OrderTimer>()
        .register_type::<patron::MealChoice>()
        .register_type::<patron::DiningTimer>()
        .register_type::<food::Food>()
        .register_type::<food::FoodSpawner>()
        .register_type::<ingredient::Ingredient>()
        .register_type::<ingredient::IngredientSpawner>()
        .register_type::<cutting_board::CuttingBoard>()
        .register_type::<table::Table>()
        .register_type::<table::Seated>()
        .register_type::<common::nav::NavGrid>()
        .register_type::<common::nav::Path>()
        .register_type::<common::nav::Hatch>()
        .register_type::<trash_can::TrashCan>()
        .register_type::<trash_can::TrashLevel>()
        .register_type::<trash_can::TakingOut>()
        .register_type::<day::DayClock>()
        .register_type::<day::DayPhase>()
        .register_type::<wages::WageLedger>()
        .register_type::<wages::Paid>()
        .register_type::<RentLedger>()
        .register_type::<GameOverScreen>()
        .register_type::<Money>()
        .add_systems(Startup, splash_page::setup_splash_page)
        .add_systems(
            OnEnter(GameStates::LevelOne),
            (
                spawn_initial_scene,
                init_patron_spawner_timer,
                init_food_spawner_timer,
                init_ingredient_spawner_timer,
                init_money,
                init_mess_spawn_chance,
                init_trash_level,
                init_day_clock,
                init_wages,
                init_rent,
                setup_day_clock,
                setup_money_counter,
                splash_page::despawn_title_screen,
            ),
        )
        .add_systems(
            Update,
            (
                (
                    (
                        common::nav::build_nav_grid.run_if(in_state(GameStates::LevelOne)),
                        worker_systems::worker_idle_system
                            .run_if(in_state(GameStates::LevelOne))
                            .run_if(resource_equals::<day::DayPhase>(day::DayPhase::Open)),
                        common::nav::compute_path.run_if(in_state(GameStates::LevelOne)),
                        common::nav::hatch_render_system.run_if(in_state(GameStates::LevelOne)),
                    )
                        .chain(),
                    handle_input.run_if(in_state(GameStates::TitleScreen)),
                    handle_game_over_input.run_if(in_state(GameStates::GameOver)),
                    patron::systems::patron_movement_system.run_if(in_state(GameStates::LevelOne)),
                    patron::systems::patron_patience_system.run_if(in_state(GameStates::LevelOne)),
                    (
                        patron::systems::seat_assignment_system
                            .run_if(in_state(GameStates::LevelOne)),
                        patron::systems::patron_leaving_system
                            .run_if(in_state(GameStates::LevelOne)),
                    )
                        .chain(),
                    patron::systems::patron_spawning_system
                        .run_if(in_state(GameStates::LevelOne))
                        .run_if(resource_equals::<day::DayPhase>(day::DayPhase::Open)),
                    patron::systems::thought_bubble_timer_system
                        .run_if(in_state(GameStates::LevelOne)),
                    patron::systems::thought_bubble_follow_system
                        .run_if(in_state(GameStates::LevelOne)),
                    patron::systems::thought_bubble_render_system
                        .run_if(in_state(GameStates::LevelOne)),
                    patron::systems::thought_bubble_visibility_system
                        .run_if(in_state(GameStates::LevelOne)),
                    patron::systems::entity_name_render_system
                        .run_if(in_state(GameStates::LevelOne)),
                    patron::systems::name_cleanup_system.run_if(in_state(GameStates::LevelOne)),
                    patron::systems::hunger_gain_system
                        .run_if(in_state(GameStates::LevelOne))
                        .run_if(resource_equals::<day::DayPhase>(day::DayPhase::Open)),
                    patron::systems::patron_attraction_system
                        .run_if(in_state(GameStates::LevelOne)),
                    patron::systems::register_queue_system.run_if(in_state(GameStates::LevelOne)),
                    food::systems::food_spawner_system.run_if(in_state(GameStates::LevelOne)),
                    ingredient::systems::ingredient_spawner_system
                        .run_if(in_state(GameStates::LevelOne)),
                    (
                        patron::systems::patron_ordering_system
                            .run_if(in_state(GameStates::LevelOne)),
                        patron::systems::order_timer_system.run_if(in_state(GameStates::LevelOne)),
                        patron::systems::patron_waiting_system
                            .run_if(in_state(GameStates::LevelOne)),
                    )
                        .chain(),
                )
                    .chain(),
                (
                    worker_systems::worker_movement_system.run_if(in_state(GameStates::LevelOne)),
                    worker_systems::worker_serving_system.run_if(in_state(GameStates::LevelOne)),
                    worker_systems::worker_delivery_system.run_if(in_state(GameStates::LevelOne)),
                    worker_systems::worker_cleaning_system
                        .run_if(in_state(GameStates::LevelOne))
                        .run_if(resource_equals::<day::DayPhase>(day::DayPhase::Open)),
                    worker_systems::worker_take_out_system
                        .run_if(in_state(GameStates::LevelOne))
                        .run_if(resource_equals::<day::DayPhase>(day::DayPhase::Open)),
                    worker_systems::worker_carry_sync_system.run_if(in_state(GameStates::LevelOne)),
                    day::systems::day_clock_system.run_if(in_state(GameStates::LevelOne)),
                    day::systems::reset_scene_system.run_if(in_state(GameStates::LevelOne)),
                    day::systems::day_close_patrons_system.run_if(in_state(GameStates::LevelOne)),
                    day::systems::day_close_workers_system.run_if(in_state(GameStates::LevelOne)),
                    day::systems::day_clock_ui_system.run_if(in_state(GameStates::LevelOne)),
                    day::systems::fade_overlay_system.run_if(in_state(GameStates::LevelOne)),
                    day::systems::day_banner_system.run_if(in_state(GameStates::LevelOne)),
                )
                    .chain(),
                money_counter_system.run_if(in_state(GameStates::LevelOne)),
                patron::systems::speech_bubble_render_system.run_if(in_state(GameStates::LevelOne)),
                patron::systems::speech_bubble_follow_system.run_if(in_state(GameStates::LevelOne)),
            )
                .chain(),
        )
        .run();
}

fn money_counter_system(money: Res<Money>, mut query: Query<&mut Text, With<MoneyCounter>>) {
    for mut text in query.iter_mut() {
        let expected = format!("${}", money.0);
        if text.0 != expected {
            text.0 = expected;
        }
    }
}

fn init_patron_spawner_timer(mut commands: Commands) {
    commands.insert_resource(PatronSpawnerTimer::default());
}

fn init_food_spawner_timer(mut commands: Commands) {
    commands.insert_resource(food::FoodSpawnerTimer::default());
}

fn init_ingredient_spawner_timer(mut commands: Commands) {
    commands.insert_resource(ingredient::IngredientSpawnerTimer::default());
}

fn init_money(mut commands: Commands) {
    commands.insert_resource(Money::default());
}

fn init_mess_spawn_chance(mut commands: Commands) {
    commands.insert_resource(MessSpawnChance::default());
}

fn init_trash_level(mut commands: Commands) {
    commands.insert_resource(trash_can::TrashLevel::default());
}

fn init_day_clock(mut commands: Commands) {
    commands.insert_resource(day::DayClock::default());
    commands.insert_resource(day::DayPhase::default());
}

fn init_wages(mut commands: Commands) {
    commands.insert_resource(wages::WageLedger::default());
}

fn setup_day_clock(mut commands: Commands) {
    commands
        .spawn((Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::FlexStart,
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            margin: UiRect::all(Val::Px(16.0)),
            ..Default::default()
        },))
        .with_children(|parent| {
            parent.spawn((
                day::systems::DayClockText,
                Text::new(day::format_clock(1, 0.0)),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));
        });
    // Full-screen black fade overlay, above all other UI. Alpha is
    // driven by `fade_overlay_system` from 0.0 (Open) to 1.0
    // (Closing) and back.
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..Default::default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
        ZIndex(999),
        day::FadeOverlay,
    ));
    // "Day N" banner, shown behind the black screen on the next-day
    // advance and hidden once the fade-in completes. Below the
    // overlay (z 900 < 999) so it is revealed as the fade lifts.
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..Default::default()
        },
        Text::new("Day 1"),
        TextFont {
            font_size: FontSize::Px(48.0),
            ..Default::default()
        },
        TextColor(Color::WHITE),
        ZIndex(900),
        Visibility::Hidden,
        day::DayBanner,
    ));
}

#[derive(Component)]
pub struct MoneyCounter;

fn setup_money_counter(mut commands: Commands) {
    commands
        .spawn((Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::FlexStart,
            justify_content: JustifyContent::FlexStart,
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            margin: UiRect::all(Val::Px(16.0)),
            ..Default::default()
        },))
        .with_children(|parent| {
            parent.spawn((
                MoneyCounter,
                Text::new("$0"),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

pub fn spawn_initial_scene(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    window_query: Query<&Window>,
    mut name_pool: ResMut<NamePool>,
) {
    let _window = window_query.iter().next().expect("Window not found");

    // Spawn the Register in the center of the screen
    commands.spawn((
        Position { x: 0.0, y: 0.0 },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        Register {
            cravings: vec![Craving::Taco, Craving::Pizza],
        },
        RegisterQueue {
            queue: Vec::new(),
            spacing: 24.0,
        },
        register::WaitingQueue {
            queue: Vec::new(),
            spacing: 24.0,
        },
        Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
        MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(1.0, 0.7, 0.7, 1.0)))),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Trash can beside the tables: patrons deposit here after dining in.
    commands.spawn((
        Position {
            x: 320.0,
            y: -120.0,
        },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        trash_can::TrashCan,
        Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
        MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.3, 0.3, 0.3, 1.0)))),
        Transform::from_xyz(320.0, -120.0, 0.0),
    ));

    // Spawn the Food Spawner at the top of the screen
    commands.spawn((
        Position { x: 0.0, y: 200.0 },
        Dimensions {
            width: 48.0,
            height: 48.0,
        },
        food::FoodSpawner,
        Mesh2d(mesh_assets.add(Rectangle::new(48.0, 48.0))),
        MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.2, 0.6, 0.2, 1.0)))),
        Transform::from_xyz(0.0, 200.0, 0.0),
    ));

    // Spawn the Ingredient Spawner beside the Food Spawner
    commands.spawn((
        Position { x: 128.0, y: 200.0 },
        Dimensions {
            width: 48.0,
            height: 48.0,
        },
        ingredient::IngredientSpawner,
        Mesh2d(mesh_assets.add(Rectangle::new(48.0, 48.0))),
        MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.6, 0.6, 0.2, 1.0)))),
        Transform::from_xyz(128.0, 200.0, 0.0),
    ));

    // Spawn a Cutting Board beside the Ingredient Spawner
    commands.spawn((
        Position { x: 256.0, y: 200.0 },
        Dimensions {
            width: 64.0,
            height: 64.0,
        },
        cutting_board::CuttingBoard::default(),
        Mesh2d(mesh_assets.add(Rectangle::new(64.0, 64.0))),
        MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.8, 0.5, 0.3, 1.0)))),
        Transform::from_xyz(256.0, 200.0, 0.0),
    ));

    // Spawn tables in the bottom half: one 2-seat, one 4-seat, one 6-seat.
    // Widths fit the seat row (56px spacing); heights are capped at 64px.
    for (x, y, seats, width, height) in [
        (-160.0, -120.0, 2, 56.0, 64.0),
        (0.0, -140.0, 4, 96.0, 64.0),
        (160.0, -120.0, 6, 144.0, 64.0),
    ] {
        let table_seat_positions = table::seat_positions(Vec2::new(x, y), seats);
        commands.spawn((
            Position { x, y },
            Dimensions { width, height },
            table::Table {
                seats,
                seat_positions: table_seat_positions.clone(),
            },
            Mesh2d(mesh_assets.add(Rectangle::new(width, height))),
            MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.5, 0.35, 0.2, 1.0)))),
            Transform::from_xyz(x, y, 0.0),
        ));
        // Seat markers: a circle mesh at each seat position.
        for seat_pos in table_seat_positions {
            commands.spawn((
                Position {
                    x: seat_pos.x,
                    y: seat_pos.y,
                },
                Dimensions {
                    width: 32.0,
                    height: 32.0,
                },
                Mesh2d(mesh_assets.add(Circle::new(16.0))),
                MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.9, 0.9, 0.9, 1.0)))),
                Transform::from_xyz(seat_pos.x, seat_pos.y, -1.0),
            ));
        }
    }

    // Spawn 2 workers in the top half
    for i in 0..2 {
        let x = -100.0 + (i as f32 * 100.0);
        let y = 100.0;
        let worker_id = commands
            .spawn((
                Position { x, y },
                Dimensions {
                    width: 32.0,
                    height: 64.0,
                },
                Worker {
                    role: Role::Server,
                    is_busy: false,
                    home: Vec2::new(x, y),
                },
                Movement {
                    speed: 100.0,
                    direction: 0.0,
                    target: None,
                },
                Transform::from_xyz(x, y, 0.0),
                Visibility::default(),
            ))
            .id();
        commands.entity(worker_id).with_children(|parent| {
            common::spawn_person(
                parent,
                Color::Srgba(Srgba::new(0.0, 0.0, 1.0, 1.0)),
                &mut mesh_assets,
                &mut material_assets,
            );
        });

        let name = name_pool
            .get_unique_name(worker_id)
            .unwrap_or_else(|| format!("Worker {}", i));
        commands.entity(worker_id).insert(EntityName(name));
    }

    // Spawn 3 patrons in the bottom half
    let mut rng = rand::thread_rng();
    let cravings = [
        Craving::Taco,
        Craving::Pizza,
        Craving::Hamburger,
        Craving::Fries,
    ];
    for i in 0..3 {
        let direction = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
        // Default patrons walk at half the previous pace.
        let speed = rng.gen_range(25.0..75.0);
        // Unattracted patrons walk straight across the screen.
        // Spawn at 740 (past the window edge), target 840 (past
        // the 790 despawn threshold) so they walk across.
        // Idle patrons render only in the bottom 128px: y in
        // [-360, -232).
        let x = if direction > 0.0 { -740.0 } else { 740.0 };
        let y = rng.gen_range(-360.0..-232.0);
        let target = if direction > 0.0 {
            Vec2::new(840.0, y)
        } else {
            Vec2::new(-840.0, y)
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
            common::spawn_person(
                parent,
                Color::Srgba(Srgba::new(1.0, 0.0, 0.0, 1.0)),
                &mut mesh_assets,
                &mut material_assets,
            );
        });

        let name = name_pool
            .get_unique_name(patron_id)
            .unwrap_or_else(|| format!("Patron {}", i));
        commands.entity(patron_id).insert(EntityName(name));
    }
}

fn init_rent(mut commands: Commands) {
    commands.insert_resource(RentLedger::default());
}

fn handle_input(
    mut next_state: ResMut<NextState<GameStates>>,
    button_input: Res<ButtonInput<KeyCode>>,
) {
    if button_input.any_pressed(keys()) {
        next_state.set(GameStates::LevelOne);
    }
}

fn handle_game_over_input(
    mut next_state: ResMut<NextState<GameStates>>,
    mut money: ResMut<Money>,
    mut clock: ResMut<day::DayClock>,
    mut phase: ResMut<day::DayPhase>,
    mut wage_ledger: ResMut<wages::WageLedger>,
    mut rent_ledger: ResMut<RentLedger>,
    button_input: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    game_over_query: Query<Entity, With<GameOverScreen>>,
) {
    if !button_input.any_pressed(keys()) {
        return;
    }
    for entity in game_over_query.iter() {
        commands.entity(entity).despawn();
    }
    *money = Money::default();
    *clock = day::DayClock::default();
    *phase = day::DayPhase::default();
    *wage_ledger = wages::WageLedger::default();
    *rent_ledger = RentLedger::default();
    next_state.set(GameStates::TitleScreen);
    splash_page::spawn_splash_page(&mut commands);
}

fn keys() -> [KeyCode; 10] {
    [
        KeyCode::Space,
        KeyCode::Enter,
        KeyCode::KeyW,
        KeyCode::KeyA,
        KeyCode::KeyS,
        KeyCode::KeyD,
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
    ]
}
