// This module handles the state of the game.
use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct GameState(pub GameStateData);

#[derive(Default)]
pub enum GameStateData {
    #[default]
    SplashPage,
    Gameplay(u32),
}

impl GameStateData {
    pub fn next(&mut self) {
        match *self {
            GameStateData::SplashPage => {
                *self = GameStateData::Gameplay(1);
            }
            GameStateData::Gameplay(lvl) => {
                *self = GameStateData::Gameplay(lvl + 1);
            }
        }
    }
}

    pub fn next(&mut self) {
        match *self {
            GameStateData::SplashPage => {
                *self = GameStateData::Gameplay(1);
            }
            GameStateData::Gameplay(lvl) => {
                *self = GameStateData::Gameplay(lvl + 1);
            }
        }
    }
}
