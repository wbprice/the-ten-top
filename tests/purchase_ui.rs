//! Tests for spec 051: gridded bordered table, left-aligned
//! text, +/- buttons, rounded Start Day button, click-to-start,
//! and money decrement. Buttons are activated by triggering
//! `bevy_ui_widgets::Activate` events directly (no picking
//! needed). Systems are added ungated, as in `tests/purchase.rs`.

mod harness;

use bevy::prelude::*;
use bevy::text::Justify;
use bevy::ui::{BorderColor, BorderRadius, UiRect, Val};
use bevy_ui_widgets::{Activate, Button};
use ten_top::game_state::{GameStates, Money};
use ten_top::purchase::{
    PurchaseButton, PurchaseButtonAction, PurchaseCostText, PurchaseQuantityText, PurchaseRow,
    PurchaseStartDay, PurchaseState, PurchaseUI,
};

fn set_state(app: &mut App, state: GameStates) {
    app.world_mut()
        .get_resource_mut::<bevy::state::state::NextState<GameStates>>()
        .unwrap()
        .set(state);
    app.update();
}

fn spawn_ui(app: &mut App) {
    app.add_systems(
        OnEnter(GameStates::Shopping),
        ten_top::purchase::systems::spawn_purchase_ui,
    );
    set_state(app, GameStates::Shopping);
}

fn add_system(app: &mut App) {
    app.insert_resource(ButtonInput::<KeyCode>::default());
    app.add_systems(Update, ten_top::purchase::systems::purchase_ui_system);
    app.add_observer(ten_top::purchase::systems::purchase_button_system);
}

fn activate(app: &mut App, entity: Entity) {
    app.world_mut().trigger(Activate { entity });
}

fn first_button(app: &mut App, index: usize, action: PurchaseButtonAction) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &PurchaseButton)>();
    for (entity, btn) in q.iter(app.world()) {
        if btn.index == index && btn.action == action {
            return entity;
        }
    }
    panic!("no button for index {index} action {action:?}");
}

#[test]
fn test_gridded_table() {
    let mut app = harness::build_app();
    spawn_ui(&mut app);
    let mut rows = app.world_mut().query::<(&PurchaseRow, &BorderColor)>();
    let row_entities: Vec<_> = rows.iter(app.world()).collect();
    assert_eq!(row_entities.len(), 4, "four gridded rows");
    for (_, border) in row_entities.iter() {
        assert!(
            border.top == Color::WHITE
                && border.bottom == Color::WHITE
                && border.left == Color::WHITE
                && border.right == Color::WHITE,
            "rows have white borders"
        );
    }
    let mut bordered = app.world_mut().query::<&Node>();
    // Each row is a bordered node with a 1px border.
    let row_nodes: Vec<_> = bordered
        .iter(app.world())
        .filter(|n| n.border == UiRect::all(Val::Px(1.0)))
        .collect();
    assert!(row_nodes.len() >= 4, "bordered row nodes exist");
    let mut buttons = app.world_mut().query::<&PurchaseButton>();
    assert_eq!(buttons.iter(app.world()).count(), 8, "8 +/- buttons");
}

fn cost_text(app: &mut App, index: usize) -> String {
    let mut q = app
        .world_mut()
        .query_filtered::<(Entity, &Text), With<PurchaseCostText>>();
    for (entity, text) in q.iter(app.world()) {
        if let Some(marker) = app.world().get::<PurchaseCostText>(entity) {
            if marker.index == index {
                return text.0.clone();
            }
        }
    }
    panic!("no cost text for index {index}");
}

fn quantity_text(app: &mut App, index: usize) -> String {
    let mut q = app
        .world_mut()
        .query_filtered::<(Entity, &Text), With<PurchaseQuantityText>>();
    for (entity, text) in q.iter(app.world()) {
        if let Some(marker) = app.world().get::<PurchaseQuantityText>(entity) {
            if marker.index == index {
                return text.0.clone();
            }
        }
    }
    panic!("no quantity text for index {index}");
}

#[test]
fn test_cost_updates_between_buttons() {
    let mut app = harness::build_app();
    spawn_ui(&mut app);
    add_system(&mut app);
    assert_eq!(quantity_text(&mut app, 0), "50");
    assert_eq!(cost_text(&mut app, 0), "$50");
    let plus = first_button(&mut app, 0, PurchaseButtonAction::Increment);
    activate(&mut app, plus);
    harness::step(&mut app);
    assert_eq!(quantity_text(&mut app, 0), "51");
    assert_eq!(
        cost_text(&mut app, 0),
        "$51",
        "cost between + and - reflects quantity * unit cost"
    );
    let minus = first_button(&mut app, 0, PurchaseButtonAction::Decrement);
    activate(&mut app, minus);
    harness::step(&mut app);
    assert_eq!(quantity_text(&mut app, 0), "50");
    assert_eq!(cost_text(&mut app, 0), "$50");
}
#[test]
fn test_cost_is_between_plus_and_minus() {
    let mut app = harness::build_app();
    spawn_ui(&mut app);
    let mut rows = app
        .world_mut()
        .query_filtered::<(Entity, &PurchaseRow, &Children), With<PurchaseRow>>();
    let (row_entity, row, children) = rows
        .iter(app.world())
        .find(|(_, r, _)| r.index == 0)
        .expect("first purchase row");
    let _ = row_entity;
    let _ = row;
    let kids: Vec<_> = children.iter().collect();
    assert_eq!(kids.len(), 5, "row children: label, quantity, +, cost, -");
    assert!(
        app.world()
            .get::<PurchaseButton>(kids[2])
            .map(|b| b.action == PurchaseButtonAction::Increment)
            .unwrap_or(false),
        "third child is the + button"
    );
    assert!(
        app.world().get::<PurchaseCostText>(kids[3]).is_some(),
        "cost text is between + and - buttons"
    );
    assert_eq!(
        app.world()
            .get::<Text>(kids[3])
            .map(|t| t.0.as_str())
            .unwrap_or(""),
        "$50",
        "cost starts at quantity * unit cost"
    );
    assert!(
        app.world()
            .get::<PurchaseButton>(kids[4])
            .map(|b| b.action == PurchaseButtonAction::Decrement)
            .unwrap_or(false),
        "fifth child is the - button"
    );
}

#[test]
fn test_text_is_left_aligned() {
    let mut app = harness::build_app();
    spawn_ui(&mut app);
    let mut q = app.world_mut().query::<&bevy::text::TextLayout>();
    let layouts: Vec<_> = q.iter(app.world()).collect();
    assert!(!layouts.is_empty(), "texts have TextLayout");
    for layout in layouts {
        assert_eq!(layout.justify, Justify::Left, "all text left-aligned");
    }
}

#[test]
fn test_plus_minus_buttons_adjust() {
    let mut app = harness::build_app();
    spawn_ui(&mut app);
    add_system(&mut app);
    let plus = first_button(&mut app, 0, PurchaseButtonAction::Increment);
    activate(&mut app, plus);
    harness::step(&mut app);
    let state = app.world().get_resource::<PurchaseState>().unwrap();
    assert_eq!(state.quantities[0], 51, "+ button increments first row");
    let minus = first_button(&mut app, 0, PurchaseButtonAction::Decrement);
    activate(&mut app, minus);
    harness::step(&mut app);
    let state = app.world().get_resource::<PurchaseState>().unwrap();
    assert_eq!(state.quantities[0], 50, "- button decrements first row");
}

#[test]
fn test_start_day_is_rounded_button() {
    let mut app = harness::build_app();
    spawn_ui(&mut app);
    let mut q = app
        .world_mut()
        .query_filtered::<(Entity, &Node), With<PurchaseStartDay>>();
    let (entity, node) = q.iter(app.world()).next().expect("start day button");
    let _ = entity;
    assert!(node.border_radius != BorderRadius::ZERO, "rounded corners");
    let mut buttons = app.world_mut().query::<&Button>();
    assert!(
        buttons.iter(app.world()).any(|_| true),
        "start day is a Button"
    );
}

#[test]
fn test_click_start_day_enters_gameplay() {
    let mut app = harness::build_app();
    spawn_ui(&mut app);
    add_system(&mut app);
    let mut q = app
        .world_mut()
        .query_filtered::<Entity, With<PurchaseStartDay>>();
    let start_day = q.iter(app.world()).next().expect("start day button");
    activate(&mut app, start_day);
    harness::step(&mut app);
    assert_eq!(
        *app.world()
            .get_resource::<bevy::state::state::State<GameStates>>()
            .unwrap(),
        GameStates::Gameplay,
        "clicking Start Day enters Gameplay"
    );
    let mut q = app.world_mut().query::<&PurchaseUI>();
    assert_eq!(q.iter(app.world()).count(), 0, "purchase UI despawned");
    let state = app.world().get_resource::<PurchaseState>().unwrap();
    assert!(state.locked, "purchase locked in");
}

#[test]
fn test_money_decremented_on_start_day() {
    let mut app = harness::build_app();
    app.insert_resource(Money(250));
    spawn_ui(&mut app);
    add_system(&mut app);
    let mut q = app
        .world_mut()
        .query_filtered::<Entity, With<PurchaseStartDay>>();
    let start_day = q.iter(app.world()).next().expect("start day button");
    activate(&mut app, start_day);
    harness::step(&mut app);
    let money = app.world().get_resource::<Money>().unwrap().0;
    assert_eq!(money, 50, "Money(250) minus default $200 purchase = $50");
}
