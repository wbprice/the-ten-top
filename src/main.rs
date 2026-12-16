use bevy::prelude::*;
mod game_state;
mod splash_page;

use game_state::{GameState, GameStateData};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<GameState>()
        .add_systems(Startup, splash_page::setup_splash_page)
        .add_systems(Update, handle_input)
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
