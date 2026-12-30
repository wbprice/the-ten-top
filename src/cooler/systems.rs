use crate::common::{Dimensions, Position};
use crate::cooler::Cooler;
use crate::cutting_board::CuttingBoard;
use crate::day::DayPhase;
use crate::game_state::GameStates;
use crate::griddle::Griddle;
use crate::ingredient::{Ingredient, ingredient_color, spawn_ingredient_top_layer};
use crate::plate::Plate;
use crate::trash_can::TakingOut;
use crate::worker::{
    Carrying, Cleaning, Cooking, Cutting, Delivery, FulfillingOrder, Placing, Serving, Worker,
    needed_ingredient, next_step,
};
use crate::workstation::{WorkStation, is_in_front, station_front_spot};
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
    plate_query: Query<(&Position, &Dimensions, &WorkStation), With<Plate>>,
    griddle_query: Query<(&Position, &Dimensions, &WorkStation), With<Griddle>>,
    cutting_board_query: Query<(&Position, &Dimensions, &WorkStation), With<CuttingBoard>>,
    mut worker_query: Query<(
        Entity,
        &Position,
        &mut Worker,
        &mut crate::common::Movement,
        Option<&Delivery>,
        Option<&Serving>,
        Option<&Cleaning>,
        Option<&TakingOut>,
        Option<&Carrying>,
        Option<&Placing>,
        Option<&Cutting>,
        Option<&Cooking>,
        Option<&mut FulfillingOrder>,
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
        mut worker,
        mut movement,
        delivery,
        serving,
        cleaning,
        taking_out,
        carrying,
        placing,
        cutting,
        cooking,
        order,
    ) in worker_query.iter_mut()
    {
        // Task gates: a worker already doing something else does
        // not pull. `is_busy` is not checked: order workers are
        // busy throughout fulfillment (spec 052).
        if delivery.is_some()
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
        // Only order workers pull, and only the ingredient their
        // current `Pull*` step needs (spec 052).
        let Some(mut order) = order else {
            continue;
        };
        let Some(kind) = needed_ingredient(order.step) else {
            continue;
        };
        // "In front of": the shared work-station gate (spec 043).
        if !is_in_front(
            Vec2::new(pos.x, pos.y),
            cooler_pos,
            cooler_dims,
            cooler_ws.side,
        ) {
            continue;
        }
        // The needed kind; out of stock means stall, not a pull
        // of another kind.
        let Some(idx) = cooler
            .stock
            .iter()
            .position(|&(stock_kind, count)| stock_kind == kind && count > 0)
        else {
            continue;
        };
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
        // Advance to the next step and head to that station.
        if let Some(next) = next_step(order.step) {
            order.step = next;
            worker.is_busy = true;
            let target = match next {
                crate::worker::OrderStep::PlaceBun
                | crate::worker::OrderStep::PlacePatty
                | crate::worker::OrderStep::PlaceTomato => {
                    plate_query.iter().next().map(|(pos, dims, ws)| {
                        station_front_spot(Vec2::new(pos.x, pos.y), dims, ws.side)
                    })
                }
                crate::worker::OrderStep::GrillPatty => {
                    griddle_query.iter().next().map(|(pos, dims, ws)| {
                        station_front_spot(Vec2::new(pos.x, pos.y), dims, ws.side)
                    })
                }
                crate::worker::OrderStep::CutTomato => {
                    cutting_board_query.iter().next().map(|(pos, dims, ws)| {
                        station_front_spot(Vec2::new(pos.x, pos.y), dims, ws.side)
                    })
                }
                _ => None,
            };
            movement.target = target;
        }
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
