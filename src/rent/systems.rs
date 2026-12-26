use crate::game_state::{GameStates, Money};
use crate::rent::{GameOverScreen, RentLedger};
use bevy::prelude::*;
use bevy::ui::{AlignItems, Display, FlexDirection, JustifyContent, Node, Val};

/// Resets the rent ledger on `LevelOne` entry.
pub fn init_rent(mut commands: Commands) {
    commands.insert_resource(RentLedger::default());
}

/// Attempts to pay rent when a new day begins at or after the due day.
/// Returns `true` if rent was paid; on shortfall, transitions to
/// `GameOver` and spawns the seizure screen (no deduction).
pub fn pay_rent(
    commands: &mut Commands,
    next_state: &mut NextState<GameStates>,
    money: &mut Money,
    ledger: &mut RentLedger,
) -> bool {
    if money.0 >= ledger.rent {
        money.0 -= ledger.rent;
        ledger.next_rent_due += crate::rent::MONTH_DAYS;
        ledger.month += 1;
        true
    } else {
        next_state.set(GameStates::GameOver);
        commands
            .spawn((
                GameOverScreen,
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
                    Text::new("The bank has seized the restaurant"),
                    TextFont {
                        font_size: FontSize::Px(32.0),
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ));
                parent.spawn((
                    Text::new("Press any key to return to the title screen"),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ));
            });
        false
    }
}

/// Registers the rent ledger. `pay_rent` is called from the day
/// clock, so the plugin only owns the ledger's type and reset.
pub struct RentPlugin;

impl Plugin for RentPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<RentLedger>()
            .register_type::<GameOverScreen>()
            .add_systems(OnEnter(GameStates::LevelOne), init_rent);
    }
}
