use bevy::prelude::*;

/// Registers the mess component. Messes are spawned when a seated
/// patron leaves; cleaning lives in `worker::systems`.
pub struct MessPlugin;

impl Plugin for MessPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Mess>();
    }
}

#[derive(Component, Reflect, Clone, Debug, Default)]
pub struct Mess {
    pub claimed: bool,
}
