use crate::cooler::Cooler;
use crate::game_state::GameStates;
use crate::ingredient::IngredientKind;
use crate::purchase::{
    INGREDIENT_NAMES, PurchaseRow, PurchaseStartDay, PurchaseState, PurchaseTotal, PurchaseUI,
    adjust, total_cost,
};
use bevy::prelude::*;
use bevy::ui::{AlignItems, Display, FlexDirection, JustifyContent, Node, Val};

/// Spawns the purchase interstital on `Shopping` entry (spec
/// 049): a table of 4 ingredient rows, a total line, and a
/// "Start Day" button at the bottom.
pub fn spawn_purchase_ui(mut commands: Commands) {
    commands
        .spawn((
            PurchaseUI,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                ..Default::default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Buy Ingredients"),
                TextFont {
                    font_size: FontSize::Px(32.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));
            for (index, name) in INGREDIENT_NAMES.iter().enumerate() {
                parent.spawn((
                    PurchaseRow { index },
                    Text::new(format!("{}: {} (${})", name, 50, 50)),
                    TextFont {
                        font_size: FontSize::Px(18.0),
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ));
            }
            parent.spawn((
                PurchaseTotal,
                Text::new("Total: $200"),
                TextFont {
                    font_size: FontSize::Px(20.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));
            parent.spawn((
                PurchaseStartDay,
                Node {
                    width: Val::Px(200.0),
                    height: Val::Px(48.0),
                    display: Display::Flex,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..Default::default()
                },
            ));
        });
}

/// Purchase interstital keyboard handling (spec 049): `1`-`4`
/// select a row, `+`/`-` adjust the selected row (clamped at 0),
/// `Enter` locks in the choices and starts the day. Gated to
/// `Shopping` by `PurchasePlugin`.
pub fn purchase_ui_system(
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameStates>>,
    mut state: ResMut<PurchaseState>,
    button_input: Res<ButtonInput<KeyCode>>,
    mut text_query: Query<(&mut Text, Option<&PurchaseRow>, Option<&PurchaseTotal>)>,
    ui_query: Query<Entity, With<PurchaseUI>>,
) {
    if button_input.just_pressed(KeyCode::Digit1) {
        state.selected = 0;
    } else if button_input.just_pressed(KeyCode::Digit2) {
        state.selected = 1;
    } else if button_input.just_pressed(KeyCode::Digit3) {
        state.selected = 2;
    } else if button_input.just_pressed(KeyCode::Digit4) {
        state.selected = 3;
    }
    if button_input.just_pressed(KeyCode::Equal) {
        let selected = state.selected;
        adjust(&mut state.quantities, selected, 1);
    }
    if button_input.just_pressed(KeyCode::Minus) {
        let selected = state.selected;
        adjust(&mut state.quantities, selected, -1);
    }
    for (mut text, row, total) in text_query.iter_mut() {
        if let Some(row) = row {
            text.0 = format!(
                "{}: {} (${})",
                crate::purchase::INGREDIENT_NAMES[row.index],
                state.quantities[row.index],
                state.quantities[row.index] * state.unit_cost
            );
        }
        if total.is_some() {
            text.0 = format!("Total: ${}", total_cost(&state.quantities, state.unit_cost));
        }
    }
    if button_input.just_pressed(KeyCode::Enter) {
        state.locked = true;
        next_state.set(GameStates::LevelOne);
        for entity in ui_query.iter() {
            commands.entity(entity).despawn();
        }
    }
}

/// Applies locked purchase quantities to the cooler on
/// `LevelOne` (spec 049): `Patty`, `Bun`, `Tomato`, `Cheese` in
/// that order. Runs once per day — the `locked` flag is cleared
/// on application.
pub fn apply_purchase_system(
    mut state: ResMut<PurchaseState>,
    mut cooler_query: Query<&mut Cooler>,
) {
    if !state.locked {
        return;
    }
    state.locked = false;
    let quantities = state.quantities;
    for mut cooler in cooler_query.iter_mut() {
        cooler.stock = vec![
            (IngredientKind::Patty, quantities[0]),
            (IngredientKind::Bun, quantities[1]),
            (IngredientKind::Tomato, quantities[2]),
            (IngredientKind::Cheese, quantities[3]),
        ];
    }
}
