use bevy::prelude::*;
use bevy::ui::{AlignItems, Display, FlexDirection, JustifyContent, Node, Val};

/// Registers the splash screen: spawned on `Startup` and despawned
/// on `LevelOne` entry. `spawn_splash_page` is also called directly
/// from the game-over restart path in `main.rs`.
pub struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_splash_page).add_systems(
            OnEnter(crate::game_state::GameStates::LevelOne),
            despawn_title_screen,
        );
    }
}

#[derive(Component)]
pub struct TitleScreenUI;

pub fn setup_splash_page(mut commands: Commands) {
    spawn_splash_page(&mut commands);
}

pub fn spawn_splash_page(commands: &mut Commands) {
    // Camera
    commands.spawn(bevy::camera::Camera2d);

    // Root container centered on screen
    commands
        .spawn((
            TitleScreenUI,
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
            // Title text
            parent.spawn((
                Text::new("The Ten Top"),
                TextFont {
                    font_size: FontSize::Px(32.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));

            // Subtitle text
            parent.spawn((
                Text::new("Press Any Key"),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

pub fn despawn_title_screen(mut commands: Commands, query: Query<Entity, With<TitleScreenUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}
