//! Tests for the plate (spec 044): `Plate::place` capacity, the
//! processed recipe match via `recipe::match_recipe`, and the
//! `plate_place_system` task (assignment + execution + match).

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::food::Food;
use ten_top::ingredient::{Ingredient, IngredientKind};
use ten_top::patron::Craving;
use ten_top::plate::Plate;
use ten_top::recipe::match_recipe;
use ten_top::worker::{Carrying, CurrentTask, OrderStep, Placing, Worker};
use ten_top::workstation::{WorkStation, WorkStationSide};

#[test]
fn test_place_capacity() {
    let mut plate = Plate::default();
    assert_eq!(plate.capacity, 4);
    assert!(plate.place(IngredientKind::CookedPatty));
    assert!(plate.place(IngredientKind::SlicedTomato));
    assert!(plate.place(IngredientKind::Bun));
    assert!(plate.place(IngredientKind::Cheese));
    assert_eq!(
        plate.contents,
        vec![
            IngredientKind::CookedPatty,
            IngredientKind::SlicedTomato,
            IngredientKind::Bun,
            IngredientKind::Cheese,
        ]
    );
    // Fifth placement is a no-op.
    assert!(!plate.place(IngredientKind::Cheese));
    assert_eq!(plate.contents.len(), 4);
    assert_eq!(
        plate
            .contents
            .iter()
            .filter(|k| **k == IngredientKind::Cheese)
            .count(),
        1
    );
}

#[test]
fn test_match_cheeseburger() {
    let mut contents = vec![
        IngredientKind::CookedPatty,
        IngredientKind::SlicedTomato,
        IngredientKind::Bun,
        IngredientKind::Cheese,
    ];
    assert_eq!(match_recipe(&mut contents), Some(Craving::Cheeseburger));
    assert!(contents.is_empty(), "all four ingredients consumed");
    // Without cheese, the same three fall back to a plain hamburger.
    let mut contents = vec![
        IngredientKind::CookedPatty,
        IngredientKind::SlicedTomato,
        IngredientKind::Bun,
    ];
    assert_eq!(match_recipe(&mut contents), Some(Craving::Hamburger));
}

#[test]
fn test_match_processed_vs_raw() {
    // Processed ingredients satisfy the hamburger recipe.
    let mut contents = vec![
        IngredientKind::CookedPatty,
        IngredientKind::SlicedTomato,
        IngredientKind::Bun,
    ];
    assert_eq!(match_recipe(&mut contents), Some(Craving::Hamburger));
    assert!(contents.is_empty(), "matched ingredients are consumed");

    // Raw ingredients do not satisfy the processed recipe.
    let mut raw = vec![
        IngredientKind::Patty,
        IngredientKind::Tomato,
        IngredientKind::Bun,
    ];
    assert_eq!(match_recipe(&mut raw), None);
    assert_eq!(
        raw,
        vec![
            IngredientKind::Patty,
            IngredientKind::Tomato,
            IngredientKind::Bun,
        ],
        "unmatched contents are left unchanged"
    );
}

#[test]
fn test_match_extras_and_duplicates() {
    // Four ingredients now match the cheeseburger (spec 049).
    let mut contents = vec![
        IngredientKind::CookedPatty,
        IngredientKind::SlicedTomato,
        IngredientKind::Bun,
        IngredientKind::Cheese,
    ];
    assert_eq!(match_recipe(&mut contents), Some(Craving::Cheeseburger));
    assert!(contents.is_empty());

    // A duplicate of a required kind does not block the match, and
    // only one occurrence of each required kind is consumed.
    let mut dup = vec![
        IngredientKind::CookedPatty,
        IngredientKind::SlicedTomato,
        IngredientKind::SlicedTomato,
        IngredientKind::Bun,
    ];
    assert_eq!(match_recipe(&mut dup), Some(Craving::Hamburger));
    assert_eq!(dup, vec![IngredientKind::SlicedTomato]);
}

fn spawn_plate(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            Position { x: 512.0, y: 200.0 },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            Plate::default(),
            WorkStation {
                side: WorkStationSide::South,
            },
        ))
        .id()
}

/// Spawns an ingredient entity at the plate's front spot (512, 152)
/// and a worker carrying it there, with `home` at (0, 0), at the
/// matching `Place*` order step (spec 052).
fn spawn_worker_carrying(app: &mut App, kind: IngredientKind) -> (Entity, Entity) {
    let step = match kind {
        IngredientKind::Bun => OrderStep::PlaceBun,
        IngredientKind::CookedPatty => OrderStep::PlacePatty,
        IngredientKind::SlicedTomato => OrderStep::PlaceTomato,
        _ => OrderStep::PlaceBun,
    };
    let ingredient_id = app
        .world_mut()
        .spawn((
            Position { x: 512.0, y: 152.0 },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            Ingredient { kind },
        ))
        .id();
    let patron = app.world_mut().spawn_empty().id();
    let worker_id = app
        .world_mut()
        .spawn((
            Position { x: 512.0, y: 152.0 },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Worker {
                role: Role::Server,
                is_busy: false,
                home: Vec2::new(0.0, 0.0),
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: None,
            },
            Carrying {
                ingredient: ingredient_id,
            },
            CurrentTask { patron, step },
        ))
        .id();
    (worker_id, ingredient_id)
}

#[test]
fn test_placement_task() {
    let mut app = harness::build_app();
    let plate_id = spawn_plate(&mut app);
    let (worker_id, ingredient_id) = spawn_worker_carrying(&mut app, IngredientKind::Bun);
    app.add_systems(Update, ten_top::plate::systems::plate_place_system);
    harness::step(&mut app);

    let plate = app.world().get::<Plate>(plate_id).expect("plate");
    assert_eq!(plate.contents, vec![IngredientKind::Bun]);
    assert!(
        app.world().get::<Ingredient>(ingredient_id).is_none(),
        "the ingredient entity is despawned"
    );
    assert!(
        app.world().get::<Carrying>(worker_id).is_none(),
        "Carrying is removed"
    );
    assert!(
        app.world().get::<Placing>(worker_id).is_none(),
        "Placing is removed"
    );
    let worker = app.world().get::<Worker>(worker_id).expect("worker");
    assert!(!worker.is_busy, "task is complete: worker is free after placing");
    assert!(app.world().get::<CurrentTask>(worker_id).is_none());
    let movement = app.world().get::<Movement>(worker_id).expect("movement");
    assert_eq!(
        movement.target,
        Some(Vec2::new(0.0, 0.0)),
        "worker returns home after completing the ingredient task"
    );
}

#[test]
fn test_placement_full_plate_no_assign() {
    let mut app = harness::build_app();
    let plate_id = spawn_plate(&mut app);
    {
        let mut plate = app.world_mut().get_mut::<Plate>(plate_id).expect("plate");
        plate.place(IngredientKind::CookedPatty);
        plate.place(IngredientKind::SlicedTomato);
        plate.place(IngredientKind::Bun);
        plate.place(IngredientKind::Cheese);
    }
    let (worker_id, _ingredient_id) = spawn_worker_carrying(&mut app, IngredientKind::Cheese);
    app.add_systems(Update, ten_top::plate::systems::plate_place_system);
    harness::step(&mut app);

    assert!(
        app.world().get::<Placing>(worker_id).is_none(),
        "no assignment on a full plate"
    );
    assert!(
        app.world().get::<Carrying>(worker_id).is_some(),
        "the worker keeps carrying"
    );
    let worker = app.world().get::<Worker>(worker_id).expect("worker");
    assert!(!worker.is_busy);
    assert_eq!(app.world().get::<Movement>(worker_id).unwrap().target, None);
    let plate = app.world().get::<Plate>(plate_id).expect("plate");
    assert_eq!(plate.contents.len(), 4);
}

#[test]
fn test_placement_triggers_match() {
    let mut app = harness::build_app();
    let plate_id = spawn_plate(&mut app);
    {
        let mut plate = app.world_mut().get_mut::<Plate>(plate_id).expect("plate");
        plate.place(IngredientKind::CookedPatty);
        plate.place(IngredientKind::SlicedTomato);
    }
    let (worker_id, _ingredient_id) = spawn_worker_carrying(&mut app, IngredientKind::Bun);
    app.add_systems(Update, ten_top::plate::systems::plate_place_system);
    harness::step(&mut app);

    let mut food_q = app.world_mut().query::<(&Food, &Position)>();
    let foods: Vec<_> = food_q.iter(app.world()).collect();
    assert_eq!(foods.len(), 1, "exactly one food spawns on a match");
    assert_eq!(foods[0].0.craving, Craving::Hamburger);
    assert_eq!((foods[0].1.x, foods[0].1.y), (512.0, 200.0));
    let plate = app.world().get::<Plate>(plate_id).expect("plate");
    assert!(
        plate.contents.is_empty(),
        "matched ingredients are consumed"
    );
    assert!(app.world().get::<Carrying>(worker_id).is_none());
    assert!(
        app.world().get::<CurrentTask>(worker_id).is_none(),
        "ingredient task completes on match"
    );
    assert!(
        app.world().get::<ten_top::worker::Delivery>(worker_id).is_some(),
        "placing worker delivers directly on match"
    );
    assert!(app.world().get::<Worker>(worker_id).unwrap().is_busy);
    assert_eq!(
        app.world().get::<Movement>(worker_id).unwrap().target,
        Some(Vec2::new(512.0, 200.0)),
        "placing worker targets the spawned food"
    );
}
