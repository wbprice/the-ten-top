use bevy::prelude::*;

pub mod systems;

/// Purchase quantities for the four starting ingredients, in
/// order: Hamburger Patty, Bun, Tomato, Cheese. Each costs $1.
pub const INGREDIENT_NAMES: [&'static str; 4] = ["Hamburger Patty", "Bun", "Tomato", "Cheese"];

/// Marker for the purchase interstital root (spec 049).
#[derive(Component, Reflect)]
pub struct PurchaseUI;

/// Marker for one ingredient row in the purchase table (spec
/// 049). `index` indexes into `INGREDIENT_NAMES` /
/// `PurchaseState.quantities`.
#[derive(Component, Reflect, Clone, Debug)]
pub struct PurchaseRow {
    pub index: usize,
}

/// Marker for the total-cost text (spec 049).
#[derive(Component, Reflect)]
pub struct PurchaseTotal;

/// Marker for the "Start Day" button node (spec 049).
#[derive(Component, Reflect)]
pub struct PurchaseStartDay;

/// The player's purchase choices for the upcoming day (spec 049).
/// Default: 50 of each ingredient, $1 each, first row selected.
#[derive(Resource, Clone, Debug)]
pub struct PurchaseState {
    pub quantities: [u32; 4],
    pub unit_cost: u32,
    pub selected: usize,
    /// Set when Start Day is pressed; consumed by the
    /// `LevelOne` apply system.
    pub locked: bool,
}

impl Default for PurchaseState {
    fn default() -> Self {
        Self {
            quantities: default_quantities(),
            unit_cost: 1,
            selected: 0,
            locked: false,
        }
    }
}

/// Default quantity for every ingredient: 50.
pub fn default_quantities() -> [u32; 4] {
    [50, 50, 50, 50]
}

/// Total cost of all purchases: sum of quantity * unit cost.
pub fn total_cost(quantities: &[u32; 4], unit_cost: u32) -> u32 {
    quantities.iter().map(|q| q * unit_cost).sum()
}

/// Adjusts the selected row's quantity by `delta` (+1 / -1),
/// clamping at 0.
pub fn adjust(quantities: &mut [u32; 4], selected: usize, delta: i32) {
    if let Some(q) = quantities.get_mut(selected) {
        let next = (*q as i32 + delta).max(0);
        *q = next as u32;
    }
}

/// Registers the purchase interstital: the `PurchaseState`
/// resource and the `Shopping`-gated UI systems.
pub struct PurchasePlugin;

impl Plugin for PurchasePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PurchaseState>()
            .register_type::<PurchaseUI>()
            .register_type::<PurchaseRow>()
            .register_type::<PurchaseTotal>()
            .register_type::<PurchaseStartDay>()
            .add_systems(
                OnEnter(crate::game_state::GameStates::Shopping),
                systems::spawn_purchase_ui,
            )
            .add_systems(
                Update,
                systems::purchase_ui_system
                    .run_if(in_state(crate::game_state::GameStates::Shopping)),
            )
            .add_systems(
                Update,
                systems::apply_purchase_system
                    .run_if(in_state(crate::game_state::GameStates::LevelOne)),
            );
    }
}
