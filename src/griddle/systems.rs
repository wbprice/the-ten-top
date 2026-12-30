use crate::common::{Dimensions, Movement, Position};
use crate::griddle::Griddle;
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

/// Exchanges a carried `Patty` for a `CookedPatty` at the griddle
/// (spec 046), mirroring `cutting_exchange_system`: assignment and
/// execution in one pass, gated by `GriddlePlugin` / the harness
/// chain to `Gameplay` + `DayPhase::Open`. At most one worker is
/// assigned per griddle per pass.
pub fn griddle_exchange_system(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    griddle_query: Query<(Entity, &Position, &Dimensions, &WorkStation, &Griddle)>,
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
    // Assignment: first eligible carrying worker per griddle.
    // `Cooking` inserts are deferred, so record assignments
    // locally for same-frame execution below.
    let mut assigned: HashMap<Entity, (Entity, Entity)> = HashMap::new();
    for (griddle_entity, griddle_pos, griddle_dims, griddle_ws, _griddle) in griddle_query.iter() {
        let griddle_pos = Vec2::new(griddle_pos.x, griddle_pos.y);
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
            if ingredient.kind != IngredientKind::Patty {
                continue;
            }
            // Only order workers at the GrillPatty step cook (spec 052).
            if order
                .map(|o| o.step)
                .map(|s| s != crate::worker::OrderStep::GrillPatty)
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
            movement.target = Some(station_front_spot(
                griddle_pos,
                griddle_dims,
                griddle_ws.side,
            ));
            commands.entity(worker_entity).insert(Cooking {
                griddle: griddle_entity,
                ingredient: carrying.ingredient,
            });
            assigned.insert(worker_entity, (griddle_entity, carrying.ingredient));
            break;
        }
    }
    // Execution: workers assigned this pass or in an earlier
    // one (`Cooking` already flushed) who are in front of the
    // griddle. Exchange on arrival; cancel if the ingredient or
    // griddle is gone.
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
        _,
        cooking,
        order,
    ) in worker_query.iter_mut()
    {
        let (griddle_entity, ingredient_entity) = match cooking {
            Some(c) => (c.griddle, c.ingredient),
            None => match assigned.get(&worker_entity) {
                Some(&(griddle, ingredient)) => (griddle, ingredient),
                None => continue,
            },
        };
        let Ok((_, griddle_pos, griddle_dims, griddle_ws, _)) = griddle_query.get(griddle_entity)
        else {
            commands.entity(worker_entity).remove::<Cooking>();
            worker.is_busy = false;
            movement.target = Some(worker.home);
            continue;
        };
        let Ok(ingredient) = ingredient_query.get(ingredient_entity) else {
            commands.entity(worker_entity).remove::<Cooking>();
            worker.is_busy = false;
            movement.target = Some(worker.home);
            continue;
        };
        if ingredient.kind != IngredientKind::Patty {
            continue;
        }
        if !is_in_front(
            Vec2::new(worker_pos.x, worker_pos.y),
            Vec2::new(griddle_pos.x, griddle_pos.y),
            griddle_dims,
            griddle_ws.side,
        ) {
            continue;
        }
        // Exchange: despawn the Patty, spawn a 32x32 CookedPatty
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
                    kind: IngredientKind::CookedPatty,
                },
                Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
                MeshMaterial2d(material_assets.add(ingredient_color(IngredientKind::CookedPatty))),
                Transform::from_xyz(worker_pos.x, worker_pos.y, 0.0),
            ))
            .id();
        commands.entity(new_id).with_children(|parent| {
            spawn_ingredient_top_layer(
                parent,
                IngredientKind::CookedPatty,
                &mut mesh_assets,
                &mut material_assets,
            );
        });
        commands
            .entity(worker_entity)
            .insert(Carrying { ingredient: new_id });
        commands.entity(worker_entity).remove::<Cooking>();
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
