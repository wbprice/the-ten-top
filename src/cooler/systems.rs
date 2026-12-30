use crate::common::{Dimensions, Position};
use crate::cooler::Cooler;
use crate::day::DayPhase;
use crate::game_state::GameStates;
use crate::ingredient::{Ingredient, ingredient_color, spawn_ingredient_top_layer};
use crate::trash_can::TakingOut;
use crate::worker::{Carrying, Cleaning, Cooking, Cutting, Delivery, Placing, Serving, Worker};
use crate::workstation::{WorkStation, is_in_front};
use bevy::prelude::*;

/// Pulls one ingredient from the cooler (spec 042). For each free
/// worker standing in front of the cooler with stock available:
/// decrements the first stocked entry (dropping it at zero), spawns
/// a 32x32 `Ingredient` of that kind at the worker's position, and
/// marks the worker `Carrying` — the ingredient then follows the
/// worker via `worker_carry_sync_system`.
///
/// `Carrying` is the pacing gate (decision 4): a worker pulls at
/// most one ingredient at a time, so no cooldown timer is needed.
/// Stock is restored at the day boundary by `reset_scene_system`.
///
/// "In front of" is the shared work-station gate (spec 043): within
/// 32px of the cooler's south-facing edge, on the south side of it.
///
/// Single-cooler scene: the first cooler in the query is the one
/// workers pull from, mirroring `worker_serving_system`'s register
/// lookup.
pub fn cooler_pull_system(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    mut cooler_query: Query<(&Position, &Dimensions, &WorkStation, &mut Cooler)>,
    worker_query: Query<(
        Entity,
        &Position,
        &Worker,
        Option<&Delivery>,
        Option<&Serving>,
        Option<&Cleaning>,
        Option<&TakingOut>,
        Option<&Carrying>,
        Option<&Placing>,
        Option<&Cutting>,
        Option<&Cooking>,
    )>,
) {
    let Some((cooler_pos, cooler_dims, cooler_ws, mut cooler)) = cooler_query.iter_mut().next()
    else {
        return;
    };
    let cooler_pos = Vec2::new(cooler_pos.x, cooler_pos.y);

    for (
        entity,
        pos,
        worker,
        delivery,
        serving,
        cleaning,
        taking_out,
        carrying,
        placing,
        cutting,
        cooking,
    ) in worker_query.iter()
    {
        // Busy gates mirror `worker_idle_system`: a worker with a
        // task component or `is_busy` set does not pull.
        if worker.is_busy
            || delivery.is_some()
            || serving.is_some()
            || cleaning.is_some()
            || taking_out.is_some()
            || carrying.is_some()
            || placing.is_some()
            || cutting.is_some()
            || cooking.is_some()
        {
            continue;
        }
        // "In front of": the shared work-station gate (spec 043).
        if !is_in_front(
            Vec2::new(pos.x, pos.y),
            cooler_pos,
            cooler_dims,
            cooler_ws.side,
        ) {
            continue;
        }
        // First stocked entry; no stock at all means no pull.
        let Some(idx) = cooler.stock.iter().position(|&(_, count)| count > 0) else {
            break;
        };
        let kind = cooler.stock[idx].0;
        if cooler.stock[idx].1 == 1 {
            cooler.stock.remove(idx);
        } else {
            cooler.stock[idx].1 -= 1;
        }

        // Spawn the pulled ingredient at the worker's position; the
        // carry sync keeps it glued to the worker from here on.
        let ingredient_id = commands
            .spawn((
                Position { x: pos.x, y: pos.y },
                Dimensions {
                    width: 32.0,
                    height: 32.0,
                },
                Ingredient { kind },
                Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
                MeshMaterial2d(material_assets.add(ingredient_color(kind))),
                Transform::from_xyz(pos.x, pos.y, 0.0),
            ))
            .id();
        commands.entity(ingredient_id).with_children(|parent| {
            spawn_ingredient_top_layer(parent, kind, &mut mesh_assets, &mut material_assets);
        });
        commands.entity(entity).insert(Carrying {
            ingredient: ingredient_id,
        });
    }
}

/// Registers the cooler domain: the `Cooler` type and the pull
/// system, gated to `Gameplay` + `DayPhase::Open` like the spawners.
pub struct CoolerPlugin;

impl Plugin for CoolerPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Cooler>().add_systems(
            Update,
            cooler_pull_system
                .run_if(in_state(GameStates::Gameplay))
                .run_if(resource_equals::<DayPhase>(DayPhase::Open)),
        );
    }
}
