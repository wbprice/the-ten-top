// This module handles the state of the game.
use bevy::prelude::*;
use bevy::ui::{AlignItems, Display, FlexDirection, JustifyContent, Node, UiRect, Val};

/// Registers the game state and the money UI. `GameStates` is
/// initialized here so state conditions are valid from the first
/// frame; the money counter is spawned on `Gameplay` entry.
pub struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameStates>()
            .init_resource::<Money>()
            .register_type::<Money>()
            .add_systems(
                OnEnter(GameStates::Gameplay),
                (init_mess_spawn_chance, setup_money_counter),
            )
            .add_systems(
                Update,
                money_counter_system.run_if(in_state(GameStates::Gameplay)),
            );
    }
}

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum GameStates {
    #[default]
    TitleScreen,
    Shopping,
    Gameplay,
    GameOver,
}

#[derive(Resource)]
pub struct PatronSpawnerTimer(pub Timer);

impl Default for PatronSpawnerTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(2.0, TimerMode::Repeating))
    }
}

#[derive(Resource, Reflect)]
pub struct Money(pub u32);

impl Default for Money {
    /// The game starting amount is $500 (spec 051).
    fn default() -> Self {
        Self(500)
    }
}

/// Money earned per delivered order (spec 021). Recorded both in
/// `Money` and in the day ledger's income (spec 041).
pub const ORDER_INCOME: u32 = 10;

/// Probability that a seated patron leaves a mess when leaving.
/// Tests set this to 1.0 for deterministic assertions.
#[derive(Resource, Reflect, Clone, Copy, Debug)]
pub struct MessSpawnChance(pub f32);

impl Default for MessSpawnChance {
    fn default() -> Self {
        Self(0.30)
    }
}

/// Marker for the money counter text entity spawned on `Gameplay` entry.
#[derive(Component)]
pub struct MoneyCounter;

fn init_mess_spawn_chance(mut commands: Commands) {
    commands.insert_resource(MessSpawnChance::default());
}

fn setup_money_counter(mut commands: Commands) {
    commands
        .spawn((Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::FlexStart,
            justify_content: JustifyContent::FlexStart,
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            margin: UiRect::all(Val::Px(16.0)),
            ..Default::default()
        },))
        .with_children(|parent| {
            parent.spawn((
                MoneyCounter,
                Text::new("$0"),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn money_counter_system(money: Res<Money>, mut query: Query<&mut Text, With<MoneyCounter>>) {
    for mut text in query.iter_mut() {
        let expected = format!("${}", money.0);
        if text.0 != expected {
            text.0 = expected;
        }
    }
}
