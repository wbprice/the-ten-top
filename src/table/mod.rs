use bevy::prelude::*;

/// Registers the table components. Tables are spawned by
/// `spawn_initial_scene` in `main.rs`; seating lives in
/// `patron::systems::seat_assignment_system`.
pub struct TablePlugin;

impl Plugin for TablePlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Table>().register_type::<Seated>();
    }
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Table {
    pub seats: usize,
    pub seat_positions: Vec<Vec2>,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Seated {
    pub table: Entity,
    pub seat_index: usize,
}

pub fn seat_positions(center: Vec2, seats: usize) -> Vec<Vec2> {
    let top_count = (seats + 1) / 2;
    let bottom_count = seats / 2;
    let mut positions = Vec::with_capacity(seats);
    // 56px center-to-center spacing leaves a 24px gap between the
    // 32px seat circles (diameter 32), so seating is comfortable.
    // Seat rows sit 48px from the table center (32px table half-height
    // + 16px margin), independent of the table's own dimensions.
    for i in 0..top_count {
        let x_offset = (i as f32 - (top_count as f32 - 1.0) / 2.0) * 56.0;
        positions.push(Vec2::new(center.x + x_offset, center.y + 48.0));
    }
    for i in 0..bottom_count {
        let x_offset = (i as f32 - (bottom_count as f32 - 1.0) / 2.0) * 56.0;
        positions.push(Vec2::new(center.x + x_offset, center.y - 48.0));
    }
    positions
}
