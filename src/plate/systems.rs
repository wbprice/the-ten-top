use crate::common::{Dimensions, Movement, Position};
use crate::cooler::Cooler;
use crate::food::{Food, craving_color, spawn_food_top_layer};
use crate::ingredient::Ingredient;
use crate::plate::Plate;
use crate::recipe::match_recipe;
use crate::trash_can::TakingOut;
use crate::worker::{
    Carrying, Cleaning, Cooking, Cutting, Delivery, FulfillingOrder, Placing, Serving, Worker,
    next_step,
};
use crate::workstation::{WorkStation, is_in_front, station_front_spot};
use bevy::prelude::*;
use std::collections::HashMap;

/// Assigns and executes the `Placing` task (spec 044): a free worker
/// carrying an ingredient is assigned to the plate — `is_busy` set,
/// `Movement.target` set to the plate's front spot, `Placing`
/// inserted — and once the worker is in front, the carried kind is
/// appended via `Plate::place`, the ingredient entity is despawned,
/// `Carrying`/`Placing` are removed, and the worker retargets home.
/// A successful placement then checks `recipe::match_recipe`; on a
/// match a 32x32 `Food` spawns at the plate with its top layer.
///
/// At most one worker is assigned per plate per pass, and no
/// assignment is made when the plate is full. Assignment and
/// execution run in one pass, so a worker already standing in front
/// places in the same frame.
pub fn plate_place_system(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    mut plate_query: Query<(Entity, &Position, &Dimensions, &WorkStation, &mut Plate)>,
    cooler_query: Query<(&Position, &Dimensions, &WorkStation), With<Cooler>>,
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
    // Assignment: first eligible carrying worker per plate. Record
    // the assignments locally: the `Placing` insert is deferred, so
    // execution below must not rely on reading it back this pass.
    let mut assigned: HashMap<Entity, (Entity, Entity)> = HashMap::new();
    for (plate_entity, plate_pos, plate_dims, plate_ws, plate) in plate_query.iter_mut() {
        if plate.contents.len() >= plate.capacity {
            continue;
        }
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
            // Only order workers at a Place* step place their ingredient.
            let matches_step = matches!(
                order,
                Some(o) if matches!(
                    (o.step, ingredient_query.get(carrying.ingredient).ok().map(|i| i.kind)),
                    (crate::worker::OrderStep::PlaceBun, Some(crate::ingredient::IngredientKind::Bun))
                    | (crate::worker::OrderStep::PlacePatty, Some(crate::ingredient::IngredientKind::CookedPatty))
                    | (crate::worker::OrderStep::PlaceTomato, Some(crate::ingredient::IngredientKind::SlicedTomato))
                )
            );
            if !matches_step {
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
                Vec2::new(plate_pos.x, plate_pos.y),
                plate_dims,
                plate_ws.side,
            ));
            commands.entity(worker_entity).insert(Placing {
                plate: plate_entity,
                ingredient: carrying.ingredient,
            });
            assigned.insert(worker_entity, (plate_entity, carrying.ingredient));
            break;
        }
    }

    // Execution: workers assigned this pass (from `assigned`) or in
    // an earlier one (`Placing` already flushed) who are in front
    // of the plate.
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
        placing,
        _cutting,
        _cooking,
        order,
    ) in worker_query.iter_mut()
    {
        let (plate_entity, ingredient_entity) = match placing {
            Some(p) => (p.plate, p.ingredient),
            None => match assigned.get(&worker_entity) {
                Some(&assignment) => assignment,
                None => continue,
            },
        };
        let Some((_, plate_pos, plate_dims, plate_ws, mut plate)) =
            plate_query.get_mut(plate_entity).ok()
        else {
            // Plate gone: cancel and go home.
            commands.entity(worker_entity).remove::<Placing>();
            worker.is_busy = false;
            movement.target = Some(worker.home);
            continue;
        };
        if !is_in_front(
            Vec2::new(worker_pos.x, worker_pos.y),
            Vec2::new(plate_pos.x, plate_pos.y),
            plate_dims,
            plate_ws.side,
        ) {
            continue;
        }
        let Some(ingredient) = ingredient_query.get(ingredient_entity).ok() else {
            commands.entity(worker_entity).remove::<Placing>();
            worker.is_busy = false;
            movement.target = Some(worker.home);
            continue;
        };
        if !plate.place(ingredient.kind) {
            // Full plate: cancel, keep carrying, go home.
            commands.entity(worker_entity).remove::<Placing>();
            worker.is_busy = false;
            movement.target = Some(worker.home);
            continue;
        }
        commands.entity(ingredient_entity).despawn();
        commands.entity(worker_entity).remove::<Carrying>();
        commands.entity(worker_entity).remove::<Placing>();
        // A recipe match spawns the food at the plate and ends the
        // assembly: the order worker goes to the food (Deliver).
        if let Some(craving) = match_recipe(&mut plate.contents) {
            let food_id = commands
                .spawn((
                    Position {
                        x: plate_pos.x,
                        y: plate_pos.y,
                    },
                    Dimensions {
                        width: 32.0,
                        height: 32.0,
                    },
                    Food { craving },
                    Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
                    MeshMaterial2d(material_assets.add(craving_color(craving))),
                    Transform::from_xyz(plate_pos.x, plate_pos.y, 0.0),
                ))
                .id();
            commands.entity(food_id).with_children(|parent| {
                spawn_food_top_layer(parent, craving, &mut mesh_assets, &mut material_assets);
            });
            if let Some(mut order) = order {
                order.step = crate::worker::OrderStep::Deliver;
                movement.target = Some(Vec2::new(plate_pos.x, plate_pos.y));
                continue;
            }
            worker.is_busy = false;
            movement.target = Some(worker.home);
            continue;
        }
        // No match: order workers advance to the next step
        // (Pull* -> cooler) and stay busy; others go home.
        if let Some(mut order) = order {
            if let Some(next) = next_step(order.step) {
                order.step = next;
                movement.target = match next {
                    crate::worker::OrderStep::PullBun
                    | crate::worker::OrderStep::PullPatty
                    | crate::worker::OrderStep::PullTomato => {
                        cooler_query.iter().next().map(|(pos, dims, ws)| {
                            station_front_spot(Vec2::new(pos.x, pos.y), dims, ws.side)
                        })
                    }
                    _ => None,
                };
                continue;
            }
        }
        worker.is_busy = false;
        movement.target = Some(worker.home);
    }
}
