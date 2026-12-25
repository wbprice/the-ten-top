//! Headless test harness for the game: a display-free `App` running the
//! real game systems, stepping one fixed 1/60s frame at a time.
//!
//! Tests that only need a scene call `build_app()` then `spawn_scene()`;
//! tests that need controlled state spawn entities directly via
//! `Commands` and assert on components via `World` queries.
//!
//! `register_systems` mirrors `src/main.rs` (gated to `LevelOne`, except
//! `handle_input`, which needs `ButtonInput`; the harness sets the state
//! directly instead).

use std::time::Duration;

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use rand::Rng;

use ten_top::common::name_pool::NamePool;
use ten_top::common::nav::{
    build_nav_grid, compute_path, hatch_render_system, Hatch, NavGrid, Path,
};
use ten_top::common::{Dimensions, EntityName, Movement, Position, Role};
use ten_top::cutting_board;
use ten_top::day::systems::{
    day_banner_system, day_clock_system, day_clock_ui_system, day_close_patrons_system,
    day_close_workers_system, fade_overlay_system, reset_scene_system, DayClockText,
};
use ten_top::day::{self, DayClock, DayPhase};
use ten_top::food;
use ten_top::game_state::{GameStates, MessSpawnChance, Money, PatronSpawnerTimer};
use ten_top::ingredient;
use ten_top::mess;
use ten_top::patron;
use ten_top::patron::{Craving, Patron, PatronState};
use ten_top::register::{Register, RegisterQueue, WaitingQueue};
use ten_top::rent::{GameOverScreen, RentLedger};
use ten_top::table;
use ten_top::wages::{Paid, WageLedger};
use ten_top::worker::{self, Worker};

/// Builds the harness `App`: `MinimalPlugins` + `AssetPlugin` +
/// `StatesPlugin`, the game's registered types and resources, and a
/// `ManualDuration(1/60s)` time strategy. A `Startup` system spawns the
/// fake `Window` entity (1280x720) the game systems expect.
pub fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(AssetPlugin::default())
        .add_plugins(StatesPlugin)
        .init_asset::<Mesh>()
        .init_asset::<ColorMaterial>()
        .init_state::<GameStates>()
        .init_resource::<NamePool>()
        .register_type::<Position>()
        .register_type::<Dimensions>()
        .register_type::<Worker>()
        .register_type::<worker::Delivery>()
        .register_type::<Patron>()
        .register_type::<Register>()
        .register_type::<RegisterQueue>()
        .register_type::<WaitingQueue>()
        .register_type::<Movement>()
        .register_type::<patron::ThoughtBubble>()
        .register_type::<patron::BubbleTimer>()
        .register_type::<patron::QueueVariance>()
        .register_type::<patron::FoodRequest>()
        .register_type::<patron::OrderTimer>()
        .register_type::<patron::MealChoice>()
        .register_type::<patron::DiningTimer>()
        .register_type::<food::Food>()
        .register_type::<food::FoodSpawner>()
        .register_type::<ingredient::Ingredient>()
        .register_type::<ingredient::IngredientSpawner>()
        .register_type::<cutting_board::CuttingBoard>()
        .register_type::<table::Table>()
        .register_type::<table::Seated>()
        .register_type::<NavGrid>()
        .register_type::<Path>()
        .register_type::<Hatch>()
        .register_type::<ten_top::trash_can::TrashCan>()
        .register_type::<ten_top::trash_can::TrashLevel>()
        .register_type::<ten_top::trash_can::TakingOut>()
        .register_type::<DayClock>()
        .register_type::<DayPhase>()
        .register_type::<WageLedger>()
        .register_type::<Paid>()
        .register_type::<RentLedger>()
        .register_type::<GameOverScreen>()
        .register_type::<Money>()
        .register_type::<MessSpawnChance>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / 60.0,
        )))
        .insert_resource(Money::default())
        .insert_resource(MessSpawnChance::default())
        .insert_resource(ten_top::trash_can::TrashLevel::default())
        .insert_resource(DayClock::default())
        .insert_resource(DayPhase::default())
        .insert_resource(WageLedger::default())
        .insert_resource(RentLedger::default())
        .add_systems(Startup, spawn_fake_window);
    app
}

fn spawn_fake_window(mut commands: Commands) {
    commands.spawn(Window::default());
}

/// Registers the game's real `Update` systems in the same order/chains
/// as `src/main.rs`, gated to `LevelOne`. `handle_input` is omitted —
/// headless has no `ButtonInput`; set `GameStates::LevelOne` directly.
pub fn register_systems(app: &mut App) {
    app.add_systems(
        Update,
        (
            (
                (
                    build_nav_grid.run_if(in_state(GameStates::LevelOne)),
                    worker::systems::worker_idle_system
                        .run_if(in_state(GameStates::LevelOne))
                        .run_if(resource_equals::<DayPhase>(DayPhase::Open)),
                    compute_path.run_if(in_state(GameStates::LevelOne)),
                    hatch_render_system.run_if(in_state(GameStates::LevelOne)),
                )
                    .chain(),
                patron::systems::patron_movement_system.run_if(in_state(GameStates::LevelOne)),
                patron::systems::patron_patience_system.run_if(in_state(GameStates::LevelOne)),
                (
                    patron::systems::seat_assignment_system.run_if(in_state(GameStates::LevelOne)),
                    patron::systems::patron_leaving_system.run_if(in_state(GameStates::LevelOne)),
                )
                    .chain(),
                patron::systems::patron_spawning_system
                    .run_if(in_state(GameStates::LevelOne))
                    .run_if(resource_equals::<DayPhase>(DayPhase::Open)),
                patron::systems::thought_bubble_timer_system.run_if(in_state(GameStates::LevelOne)),
                patron::systems::thought_bubble_follow_system
                    .run_if(in_state(GameStates::LevelOne)),
                patron::systems::thought_bubble_render_system
                    .run_if(in_state(GameStates::LevelOne)),
                patron::systems::thought_bubble_visibility_system
                    .run_if(in_state(GameStates::LevelOne)),
                patron::systems::entity_name_render_system.run_if(in_state(GameStates::LevelOne)),
                patron::systems::name_cleanup_system.run_if(in_state(GameStates::LevelOne)),
                patron::systems::hunger_gain_system
                    .run_if(in_state(GameStates::LevelOne))
                    .run_if(resource_equals::<DayPhase>(DayPhase::Open)),
                patron::systems::patron_attraction_system.run_if(in_state(GameStates::LevelOne)),
                patron::systems::register_queue_system.run_if(in_state(GameStates::LevelOne)),
                food::systems::food_spawner_system.run_if(in_state(GameStates::LevelOne)),
                ingredient::systems::ingredient_spawner_system
                    .run_if(in_state(GameStates::LevelOne)),
                (
                    patron::systems::patron_ordering_system.run_if(in_state(GameStates::LevelOne)),
                    patron::systems::order_timer_system.run_if(in_state(GameStates::LevelOne)),
                    patron::systems::patron_waiting_system.run_if(in_state(GameStates::LevelOne)),
                )
                    .chain(),
            )
                .chain(),
            (
                worker::systems::worker_movement_system.run_if(in_state(GameStates::LevelOne)),
                worker::systems::worker_serving_system.run_if(in_state(GameStates::LevelOne)),
                worker::systems::worker_delivery_system.run_if(in_state(GameStates::LevelOne)),
                worker::systems::worker_cleaning_system
                    .run_if(in_state(GameStates::LevelOne))
                    .run_if(resource_equals::<DayPhase>(DayPhase::Open)),
                worker::systems::worker_take_out_system
                    .run_if(in_state(GameStates::LevelOne))
                    .run_if(resource_equals::<DayPhase>(DayPhase::Open)),
                worker::systems::worker_carry_sync_system.run_if(in_state(GameStates::LevelOne)),
                day_clock_system.run_if(in_state(GameStates::LevelOne)),
                reset_scene_system.run_if(in_state(GameStates::LevelOne)),
                day_close_patrons_system.run_if(in_state(GameStates::LevelOne)),
                day_close_workers_system.run_if(in_state(GameStates::LevelOne)),
                day_clock_ui_system.run_if(in_state(GameStates::LevelOne)),
                fade_overlay_system.run_if(in_state(GameStates::LevelOne)),
                day_banner_system.run_if(in_state(GameStates::LevelOne)),
            )
                .chain(),
            patron::systems::speech_bubble_render_system.run_if(in_state(GameStates::LevelOne)),
            patron::systems::speech_bubble_follow_system.run_if(in_state(GameStates::LevelOne)),
        )
            .chain(),
    );
}

/// Enters `LevelOne` and runs one frame, so `OnEnter(LevelOne)` systems
/// (timers, scene spawn) run before the caller registers `Update`
/// systems and steps.
pub fn enter_level_one(app: &mut App) {
    app.world_mut()
        .get_resource_mut::<bevy::state::state::NextState<GameStates>>()
        .unwrap()
        .set(GameStates::LevelOne);
    app.update();
}

/// Spawns the scene equivalent to `spawn_initial_scene` in `src/main.rs`:
/// register, food spawner, ingredient spawner, cutting board, 3 tables
/// with seat markers, 2 workers, 3 patrons, plus the spawner timers.
/// Must be called before `enter_level_one` — it runs as an `OnEnter`
/// system. Patrons/wokers are deterministic except for their random
/// direction/speed, as in the game.
pub fn spawn_scene(app: &mut App) {
    app.add_systems(
        OnEnter(GameStates::LevelOne),
        (
            spawn_scene_system,
            init_patron_spawner_timer,
            init_food_spawner_timer,
            init_ingredient_spawner_timer,
            setup_day_clock,
            init_rent,
        ),
    );
}

fn init_patron_spawner_timer(mut commands: Commands) {
    commands.insert_resource(PatronSpawnerTimer::default());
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
                DayClockText,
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
            width: bevy::ui::Val::Percent(100.0),
            height: bevy::ui::Val::Percent(100.0),
            ..Default::default()
        },
        bevy::ui::BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
        bevy::ui::ZIndex(999),
        day::FadeOverlay,
    ));
    // "Day N" banner, shown behind the black screen on the next-day
    // advance and hidden once the fade-in completes. Below the
    // overlay (z 900 < 999) so it is revealed as the fade lifts.
    commands.spawn((
        Node {
            width: bevy::ui::Val::Percent(100.0),
            height: bevy::ui::Val::Percent(100.0),
            align_items: bevy::ui::AlignItems::Center,
            justify_content: bevy::ui::JustifyContent::Center,
            ..Default::default()
        },
        Text::new("Day 1"),
        TextFont {
            font_size: FontSize::Px(48.0),
            ..Default::default()
        },
        TextColor(Color::WHITE),
        bevy::ui::ZIndex(900),
        Visibility::Hidden,
        day::DayBanner,
    ));
}

fn init_food_spawner_timer(mut commands: Commands) {
    commands.insert_resource(food::FoodSpawnerTimer::default());
}

fn init_rent(mut commands: Commands) {
    commands.insert_resource(RentLedger::default());
}

fn init_ingredient_spawner_timer(mut commands: Commands) {
    commands.insert_resource(ingredient::IngredientSpawnerTimer::default());
}

fn spawn_scene_system(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    mut name_pool: ResMut<NamePool>,
) {
    // Register at the center of the screen.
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
        WaitingQueue {
            queue: Vec::new(),
            spacing: 24.0,
        },
        Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
        MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(1.0, 0.7, 0.7, 1.0)))),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Food Spawner at the top of the screen.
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

    // Ingredient Spawner beside the Food Spawner.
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

    // Cutting Board beside the Ingredient Spawner.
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

    // Trash can beside the tables.
    commands.spawn((
        Position {
            x: 320.0,
            y: -120.0,
        },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        ten_top::trash_can::TrashCan,
        Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
        MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.3, 0.3, 0.3, 1.0)))),
        Transform::from_xyz(320.0, -120.0, 0.0),
    ));

    // Tables in the bottom half: one 2-seat, one 4-seat, one 6-seat.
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

    // 2 workers in the top half.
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
            ten_top::common::spawn_person(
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

    // 3 patrons in the bottom half.
    let mut rng = rand::thread_rng();
    let cravings = [
        Craving::Taco,
        Craving::Pizza,
        Craving::Hamburger,
        Craving::Fries,
    ];
    for i in 0..3 {
        let direction = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
        let speed = rng.gen_range(25.0..75.0);
        let x = -100.0 + (i as f32 * 100.0);
        let y = -100.0;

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
                    target: None,
                },
                Visibility::default(),
            ))
            .id();
        commands.entity(patron_id).with_children(|parent| {
            ten_top::common::spawn_person(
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

/// Steps the app one fixed 1/60s frame.
pub fn step(app: &mut App) {
    app.update();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harness_builds_and_runs() {
        let mut app = build_app();
        app.update();
        let mut q = app.world_mut().query::<&Window>();
        let window_count = q.iter(&app.world()).count();
        assert_eq!(window_count, 1);
    }

    #[test]
    fn spawn_scene_counts() {
        let mut app = build_app();
        spawn_scene(&mut app);
        register_systems(&mut app);
        enter_level_one(&mut app);
        // One frame of Update systems (patron movement, hunger gain...).
        step(&mut app);

        let world = &mut app.world_mut();
        macro_rules! count_of {
            ($ty:ty) => {{
                let mut q = world.query::<$ty>();
                q.iter(world).count()
            }};
        }
        assert_eq!(count_of!(&Register), 1, "one register");
        assert_eq!(count_of!(&food::FoodSpawner), 1, "one food spawner");
        assert_eq!(
            count_of!(&ingredient::IngredientSpawner),
            1,
            "one ingredient spawner"
        );
        assert_eq!(
            count_of!(&cutting_board::CuttingBoard),
            1,
            "one cutting board"
        );
        assert_eq!(count_of!(&table::Table), 3, "three tables");
        assert_eq!(count_of!(&Worker), 2, "two workers");
        assert_eq!(count_of!(&Patron), 3, "three patrons");
        // Seat markers: 2 + 4 + 6 = 12 circle entities with Position but no
        // other distinguishing component.
        let mut tables = world.query::<&table::Table>();
        let total_seats: usize = tables.iter(world).map(|t| t.seat_positions.len()).sum();
        assert_eq!(total_seats, 12, "seat positions across tables");
        let _ = mess::Mess::default();
    }
}
