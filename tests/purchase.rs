//! Tests for ingredient purchasing (spec 049): pure helpers,
//! UI spawn on `Shopping`, `+`/`-` key adjustment, and Start Day
//! entering `Gameplay` with the cooler stocked. Keys are
//! simulated via `ButtonInput<KeyCode>` (inserted manually —
//! no input plugin in the harness). Systems are added ungated.

mod harness;

use bevy::prelude::*;
use ten_top::cooler::Cooler;
use ten_top::game_state::GameStates;
use ten_top::purchase::{PurchaseState, PurchaseUI, adjust, default_quantities, total_cost};

fn set_state(app: &mut App, state: GameStates) {
    app.world_mut()
        .get_resource_mut::<bevy::state::state::NextState<GameStates>>()
        .unwrap()
        .set(state);
    app.update();
}

fn press_key(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
}

#[test]
fn test_default_quantities_and_total() {
    assert_eq!(default_quantities(), [50, 50, 50, 50]);
    assert_eq!(total_cost(&[50, 50, 50, 50], 1), 200);
    assert_eq!(total_cost(&[1, 2, 3, 4], 1), 10);
}

#[test]
fn test_adjust_clamps_at_zero() {
    let mut q = [0u32, 5, 0, 10];
    adjust(&mut q, 0, -1);
    assert_eq!(q, [0, 5, 0, 10]);
    adjust(&mut q, 1, -1);
    assert_eq!(q, [0, 4, 0, 10]);
    adjust(&mut q, 3, 1);
    assert_eq!(q, [0, 4, 0, 11]);
}

#[test]
fn test_ui_spawned_on_shopping() {
    let mut app = harness::build_app();
    app.add_systems(
        OnEnter(GameStates::Shopping),
        ten_top::purchase::systems::spawn_purchase_ui,
    );
    set_state(&mut app, GameStates::Shopping);
    let mut q = app.world_mut().query::<&PurchaseUI>();
    assert_eq!(q.iter(app.world()).count(), 1, "purchase UI spawned");
    let mut rows = app.world_mut().query::<&ten_top::purchase::PurchaseRow>();
    assert_eq!(rows.iter(app.world()).count(), 4, "four ingredient rows");
    let mut totals = app.world_mut().query::<&ten_top::purchase::PurchaseTotal>();
    assert_eq!(totals.iter(app.world()).count(), 1);
    let mut buttons = app
        .world_mut()
        .query::<&ten_top::purchase::PurchaseStartDay>();
    assert_eq!(
        buttons.iter(app.world()).count(),
        1,
        "Start Day button present"
    );
}

#[test]
fn test_key_adjust_updates_total() {
    let mut app = harness::build_app();
    app.insert_resource(ButtonInput::<KeyCode>::default());
    set_state(&mut app, GameStates::Shopping);
    app.add_systems(Update, ten_top::purchase::systems::purchase_ui_system);
    press_key(&mut app, KeyCode::Equal);
    harness::step(&mut app);
    let state = app.world().get_resource::<PurchaseState>().unwrap();
    assert_eq!(state.quantities[0], 51, "first row incremented by +");
    assert_eq!(total_cost(&state.quantities, state.unit_cost), 201);
}

#[test]
fn test_start_day_enters_level_one() {
    let mut app = harness::build_app();
    app.insert_resource(ButtonInput::<KeyCode>::default());
    set_state(&mut app, GameStates::Shopping);
    app.add_systems(Update, ten_top::purchase::systems::purchase_ui_system);
    press_key(&mut app, KeyCode::Enter);
    harness::step(&mut app);
    let next = app
        .world()
        .get_resource::<bevy::state::state::NextState<GameStates>>()
        .unwrap();
    assert!(
        matches!(
            *next,
            bevy::state::state::NextState::Pending(GameStates::Gameplay)
        ),
        "Enter starts the day"
    );
    let mut q = app.world_mut().query::<&PurchaseUI>();
    assert_eq!(q.iter(app.world()).count(), 0, "purchase UI despawned");
    let state = app.world().get_resource::<PurchaseState>().unwrap();
    assert!(state.locked, "purchase locked in");
    // Cooler stock equals the purchased quantities on Gameplay.
    let cooler_id = app.world_mut().spawn(Cooler::default()).id();
    app.add_systems(Update, ten_top::purchase::systems::apply_purchase_system);
    harness::step(&mut app);
    let cooler = app.world().get::<Cooler>(cooler_id).unwrap();
    assert_eq!(
        cooler.stock,
        vec![
            (ten_top::ingredient::IngredientKind::Patty, 50),
            (ten_top::ingredient::IngredientKind::Bun, 50),
            (ten_top::ingredient::IngredientKind::Tomato, 50),
            (ten_top::ingredient::IngredientKind::Cheese, 50),
        ]
    );
}

#[test]
fn test_apply_purchase_stock_matches_selected_quantities() {
    // Non-default selections, including only 40 tomatoes: each
    // cooler entry must match its interstitial row in order
    // (Patty, Bun, Tomato, Cheese).
    let mut app = harness::build_app();
    let mut state = app.world_mut().get_resource_mut::<PurchaseState>().unwrap();
    state.quantities = [10, 20, 40, 30];
    state.locked = true;
    let cooler_id = app.world_mut().spawn(Cooler::default()).id();
    app.add_systems(Update, ten_top::purchase::systems::apply_purchase_system);
    harness::step(&mut app);
    let cooler = app.world().get::<Cooler>(cooler_id).unwrap();
    assert_eq!(
        cooler.stock,
        vec![
            (ten_top::ingredient::IngredientKind::Patty, 10),
            (ten_top::ingredient::IngredientKind::Bun, 20),
            (ten_top::ingredient::IngredientKind::Tomato, 40),
            (ten_top::ingredient::IngredientKind::Cheese, 30),
        ],
        "40 tomatoes selected must yield 40 tomatoes in the cooler"
    );
}
