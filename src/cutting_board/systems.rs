use crate::common::{Dimensions, Movement, Position};
use crate::cutting_board::CuttingBoard;
use crate::ingredient::{Ingredient, IngredientKind, ingredient_color, spawn_ingredient_top_layer};
use crate::plate::Plate;
use crate::trash_can::TakingOut;
use crate::worker::{
    Carrying, Cleaning, Cooking, Cutting, Delivery, FulfillingOrder, Placing, Serving, Worker,
    next_step,
};
use crate::workstation::{WorkStation, is_in_front, station_front_spot};
use bevy::prelude::*;
use std::collections::HashMap;

/// Exchanges a carried `Tomato` for a `SlicedTomato` at the
/// cutting board (spec 045), mirroring `plate_place_system`:
/// assignment and execution in one pass, gated by
/// `CuttingBoardPlugin` / the harness chain to `Gameplay` +
/// `DayPhase::Open`. At most one worker is assigned per board
/// per pass.
pub fn cutting_exchange_system(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    board_query: Query<(Entity, &Position, &Dimensions, &WorkStation, &CuttingBoard)>,
    plate_query: Query<(&Position, &Dimensions, &WorkStation), With<Plate>>,
    mut worker_query: Query<(
        Entity,
        &mut Worker,
        &mut Movement,
        &Position,
        &Carrying,
        Option<&Delivery>,
        Option<&Serving>,
        Option<&Cleaning>,
        Option<&TakingOut>,
        Option<&Placing>,
        Option<&Cutting>,
        Option<&Cooking>,
        Option<&mut FulfillingOrder>,
    )>,
    ingredient_query: Query<&Ingredient>,
) {
    // Assignment: first eligible carrying worker per board.
    // `Cutting` inserts are deferred, so record assignments
    // locally for same-frame execution below.
    let mut assigned: HashMap<Entity, (Entity, Entity)> = HashMap::new();
    for (board_entity, board_pos, board_dims, board_ws, _board) in board_query.iter() {
        let board_pos = Vec2::new(board_pos.x, board_pos.y);
        for (
            worker_entity,
            mut worker,
            mut movement,
            _,
            carrying,
            delivery,
            serving,
            cleaning,
            taking_out,
            placing,
            cutting,
            cooking,
            order,
        ) in worker_query.iter_mut()
        {
            if assigned.contains_key(&worker_entity) {
                continue;
            }
            let Ok(ingredient) = ingredient_query.get(carrying.ingredient) else {
                continue;
            };
            if ingredient.kind != IngredientKind::Tomato {
                continue;
            }
            // Only order workers at the CutTomato step cut (spec 052).
            if order
                .map(|o| o.step)
                .map(|s| s != crate::worker::OrderStep::CutTomato)
                .unwrap_or(true)
            {
                continue;
            }
            if delivery.is_some()
                || serving.is_some()
                || cleaning.is_some()
                || taking_out.is_some()
                || placing.is_some()
                || cutting.is_some()
                || cooking.is_some()
            {
                continue;
            }
            worker.is_busy = true;
            movement.target = Some(station_front_spot(board_pos, board_dims, board_ws.side));
            commands.entity(worker_entity).insert(Cutting {
                board: board_entity,
                ingredient: carrying.ingredient,
            });
            assigned.insert(worker_entity, (board_entity, carrying.ingredient));
            break;
        }
    }
    // Execution: workers assigned this pass or in an earlier
    // one (`Cutting` already flushed) who are in front of the
    // board. Exchange on arrival; cancel if the ingredient or
    // board is gone.
    for (
        worker_entity,
        mut worker,
        mut movement,
        worker_pos,
        _carrying,
        _,
        _,
        _,
        _,
        _,
        cutting,
        _cooking,
        order,
    ) in worker_query.iter_mut()
    {
        let (board_entity, ingredient_entity) = match cutting {
            Some(c) => (c.board, c.ingredient),
            None => match assigned.get(&worker_entity) {
                Some(&(board, ingredient)) => (board, ingredient),
                None => continue,
            },
        };
        let Ok((_, board_pos, board_dims, board_ws, _)) = board_query.get(board_entity) else {
            commands.entity(worker_entity).remove::<Cutting>();
            worker.is_busy = false;
            movement.target = Some(worker.home);
            continue;
        };
        let Ok(ingredient) = ingredient_query.get(ingredient_entity) else {
            commands.entity(worker_entity).remove::<Cutting>();
            worker.is_busy = false;
            movement.target = Some(worker.home);
            continue;
        };
        if ingredient.kind != IngredientKind::Tomato {
            continue;
        }
        if !is_in_front(
            Vec2::new(worker_pos.x, worker_pos.y),
            Vec2::new(board_pos.x, board_pos.y),
            board_dims,
            board_ws.side,
        ) {
            continue;
        }
        // Exchange: despawn the Tomato, spawn a 32x32 SlicedTomato
        // at the worker, re-point Carrying at it.
        commands.entity(ingredient_entity).despawn();
        let new_id = commands
            .spawn((
                Position {
                    x: worker_pos.x,
                    y: worker_pos.y,
                },
                Dimensions {
                    width: 32.0,
                    height: 32.0,
                },
                Ingredient {
                    kind: IngredientKind::SlicedTomato,
                },
                Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
                MeshMaterial2d(material_assets.add(ingredient_color(IngredientKind::SlicedTomato))),
                Transform::from_xyz(worker_pos.x, worker_pos.y, 0.0),
            ))
            .id();
        commands.entity(new_id).with_children(|parent| {
            spawn_ingredient_top_layer(
                parent,
                IngredientKind::SlicedTomato,
                &mut mesh_assets,
                &mut material_assets,
            );
        });
        commands
            .entity(worker_entity)
            .insert(Carrying { ingredient: new_id });
        commands.entity(worker_entity).remove::<Cutting>();
        if let Some(mut order) = order {
            if let Some(next) = next_step(order.step) {
                order.step = next;
                movement.target = plate_query.iter().next().map(|(pos, dims, ws)| {
                    station_front_spot(Vec2::new(pos.x, pos.y), dims, ws.side)
                });
                continue;
            }
        }
        worker.is_busy = false;
        movement.target = Some(worker.home);
    }
}
