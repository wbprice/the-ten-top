use bevy::prelude::*;
use rand::Rng;
mod common;
mod cooler;
mod cutting_board;
mod day;
mod food;
mod game_state;
mod griddle;
mod countertop;
mod ingredient;
mod mess;
mod moveable;
mod patron;
mod plate;
mod purchase;
mod recipe;
mod register;
mod rent;
mod scene;
mod splash_page;
mod table;
mod trash_can;
mod wages;
mod worker;
mod workstation;

use common::EntityName;
use common::{Dimensions, Movement, Position, Role, name_pool::NamePool};
use game_state::{GameStates, Money};
use patron::{Craving, Patron, PatronState};
use register::{Register, RegisterQueue};
use rent::{GameOverScreen, RentLedger};
use worker::Worker;
use workstation::{WorkStation, WorkStationSide};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins((
            common::CommonPlugin,
            common::nav::NavPlugin,
            cooler::systems::CoolerPlugin,
            cutting_board::CuttingBoardPlugin,
            griddle::GriddlePlugin,
            plate::PlatePlugin,
            purchase::PurchasePlugin,
            day::systems::DayPlugin,
            food::systems::FoodPlugin,
            game_state::GameStatePlugin,
            ingredient::systems::IngredientPlugin,
            mess::MessPlugin,
            moveable::MoveablePlugin,
            patron::systems::PatronPlugin,
        ))
        // Bevy's `Plugins` tuple impl caps at 16; the rest go here.
        .add_plugins((
            register::RegisterPlugin,
            rent::systems::RentPlugin,
            countertop::CountertopPlugin,
            scene::ScenePlugin,
            splash_page::SplashPlugin,
            table::TablePlugin,
            trash_can::TrashCanPlugin,
            wages::systems::WagesPlugin,
            worker::systems::WorkerPlugin,
            workstation::WorkStationPlugin,
        ))
        .add_systems(
            OnEnter(GameStates::Shopping),
            splash_page::despawn_title_screen,
        )
        .add_systems(OnEnter(GameStates::Gameplay), spawn_initial_scene)
        .add_systems(
            Update,
            (
                handle_input.run_if(in_state(GameStates::TitleScreen)),
                handle_game_over_input.run_if(in_state(GameStates::GameOver)),
                handle_continue_input
                    .run_if(in_state(GameStates::Gameplay))
                    .run_if(resource_equals::<day::DayPhase>(day::DayPhase::Summary)),
            ),
        )
        .run();
}

pub fn spawn_initial_scene(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    window_query: Query<&Window>,
    mut name_pool: ResMut<NamePool>,
) {
    let _window = window_query.iter().next().expect("Window not found");

    // Food truck behind the counter (visual only: no Position /
    // Dimensions, so it never enters the nav obstacle set).
    let truck_id = commands
        .spawn((
            scene::FoodTruck,
            Mesh2d(mesh_assets.add(Rectangle::new(512.0, 128.0))),
            MeshMaterial2d(material_assets.add(Color::srgb(0.4, 0.6, 0.8))),
            Transform::from_xyz(0.0, 288.0, -2.0),
        ))
        .id();
    commands.entity(truck_id).with_children(|parent| {
        parent.spawn((
            Mesh2d(mesh_assets.add(Rectangle::new(128.0, 48.0))),
            MeshMaterial2d(material_assets.add(Color::srgb(0.1, 0.1, 0.2))),
            Transform::from_xyz(0.0, 0.0, 1.0),
        ));
    });

    // Sidewalk strip across the bottom 128px (visual only).
    commands.spawn((
        scene::Sidewalk,
        Mesh2d(mesh_assets.add(Rectangle::new(1280.0, 128.0))),
        MeshMaterial2d(material_assets.add(Color::srgb(0.85, 0.85, 0.85))),
        Transform::from_xyz(0.0, -296.0, -2.0),
    ));

    // Countertop: an L of 32x32 modules in front of the food truck
    // (horizontal row at y=128, vertical leg at x=-48). Gray top,
    // slate-blue bottom, rounded outer corners; impassable via
    // Position + Dimensions in the nav grid.
    let countertop_positions: Vec<Vec2> = vec![
        Vec2::new(-48.0, 128.0),
        Vec2::new(-16.0, 128.0),
        Vec2::new(16.0, 128.0),
        Vec2::new(48.0, 128.0),
        Vec2::new(-48.0, 160.0),
    ];
    for pos in &countertop_positions {
        countertop::systems::spawn_countertop(
            &mut commands,
            &mut mesh_assets,
            &mut material_assets,
            *pos,
            &countertop_positions,
        );
    }

    // Restaurant wall: a 32px-thick border around the interior.
    // The north/west/east walls sit on the window bounds; the
    // south wall sits at the top of the sidewalk band (y = -248),
    // leaving the 128px sidewalk as outside traffic. The front
    // entrance is a 32px gap in the south wall at x = 0 (the
    // 64px-wide inflated gap leaves exactly the cells (-1, -8)
    // and (0, -8) at (-16, -248) and (16, -248) walkable). Walls
    // carry Position + Dimensions so
    // `build_nav_grid` blocks A* across them. The west/east
    // walls run from the top of the window down only to the top
    // of the sidewalk (y = -232, the south wall's bottom edge)
    // so they never extend onto the sidewalk; the south wall's
    // inflation covers the vertical walls' end, so the corners
    // stay sealed. z = 0, like the other obstacles.
    for (x, y, width, height) in [
        // North wall across the top of the window.
        (0.0, 344.0, 1280.0, 32.0),
        // West and east walls at the window bounds, from the top
        // of the window to the top of the sidewalk (y = -232).
        (-624.0, 56.0, 32.0, 576.0),
        (624.0, 56.0, 32.0, 576.0),
        // South wall: two segments flanking the 32px entrance gap
        // at x = 0. Each segment is 640px (20 modules) wide,
        // centered at ±352 so the inflated rects stop at ±16.
        (-352.0, -248.0, 640.0, 32.0),
        (352.0, -248.0, 640.0, 32.0),
    ] {
        commands.spawn((
            scene::Wall,
            Position { x, y },
            Dimensions { width, height },
            Mesh2d(mesh_assets.add(Rectangle::new(width, height))),
            MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.7, 0.55, 0.4, 1.0)))),
            Transform::from_xyz(x, y, 0.0),
        ));
    }

    // Spawn the Register in the center of the screen
    commands.spawn((
        Position { x: 0.0, y: 0.0 },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        Register {
            // Only hamburgers (spec 048).
            cravings: vec![Craving::Hamburger],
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

    // Spawner entities are deprecated (spec 048): food is created
    // by workers on the plate, ingredients arrive via the cooler.
    // Spawn a Cutting Board at (256, 200).
    commands.spawn((
        Position { x: 256.0, y: 200.0 },
        Dimensions {
            width: 64.0,
            height: 64.0,
        },
        cutting_board::CuttingBoard::default(),
        WorkStation {
            side: WorkStationSide::South,
        },
        Mesh2d(mesh_assets.add(Rectangle::new(64.0, 64.0))),
        MeshMaterial2d(material_assets.add(Color::Srgba(Srgba::new(0.8, 0.5, 0.3, 1.0)))),
        Transform::from_xyz(256.0, 200.0, 0.0),
    ));

    // Cooler beside the Cutting Board (spec 042): bulk ingredient
    // stock, initially 50 of each (Patty, Bun, Tomato, Cheese).
    // Pulls happen in front of it.
    commands.spawn((
        Position { x: 384.0, y: 200.0 },
        Dimensions {
            width: 64.0,
            height: 64.0,
        },
        cooler::Cooler::default(),
        WorkStation {
            side: WorkStationSide::South,
        },
        Mesh2d(mesh_assets.add(Rectangle::new(64.0, 64.0))),
        MeshMaterial2d(material_assets.add(Color::srgb(0.35, 0.55, 0.75))),
        Transform::from_xyz(384.0, 200.0, 0.0),
    ));

    // Plate beside the Cooler (spec 044): 32x32 circle, distinct
    // from the cutting board at (256, 200). Assembly surface for
    // processed ingredients; front spot (512, 152).
    commands.spawn((
        Position { x: 512.0, y: 200.0 },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        plate::Plate::default(),
        WorkStation {
            side: WorkStationSide::South,
        },
        Mesh2d(mesh_assets.add(Circle::new(16.0))),
        MeshMaterial2d(material_assets.add(Color::srgb(0.92, 0.92, 0.92))),
        Transform::from_xyz(512.0, 200.0, 0.0),
    ));

    // Griddle beside the Plate (spec 046): 64x64, distinct from the
    // cutting board at (256, 200) and the plate at (512, 200).
    // Exchanges a carried Patty for a CookedPatty; front spot
    // (560, 136). At (640, 200) the front spot maps to grid cell
    // x = 20, outside the nav grid, so workers could never reach it.
    commands.spawn((
        Position { x: 560.0, y: 200.0 },
        Dimensions {
            width: 64.0,
            height: 64.0,
        },
        griddle::Griddle {},
        WorkStation {
            side: WorkStationSide::South,
        },
        Mesh2d(mesh_assets.add(Rectangle::new(64.0, 64.0))),
        MeshMaterial2d(material_assets.add(Color::srgb(0.4, 0.4, 0.4))),
        Transform::from_xyz(560.0, 200.0, 0.0),
    ));

    // Spawn tables in the bottom half: one 2-seat, one 4-seat, one 6-seat.
    // Widths are whole 32x32 modules, wide enough for the 56px
    // seat row; heights are capped at 64px (2 modules).
    for (x, y, seats, width, height) in [
        (-160.0, -120.0, 2, 64.0, 64.0),
        (0.0, -140.0, 4, 96.0, 64.0),
        (160.0, -120.0, 6, 160.0, 64.0),
    ] {
        let table_seat_positions = table::seat_positions(Vec2::new(x, y), seats);
        commands.spawn((
            Position { x, y },
            Dimensions { width, height },
            table::Table {
                seats,
                seat_positions: table_seat_positions.clone(),
            },
            moveable::Moveable {},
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
        // Idle patrons render only in the bottom 128px, but the
        // wall's 32px thickness at the top of the sidewalk band
        // (y = -248) separates the interior from the sidewalk:
        // crossing patrons walk a direct line, so their spawn
        // row must stay south of the wall (y < -264).
        let x = if direction > 0.0 { -740.0 } else { 740.0 };
        let y = rng.gen_range(-360.0..-264.0);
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

fn handle_input(
    mut next_state: ResMut<NextState<GameStates>>,
    button_input: Res<ButtonInput<KeyCode>>,
) {
    if button_input.any_pressed(keys()) {
        next_state.set(GameStates::Shopping);
    }
}

fn handle_game_over_input(
    mut next_state: ResMut<NextState<GameStates>>,
    mut money: ResMut<Money>,
    mut clock: ResMut<day::DayClock>,
    mut phase: ResMut<day::DayPhase>,
    mut wage_ledger: ResMut<wages::WageLedger>,
    mut rent_ledger: ResMut<RentLedger>,
    mut day_ledger: ResMut<day::DayLedger>,
    mut continue_request: ResMut<day::ContinueRequest>,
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
    *day_ledger = day::DayLedger::default();
    *continue_request = day::ContinueRequest::default();
    next_state.set(GameStates::TitleScreen);
    splash_page::spawn_splash_page(&mut commands);
}

/// Sets the continue request while the day summary is up; gated on
/// `Summary`, so presses during any other phase cannot reach the
/// transition. Consumed by `day::systems::summary_continue_system`.
fn handle_continue_input(
    mut request: ResMut<day::ContinueRequest>,
    button_input: Res<ButtonInput<KeyCode>>,
) {
    if button_input.any_pressed(keys()) {
        request.0 = true;
    }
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
