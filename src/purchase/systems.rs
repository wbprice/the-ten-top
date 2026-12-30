use crate::cooler::Cooler;
use crate::game_state::{GameStates, Money};
use crate::ingredient::IngredientKind;
use crate::purchase::{
    INGREDIENT_NAMES, PurchaseButton, PurchaseButtonAction, PurchaseCostText, PurchaseQuantityText,
    PurchaseRow, PurchaseStartDay, PurchaseState, PurchaseTotal, PurchaseUI, adjust, total_cost,
};
use bevy::prelude::*;
use bevy::text::{Justify, TextLayout};
use bevy::ui::{
    AlignItems, BackgroundColor, BorderColor, BorderRadius, Display, FlexDirection, JustifyContent,
    Node, UiRect, Val,
};
use bevy_ui_widgets::{Activate, Button};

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
                TextLayout::justify(Justify::Left),
            ));
            // Gridded table: one bordered row per ingredient, each
            // row a flex container of label / quantity / `+` /
            // cost / `-` (cost between the buttons, spec 051).
            for (index, name) in INGREDIENT_NAMES.iter().enumerate() {
                parent
                    .spawn((
                        PurchaseRow { index },
                        Node {
                            width: Val::Px(520.0),
                            height: Val::Px(48.0),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            ..Default::default()
                        },
                        BorderColor::all(Color::WHITE),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Text::new(*name),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..Default::default()
                            },
                            TextColor(Color::WHITE),
                            TextLayout::justify(Justify::Left),
                        ));
                        row.spawn((
                            PurchaseQuantityText { index },
                            Text::new("50"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..Default::default()
                            },
                            TextColor(Color::WHITE),
                            TextLayout::justify(Justify::Left),
                        ));
                        row.spawn((
                            Button,
                            PurchaseButton {
                                index,
                                action: PurchaseButtonAction::Increment,
                            },
                            Node {
                                width: Val::Px(36.0),
                                height: Val::Px(36.0),
                                display: Display::Flex,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                ..Default::default()
                            },
                            BorderColor::all(Color::WHITE),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new("+"),
                                TextFont {
                                    font_size: FontSize::Px(18.0),
                                    ..Default::default()
                                },
                                TextColor(Color::WHITE),
                                TextLayout::justify(Justify::Left),
                            ));
                        });
                        // Current cost, between the `+` and `-` buttons.
                        row.spawn((
                            PurchaseCostText { index },
                            Text::new("$50"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..Default::default()
                            },
                            TextColor(Color::WHITE),
                            TextLayout::justify(Justify::Left),
                        ));
                        row.spawn((
                            Button,
                            PurchaseButton {
                                index,
                                action: PurchaseButtonAction::Decrement,
                            },
                            Node {
                                width: Val::Px(36.0),
                                height: Val::Px(36.0),
                                display: Display::Flex,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                ..Default::default()
                            },
                            BorderColor::all(Color::WHITE),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new("-"),
                                TextFont {
                                    font_size: FontSize::Px(18.0),
                                    ..Default::default()
                                },
                                TextColor(Color::WHITE),
                                TextLayout::justify(Justify::Left),
                            ));
                        });
                    });
            }
            parent.spawn((
                PurchaseTotal,
                Text::new("Total: $200"),
                TextFont {
                    font_size: FontSize::Px(20.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
                TextLayout::justify(Justify::Left),
            ));
            parent
                .spawn((
                    PurchaseStartDay,
                    Button,
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(48.0),
                        display: Display::Flex,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(24.0)),
                        ..Default::default()
                    },
                    BorderColor::all(Color::WHITE),
                    BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("Start Day"),
                        TextFont {
                            font_size: FontSize::Px(20.0),
                            ..Default::default()
                        },
                        TextColor(Color::WHITE),
                        TextLayout::justify(Justify::Left),
                    ));
                });
        });
}

/// Locks in the purchase, enters `Gameplay`, despawns the
/// purchase UI, and deducts the total cost from `Money`
/// (spec 051; persists between days, saturating at 0).
fn start_day(
    commands: &mut Commands,
    next_state: &mut NextState<GameStates>,
    state: &mut PurchaseState,
    money: &mut Money,
    ui_query: &Query<Entity, With<PurchaseUI>>,
) {
    state.locked = true;
    money.0 = money
        .0
        .saturating_sub(total_cost(&state.quantities, state.unit_cost));
    next_state.set(GameStates::Gameplay);
    for entity in ui_query.iter() {
        commands.entity(entity).despawn();
    }
}

/// Purchase interstital keyboard handling (spec 049): `1`-`4`
/// select a row, `+`/`-` adjust the selected row (clamped at 0),
/// `Enter` locks in the choices and starts the day. Gated to
/// `Shopping` by `PurchasePlugin`.
pub fn purchase_ui_system(
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameStates>>,
    mut state: ResMut<PurchaseState>,
    mut money: ResMut<Money>,
    button_input: Res<ButtonInput<KeyCode>>,
    mut text_query: Query<(
        &mut Text,
        Option<&PurchaseQuantityText>,
        Option<&PurchaseCostText>,
        Option<&PurchaseTotal>,
    )>,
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
    for (mut text, quantity, cost, total) in text_query.iter_mut() {
        if let Some(marker) = quantity {
            text.0 = state.quantities[marker.index].to_string();
        }
        if let Some(marker) = cost {
            text.0 = format!("${}", state.quantities[marker.index] * state.unit_cost);
        }
        if total.is_some() {
            text.0 = format!("Total: ${}", total_cost(&state.quantities, state.unit_cost));
        }
    }
    if button_input.just_pressed(KeyCode::Enter) {
        start_day(
            &mut commands,
            &mut next_state,
            &mut state,
            &mut money,
            &ui_query,
        );
    }
}

/// Handles `Activate` events from the purchase `+`/`-` and
/// "Start Day" buttons (spec 051): +/- adjust the button's row,
/// Start Day locks in, enters `Gameplay`, and deducts the total
/// cost from `Money`. Registered as an observer by
/// `PurchasePlugin`.
pub fn purchase_button_system(
    event: On<Activate>,
    mut state: ResMut<PurchaseState>,
    mut money: ResMut<Money>,
    mut next_state: ResMut<NextState<GameStates>>,
    mut commands: Commands,
    button_query: Query<&PurchaseButton>,
    mut text_query: Query<(
        &mut Text,
        Option<&PurchaseQuantityText>,
        Option<&PurchaseCostText>,
    )>,
    start_day_query: Query<Entity, With<PurchaseStartDay>>,
    ui_query: Query<Entity, With<PurchaseUI>>,
) {
    if let Ok(btn) = button_query.get(event.entity) {
        match btn.action {
            PurchaseButtonAction::Increment => {
                adjust(&mut state.quantities, btn.index, 1);
            }
            PurchaseButtonAction::Decrement => {
                adjust(&mut state.quantities, btn.index, -1);
            }
        }
        // Refresh the row's quantity and cost (between `+`/`-`)
        // immediately; `purchase_ui_system` also refreshes them
        // each frame in Shopping.
        for (mut text, quantity, cost) in text_query.iter_mut() {
            if let Some(marker) = quantity {
                text.0 = state.quantities[marker.index].to_string();
            }
            if let Some(marker) = cost {
                text.0 = format!("${}", state.quantities[marker.index] * state.unit_cost);
            }
        }
        return;
    }
    if start_day_query.contains(event.entity) {
        start_day(
            &mut commands,
            &mut next_state,
            &mut state,
            &mut money,
            &ui_query,
        );
    }
}

/// Applies locked purchase quantities to the cooler on
/// `Gameplay` (spec 049): `Patty`, `Bun`, `Tomato`, `Cheese` in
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
