use bevy::prelude::*;
mod game_state;
mod splash_page;
mod entities;
mod systems;

use game_state::{GameState, GameStateData};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<GameState>()
        .register_type::<entities::Position>()
        .register_type::<entities::Dimensions>()
        .register_type::<entities::Worker>()
        .register_type::<entities::Patron>()
        .register_type::<entities::Register>()
        .register_type::<entities::PatronMovement>()
        .register_type::<entities::ThoughtBubble>()
        .register_type::<entities::BubbleTimer>()
        .init_resource::<game_state::PatronSpawnerTimer>()
        .add_systems(Startup, (
            splash_page::setup_splash_page,
            entities::spawn_initial_scene,
        ))
        .add_systems(Update, (
            handle_input,
            systems::patron_movement_system,
            systems::patron_spawning_system,
 systems::thought_bubble_timer_system,
 systems::thought_bubble_follow_system,
 systems::thought_bubble_render_system,
 systems::thought_bubble_visibility_system,
 ))
        .run();
}

fn handle_input(mut state: ResMut<GameState>, button_input: Res<ButtonInput<KeyCode>>) {
    if let GameStateData::SplashPage = state.0 {
        let keys = [
            KeyCode::Space,
            KeyCode::Enter,
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::KeyS,
            KeyCode::KeyD,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
        ];

        if button_input.any_pressed(keys) {
            state.0.next();
        }
    }
}
