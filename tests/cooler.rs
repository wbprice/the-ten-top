//! Tests for the cooler entity (spec 042): bulk patty stock spawned
//! with the scene, worker pulls from in front of it, the carried
//! ingredient follows the worker, idle routing to the cooler front,
//! and the day-boundary stock reset.

mod harness;

use bevy::prelude::*;
use ten_top::common::nav::{NavGrid, Path, compute_path};
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::cooler::Cooler;
use ten_top::day::{DayClock, DayPhase};
use ten_top::ingredient::{Ingredient, IngredientKind};
use ten_top::patron::Patron;
use ten_top::worker::{Carrying, Delivery, CurrentTask, OrderStep, Worker};

/// Give a worker a hamburger order at the PullPatty step so
/// the order-gated cooler pull fires (spec 052).
fn insert_pull_patty_order(app: &mut App, worker: Entity) {
    let patron = app.world_mut().spawn_empty().id();
    app.world_mut().entity_mut(worker).insert(CurrentTask {
        patron,
        step: OrderStep::PullPatty,
    });
}
use ten_top::workstation::{WorkStation, WorkStationSide};

/// Cooler geometry fixed by spec 042.
const COOLER_X: f32 = 384.0;
const COOLER_Y: f32 = 200.0;
const COOLER_SIZE: f32 = 64.0;

/// Stock of the scene's single cooler.
fn stock_of(app: &mut App) -> Vec<(IngredientKind, u32)> {
    let mut q = app.world_mut().query::<&Cooler>();
    q.iter(app.world()).next().expect("a cooler").stock.clone()
}

/// The first worker in the world.
fn first_worker(app: &mut App) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Worker)>();
    q.iter(app.world())
        .next()
        .expect("the scene spawns workers")
        .0
}

/// A cooler at the spec position with the given stock (unit-style,
/// no scene).
fn spawn_cooler(app: &mut App, stock: Vec<(IngredientKind, u32)>) -> Entity {
    app.world_mut()
        .spawn((
            Position {
                x: COOLER_X,
                y: COOLER_Y,
            },
            Dimensions {
                width: COOLER_SIZE,
                height: COOLER_SIZE,
            },
            Cooler { stock },
            WorkStation {
                side: WorkStationSide::South,
            },
        ))
        .id()
}

/// A worker at (x, y) (worker_delivery.rs style, unit-style).
fn spawn_worker(app: &mut App, x: f32, y: f32) -> Entity {
    app.world_mut()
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
        .id()
}

/// Number of ingredient entities in the world.
fn count_ingredients(app: &mut App) -> usize {
    let mut q = app.world_mut().query::<&Ingredient>();
    q.iter(app.world()).count()
}

/// The cooler's bottom edge y (spec position: 200 - 64/2).
const COOLER_EDGE_Y: f32 = COOLER_Y - COOLER_SIZE / 2.0;

#[test]
fn test_pull_range_64px_no_pull() {
    let mut app = harness::build_app();
    spawn_cooler(&mut app, vec![(IngredientKind::Patty, 50)]);
    // 64px below the bottom edge: outside the 32px pull band.
    spawn_worker(&mut app, COOLER_X, COOLER_EDGE_Y - 64.0);
    app.add_systems(Update, ten_top::cooler::systems::cooler_pull_system);
    harness::step(&mut app);
    assert_eq!(
        stock_of(&mut app),
        vec![(IngredientKind::Patty, 50)],
        "out-of-range worker does not pull"
    );
    assert_eq!(count_ingredients(&mut app), 0);
}

#[test]
fn test_pull_wrong_side_no_pull() {
    let mut app = harness::build_app();
    spawn_cooler(&mut app, vec![(IngredientKind::Patty, 50)]);
    // 10px north of the bottom edge: inside the cooler body, on the
    // wrong side of the south-facing edge (spec 043 side check).
    spawn_worker(&mut app, COOLER_X, COOLER_EDGE_Y + 10.0);
    app.add_systems(Update, ten_top::cooler::systems::cooler_pull_system);
    harness::step(&mut app);
    assert_eq!(
        stock_of(&mut app),
        vec![(IngredientKind::Patty, 50)],
        "a worker on the wrong side does not pull"
    );
    assert_eq!(count_ingredients(&mut app), 0);
}

#[test]
fn test_pull_horizontal_overshoot_no_pull() {
    let mut app = harness::build_app();
    spawn_cooler(&mut app, vec![(IngredientKind::Patty, 50)]);
    // 30px below the bottom edge but 100px east of the cooler span:
    // nearest endpoint is ~74px away, outside the 32px band.
    spawn_worker(&mut app, COOLER_X + 100.0, COOLER_EDGE_Y - 30.0);
    app.add_systems(Update, ten_top::cooler::systems::cooler_pull_system);
    harness::step(&mut app);
    assert_eq!(stock_of(&mut app), vec![(IngredientKind::Patty, 50)]);
    assert_eq!(count_ingredients(&mut app), 0);
}

#[test]
fn test_empty_stock_no_pull() {
    let mut app = harness::build_app();
    spawn_cooler(&mut app, vec![]);
    // Exactly at the front spot: in range, but nothing to pull.
    spawn_worker(&mut app, COOLER_X, COOLER_EDGE_Y - 32.0);
    app.add_systems(Update, ten_top::cooler::systems::cooler_pull_system);
    harness::step(&mut app);
    assert_eq!(stock_of(&mut app), vec![]);
    assert_eq!(count_ingredients(&mut app), 0);
}

#[test]
fn test_busy_workers_no_pull() {
    let mut app = harness::build_app();
    spawn_cooler(&mut app, vec![(IngredientKind::Patty, 50)]);
    // Worker mid-delivery: holds Delivery.
    {
        let food = app.world_mut().spawn_empty().id();
        let patron = app.world_mut().spawn_empty().id();
        let w = spawn_worker(&mut app, COOLER_X, COOLER_EDGE_Y - 32.0);
        app.world_mut().entity_mut(w).insert(Delivery {
            food,
            patron,
            carried: false,
        });
    }
    // Worker already carrying: holds Carrying.
    {
        let ingredient = app.world_mut().spawn_empty().id();
        let w = spawn_worker(&mut app, COOLER_X + 10.0, COOLER_EDGE_Y - 32.0);
        app.world_mut()
            .entity_mut(w)
            .insert(Carrying { ingredient });
    }
    app.add_systems(Update, ten_top::cooler::systems::cooler_pull_system);
    harness::step(&mut app);
    assert_eq!(
        stock_of(&mut app),
        vec![(IngredientKind::Patty, 50)],
        "busy workers do not pull"
    );
    assert_eq!(count_ingredients(&mut app), 0);
}

#[test]
fn test_carry_gate_blocks_second_pull() {
    let mut app = harness::build_app();
    spawn_cooler(&mut app, vec![(IngredientKind::Patty, 50)]);
    let worker = spawn_worker(&mut app, COOLER_X, COOLER_EDGE_Y - 32.0);
    insert_pull_patty_order(&mut app, worker);
    app.add_systems(Update, ten_top::cooler::systems::cooler_pull_system);
    harness::step(&mut app);
    assert_eq!(stock_of(&mut app), vec![(IngredientKind::Patty, 49)]);
    // Second frame: the worker still carries — the Carrying gate
    // blocks a second pull (decision 4: no cooldown timer).
    harness::step(&mut app);
    assert_eq!(stock_of(&mut app), vec![(IngredientKind::Patty, 49)]);
    assert_eq!(count_ingredients(&mut app), 1);
}

#[test]
fn test_cooler_blocks_nav() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    harness::register_systems(&mut app);
    harness::step(&mut app);

    let grid = app.world().resource::<NavGrid>();
    let (coord, in_bounds) = NavGrid::world_to_grid((COOLER_X, COOLER_Y));
    assert!(in_bounds);
    assert!(
        grid.is_blocked(coord),
        "the cooler's center cell should be blocked"
    );
    let (front, _) = NavGrid::world_to_grid((COOLER_X, COOLER_Y - 64.0));
    assert!(
        !grid.is_blocked(front),
        "the cell in front of the cooler stays walkable"
    );

    // A route crossing the cooler's column must detour around it
    // instead of being cleared as unreachable.
    let walker = app
        .world_mut()
        .spawn((
            Position {
                x: COOLER_X,
                y: 100.0,
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: Some(Vec2::new(COOLER_X, 300.0)),
            },
        ))
        .id();
    harness::step(&mut app);
    let path = app
        .world()
        .get::<Path>(walker)
        .expect("the route should detour around the cooler, not be cleared");
    assert!(
        path.waypoints.iter().any(|w| (w.x - COOLER_X).abs() > 1.0),
        "waypoints should bend around the cooler"
    );
}

#[test]
fn test_pull_decrements_stock_and_spawns_carried_ingredient() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    harness::register_systems(&mut app);
    // Pulling is Open-gated; force the day open.
    app.insert_resource(DayPhase::Open);

    // Consume the day-1 scene reset (`last_reset_day` starts at 0,
    // `DayClock` starts at day 1): it would otherwise despawn the
    // pulled ingredient in the same frame it spawns.
    harness::step(&mut app);

    // Park a worker at the cooler's front spot: 28px below the bottom
    // edge — inside the 32px band, with room for one frame of walking
    // drift before the pull fires. Motion state is cleared so the
    // worker re-plans from where it stands.
    let worker = first_worker(&mut app);
    {
        let mut worker_ent = app.world_mut().entity_mut(worker);
        let mut pos = worker_ent.get_mut::<Position>().unwrap();
        pos.x = COOLER_X;
        pos.y = COOLER_Y - COOLER_SIZE / 2.0 - 28.0;
        if let Some(mut movement) = worker_ent.get_mut::<Movement>() {
            movement.target = None;
        }
        if worker_ent.contains::<Path>() {
            worker_ent.remove::<Path>();
        }
    }
    insert_pull_patty_order(&mut app, worker);

    harness::step(&mut app);

    assert_eq!(
        stock_of(&mut app),
        vec![
            (IngredientKind::Patty, 49),
            (IngredientKind::Bun, 50),
            (IngredientKind::Tomato, 50),
            (IngredientKind::Cheese, 50),
        ]
    );

    let mut ing_q = app.world_mut().query::<(Entity, &Ingredient, &Position)>();
    let (ing_ent, _ing, ing_pos) = ing_q
        .iter(app.world())
        .next()
        .expect("the pull spawns one ingredient");
    let carried = app
        .world()
        .get::<Carrying>(worker)
        .expect("the worker carries the pulled ingredient");
    assert_eq!(carried.ingredient, ing_ent);
    // Carry sync glues the ingredient to the worker.
    let worker_pos = app.world().get::<Position>(worker).unwrap();
    assert_eq!((ing_pos.x, ing_pos.y), (worker_pos.x, worker_pos.y));
}

#[test]
fn test_carried_ingredient_follows_worker() {
    let mut app = harness::build_app();
    spawn_cooler(&mut app, vec![(IngredientKind::Patty, 50)]);
    let worker = spawn_worker(&mut app, COOLER_X, COOLER_EDGE_Y - 32.0);
    insert_pull_patty_order(&mut app, worker);
    // Aim the worker away from the cooler: it pulls on the first
    // frame, then walks west with the ingredient glued to it.
    app.world_mut()
        .entity_mut(worker)
        .get_mut::<Movement>()
        .unwrap()
        .target = Some(Vec2::new(COOLER_X - 200.0, COOLER_EDGE_Y - 32.0));
    app.insert_resource(NavGrid::from_obstacles(&[]));
    app.add_systems(
        Update,
        (
            compute_path,
            ten_top::cooler::systems::cooler_pull_system,
            ten_top::worker::systems::worker_movement_system,
            ten_top::worker::systems::worker_carry_sync_system,
        )
            .chain(),
    );
    for _ in 0..10 {
        harness::step(&mut app);
    }
    let wpos = *app.world().get::<Position>(worker).unwrap();
    let mut ing_q = app.world_mut().query::<(&Ingredient, &Position)>();
    let (ing, ipos) = ing_q
        .iter(app.world())
        .next()
        .expect("the pulled ingredient still exists");
    assert_eq!(ing.kind, IngredientKind::Patty);
    assert_eq!(
        (wpos.x, wpos.y),
        (ipos.x, ipos.y),
        "the carried ingredient follows the worker"
    );
}
#[test]
fn test_idle_worker_returns_home() {
    let mut app = harness::build_app();
    spawn_cooler(&mut app, vec![(IngredientKind::Patty, 50)]);
    // One idle worker away from home (and the cooler), and one
    // already carrying (the Carrying gate must keep it put).
    // Idle workers no longer wander to stations (spec 052).
    let idle = spawn_worker(&mut app, 100.0, 100.0);
    // Home is (0, 0), not the spawn position.
    if let Some(mut w) = app
        .world_mut()
        .entity_mut(idle)
        .get_mut::<ten_top::worker::Worker>()
    {
        w.home = Vec2::new(0.0, 0.0);
    }
    let carrier = spawn_worker(&mut app, 64.0, 64.0);
    let ingredient = app.world_mut().spawn_empty().id();
    app.world_mut()
        .entity_mut(carrier)
        .insert(Carrying { ingredient });
    app.add_systems(Update, ten_top::worker::systems::worker_idle_system);
    harness::step(&mut app);

    assert_eq!(
        app.world().get::<Movement>(idle).unwrap().target,
        Some(Vec2::new(0.0, 0.0)),
        "idle workers return home, not to the cooler front"
    );
    assert_eq!(
        app.world().get::<Movement>(carrier).unwrap().target,
        None,
        "a carrying worker is not re-assigned"
    );
}
#[test]
fn test_day_advance_restores_stock() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    harness::register_systems(&mut app);
    // Pulling is Open-gated; force the day open.
    app.insert_resource(DayPhase::Open);

    // Consume the day-1 scene reset, then pull once: stock 49.
    harness::step(&mut app);
    let worker = first_worker(&mut app);
    {
        let mut worker_ent = app.world_mut().entity_mut(worker);
        let mut pos = worker_ent.get_mut::<Position>().unwrap();
        pos.x = COOLER_X;
        pos.y = COOLER_EDGE_Y - 28.0;
        if let Some(mut movement) = worker_ent.get_mut::<Movement>() {
            movement.target = None;
        }
        if worker_ent.contains::<Path>() {
            worker_ent.remove::<Path>();
        }
    }
    insert_pull_patty_order(&mut app, worker);
    harness::step(&mut app);
    assert_eq!(
        stock_of(&mut app),
        vec![
            (IngredientKind::Patty, 49),
            (IngredientKind::Bun, 50),
            (IngredientKind::Tomato, 50),
            (IngredientKind::Cheese, 50),
        ]
    );

    // Force the close conditions the day-time tests set up: no
    // patrons, every worker standing at home, day at its last
    // instant, phase Closing. One frame then advances the day and
    // `reset_scene_system` restores the stock (day-advance pattern
    // from tests/day_time.rs).
    {
        let mut clock = app.world_mut().get_resource_mut::<DayClock>().unwrap();
        clock.day = 1;
        clock.elapsed = 0.0;
    }
    app.insert_resource(DayPhase::Closing);
    let patrons: Vec<Entity> = {
        let mut q = app.world_mut().query::<(Entity, &Patron)>();
        q.iter(app.world()).map(|(e, _)| e).collect()
    };
    for patron in patrons {
        app.world_mut().despawn(patron);
    }
    {
        let workers: Vec<Entity> = {
            let mut q = app.world_mut().query::<(Entity, &Worker)>();
            q.iter(app.world()).map(|(e, _)| e).collect()
        };
        for entity in workers {
            let mut ent = app.world_mut().entity_mut(entity);
            let home = ent.get::<Worker>().unwrap().home;
            if let Some(mut pos) = ent.get_mut::<Position>() {
                pos.x = home.x;
                pos.y = home.y;
            }
            if let Some(mut movement) = ent.get_mut::<Movement>() {
                movement.target = None;
            }
            if let Some(mut worker) = ent.get_mut::<Worker>() {
                worker.is_busy = false;
            }
            if ent.contains::<Path>() {
                ent.remove::<Path>();
            }
            // The plate system may have assigned `Placing` (is_busy)
            // to the carrying worker during the pull step; a forced
            // close stands the worker down like `day_close_workers`.
            if ent.contains::<ten_top::worker::Placing>() {
                ent.remove::<ten_top::worker::Placing>();
            }
        }
    }

    harness::step(&mut app);

    assert_eq!(
        app.world().resource::<DayClock>().day,
        2,
        "the day advanced"
    );
    assert_eq!(
        stock_of(&mut app),
        vec![
            (IngredientKind::Patty, 50),
            (IngredientKind::Bun, 50),
            (IngredientKind::Tomato, 50),
            (IngredientKind::Cheese, 50),
        ]
    );
}
#[test]
fn test_cooler_spawns_with_full_stock() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);

    let mut q = app.world_mut().query::<(&Cooler, &Position, &Dimensions)>();
    let (cooler, pos, dims) = q
        .iter(app.world())
        .next()
        .expect("the scene should spawn a cooler");
    assert_eq!((pos.x, pos.y), (COOLER_X, COOLER_Y));
    assert_eq!((dims.width, dims.height), (COOLER_SIZE, COOLER_SIZE));
    assert_eq!(
        cooler.stock,
        vec![
            (IngredientKind::Patty, 50),
            (IngredientKind::Bun, 50),
            (IngredientKind::Tomato, 50),
            (IngredientKind::Cheese, 50),
        ]
    );
}
