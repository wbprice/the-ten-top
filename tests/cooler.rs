//! Tests for the cooler entity (spec 042): bulk patty stock spawned
//! with the scene, worker pulls from in front of it, the carried
//! ingredient follows the worker, idle routing to the cooler front,
//! and the day-boundary stock reset.

mod harness;

use bevy::prelude::*;
use ten_top::common::nav::{NavGrid, Path};
use ten_top::common::{Dimensions, Movement, Position};
use ten_top::cooler::Cooler;
use ten_top::day::DayPhase;
use ten_top::ingredient::{Ingredient, IngredientKind};
use ten_top::worker::{Carrying, Worker};

/// Cooler geometry fixed by spec 042.
const COOLER_X: f32 = 384.0;
const COOLER_Y: f32 = 200.0;
const COOLER_SIZE: f32 = 64.0;

/// Stock of the scene's single cooler.
fn stock_of(app: &mut App) -> Vec<(IngredientKind, u32)> {
    let mut q = app.world_mut().query::<&Cooler>();
    q.iter(app.world())
        .next()
        .expect("a cooler")
        .stock
        .clone()
}

/// The first worker in the world.
fn first_worker(app: &mut App) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Worker)>();
    q.iter(app.world())
        .next()
        .expect("the scene spawns workers")
        .0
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
        path.waypoints
            .iter()
            .any(|w| (w.x - COOLER_X).abs() > 1.0),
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

    harness::step(&mut app);

    assert_eq!(stock_of(&mut app), vec![(IngredientKind::Patty, 49)]);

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
fn test_cooler_spawns_with_patty_stock() {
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
    assert_eq!(cooler.stock, vec![(IngredientKind::Patty, 50)]);
}