use crate::common::{Movement, Position};
use crate::day::DayLedger;
use crate::food::Food;
use crate::game_state::{Money, ORDER_INCOME};
use crate::ingredient::Ingredient;
use crate::mess::Mess;
use crate::patron::{DiningTimer, FoodRequest, MealChoice, MealChoiceKind, Patron, PatronState};
use crate::patron::{SpeechBubble, SpeechKind, VisibilityTimer};
use crate::register::WaitingQueue;
use crate::plate::Plate;
use crate::worker::{
    Carrying, Cleaning, Cooking, Cutting, CurrentTask, Delivery, HamburgerTaskQueue, Placing,
    Serving, TaskKind, Worker,
};
use crate::workstation::{WorkStation, WorkStationSide, station_front_spot};
use bevy::prelude::*;
use rand::Rng;

pub fn worker_serving_system(
    mut commands: Commands,
    register_query: Query<&Position, With<crate::register::Register>>,
    mut worker_query: Query<(Entity, &mut Movement, &Position, &Serving)>,
) {
    let Some(reg_pos) = register_query.iter().next() else {
        return;
    };
    for (worker_ent, mut movement, worker_pos, serving) in worker_query.iter_mut() {
        if Vec2::new(worker_pos.x, worker_pos.y).distance(Vec2::new(reg_pos.x, reg_pos.y)) <= 1.0 {
            commands.spawn((
                SpeechBubble {
                    owner: worker_ent,
                    craving: serving.craving,
                    kind: SpeechKind::Ok,
                },
                Transform::default(),
                VisibilityTimer(Timer::from_seconds(2.0, TimerMode::Once)),
                Visibility::Visible,
                GlobalTransform::default(),
            ));
            commands.entity(worker_ent).remove::<Serving>();
            movement.target = None;
        }
    }
}

pub fn worker_delivery_system(
    mut commands: Commands,
    mut money: ResMut<Money>,
    mut day_ledger: ResMut<DayLedger>,
    mut worker_query: Query<(
        Entity,
        &mut Worker,
        &mut Movement,
        &Position,
        Option<&mut Delivery>,
        Option<&crate::trash_can::TakingOut>,
        Option<&Placing>,
        Option<&Cutting>,
        Option<&Cooking>,
        Option<&mut CurrentTask>,
    )>,
    mut register_query: Query<(&mut WaitingQueue,)>,
    food_query: Query<(Entity, &Food, &Position)>,
    mut patron_query: Query<(Entity, &mut Patron, &Position, Option<&FoodRequest>)>,
) {
    // Food already claimed by any worker's Delivery (from a previous frame's
    // deferred insert, or an earlier assignment this run).
    let mut claimed: std::collections::HashSet<Entity> = worker_query
        .iter()
        .filter_map(|(_, _, _, _, delivery, _, _, _, _, _)| delivery.as_ref().map(|d| d.food))
        .collect();
    // Patrons who already have a worker on a Deliver task: free
    // workers must not claim their food, or the claiming worker
    // waits forever at the plate while the food is carried away.
    let deliver_patrons: std::collections::HashSet<Entity> = worker_query
        .iter()
        .filter_map(|(_, _, _, _, _, _, _, _, _, task)| {
            task.filter(|t| t.step == crate::worker::OrderStep::Deliver).map(|t| t.patron)
        })
        .collect();

    for (
        worker_ent,
        mut worker,
        mut movement,
        worker_pos,
        delivery,
        taking_out,
        placing,
        cutting,
        cooking,
        order,
    ) in worker_query.iter_mut()
    {
        if taking_out.is_some() || placing.is_some() || cutting.is_some() || cooking.is_some() {
            continue;
        }
        if delivery.is_some() {
            let delivery = delivery.unwrap();
            let food_pos = food_query.get(delivery.food).ok().map(|(_, _, pos)| *pos);
            let patron_pos = patron_query
                .get(delivery.patron)
                .ok()
                .map(|(_, _, pos, _)| *pos);

            // Patron no longer waiting, or the food is gone (duplicate assignment):
            // cancel the delivery.
            let waiting = register_query
                .iter_mut()
                .next()
                .is_some_and(|(queue,)| queue.queue.contains(&delivery.patron));
                    if !waiting || food_pos.is_none() {
                        commands.entity(worker_ent).remove::<Delivery>();
                        commands.entity(worker_ent).remove::<CurrentTask>();
                // Keep is_busy until home so the worker is not reassigned mid-return.
                movement.target = Some(worker.home);
                continue;
            }

            if !delivery.carried {
                if let Some(food_pos) = food_pos {
                    if Vec2::new(worker_pos.x, worker_pos.y).distance(Vec2::new(food_pos.x, food_pos.y))
                        <= 1.0
                    {
                        // Picked up: retarget to the patron.
                        commands.entity(worker_ent).insert(Delivery {
                            food: delivery.food,
                            patron: delivery.patron,
                            carried: true,
                        });
                        if let Some(patron_pos) = patron_pos {
                            movement.target = Some(Vec2::new(patron_pos.x, patron_pos.y));
                        }
                    }
                }
            } else if let Some(patron_pos) = patron_pos {
                // Patron keeps moving into their waiting slot; track them live.
                movement.target = Some(Vec2::new(patron_pos.x, patron_pos.y));
                    if Vec2::new(worker_pos.x, worker_pos.y).distance(Vec2::new(patron_pos.x, patron_pos.y))
                        <= 1.0
                    {
                        // Delivered.
                    for (mut waiting_queue,) in register_query.iter_mut() {
                        waiting_queue.queue.retain(|&e| e != delivery.patron);
                    }
                    if let Ok((_, mut patron, _, _)) = patron_query.get_mut(delivery.patron) {
                        patron.state = PatronState::Dining;
                    }
                    // Random 75/25: eat in (seat + dwell timer) or take to go (bubble).
                    let choice = if rand::thread_rng().gen_bool(0.75) {
                        MealChoiceKind::EatIn
                    } else {
                        MealChoiceKind::TakeToGo
                    };
                    commands.entity(delivery.patron).insert(MealChoice(choice));
                    if choice == MealChoiceKind::EatIn {
                        let dwell = rand::thread_rng().gen_range(10.0..=20.0);
                        commands
                            .entity(delivery.patron)
                            .insert(DiningTimer(Timer::from_seconds(dwell, TimerMode::Once)));
                    } else if let Ok((_, patron, _, _)) = patron_query.get(delivery.patron) {
                        commands.spawn((
                            SpeechBubble {
                                owner: delivery.patron,
                                craving: patron.craving,
                                kind: SpeechKind::ToGo,
                            },
                            Transform::default(),
                            VisibilityTimer(Timer::from_seconds(2.0, TimerMode::Once)),
                            Visibility::Visible,
                            GlobalTransform::default(),
                        ));
                    }
                    commands.entity(delivery.patron).remove::<FoodRequest>();
                    commands.entity(delivery.food).despawn();
                    commands.entity(worker_ent).remove::<Delivery>();
                    commands.entity(worker_ent).remove::<CurrentTask>();
                    money.0 += ORDER_INCOME;
                    day_ledger.record_income(ORDER_INCOME);
                    // Keep is_busy until home so the worker is not reassigned mid-return.
                    movement.target = Some(worker.home);
                }
            }
        } else if movement.target == Some(worker.home) {
            // Returning home: clear the target and free the worker on
            // arrival. `is_busy` may already be false (e.g. a close
            // freed the worker); arrival still needs the target gone.
            if Vec2::new(worker_pos.x, worker_pos.y).distance(worker.home) <= 1.0 {
                movement.target = None;
                worker.is_busy = false;
            }
        } else if order
            .as_ref()
            .map(|o| o.step)
            .map(|s| s == crate::worker::OrderStep::Deliver)
            .unwrap_or(!worker.is_busy)
        {
            // Workers who claimed the Deliver task pick up the
            // plate-spawned food for their patron only; free
            // workers pick up matching food for any waiting patron.
            let Some((waiting_queue,)) = register_query.iter_mut().next() else {
                continue;
            };
            for &patron_ent in &waiting_queue.queue {
                let Ok((_, _patron, _, request)) = patron_query.get(patron_ent) else {
                    continue;
                };
                let Some(request) = request else {
                    continue;
                };
                if order.is_some()
                    && order
                        .as_ref()
                        .map(|o| o.patron)
                        .map(|p| p != patron_ent)
                        .unwrap_or(true)
                {
                    continue;
                }
                // Free workers must not claim food for a patron who
                // already has a worker on a Deliver task.
                if order.is_none() && deliver_patrons.contains(&patron_ent) {
                    continue;
                }
                let mut assigned = false;
                for (food_ent, food, food_pos) in food_query.iter() {
                    if food.craving == request.craving && !claimed.contains(&food_ent) {
                        claimed.insert(food_ent);
                        worker.is_busy = true;
                        movement.target = Some(Vec2::new(food_pos.x, food_pos.y));
                        commands.entity(worker_ent).insert(Delivery {
                            food: food_ent,
                            patron: patron_ent,
                            carried: false,
                        });
                        assigned = true;
                        break;
                    }
                }
                if assigned {
                    break;
                }
            }
        }
    }
}

pub fn worker_cleaning_system(
    mut commands: Commands,
    mut worker_query: Query<(
        Entity,
        &mut Worker,
        &mut Movement,
        &Position,
        Option<&Delivery>,
        Option<&Serving>,
        Option<&Cleaning>,
        Option<&Placing>,
        Option<&Cutting>,
        Option<&Cooking>,
    )>,
    mut mess_query: Query<(Entity, &mut Mess, &Position)>,
) {
    for (
        worker_ent,
        mut worker,
        mut movement,
        worker_pos,
        delivery,
        serving,
        cleaning,
        placing,
        cutting,
        cooking,
    ) in worker_query.iter_mut()
    {
        if cleaning.is_some() {
            let cleaning = cleaning.unwrap();
            if let Ok((mess_ent, _, mess_pos)) = mess_query.get(cleaning.mess) {
                if Vec2::new(worker_pos.x, worker_pos.y).distance(Vec2::new(mess_pos.x, mess_pos.y))
                    <= 1.0
                {
                    commands.entity(mess_ent).despawn();
                    commands.entity(worker_ent).remove::<Cleaning>();
                    movement.target = Some(worker.home);
                }
            } else {
                // Mess already cleaned: cancel and return home.
                commands.entity(worker_ent).remove::<Cleaning>();
                movement.target = Some(worker.home);
            }
        } else if !worker.is_busy
            && delivery.is_none()
            && serving.is_none()
            && placing.is_none()
            && cutting.is_none()
            && cooking.is_none()
        {
            // Assign the oldest unclaimed mess (iteration order = spawn
            // order). Only claim one mess per worker per frame.
            for (mess_ent, mut mess, mess_pos) in mess_query.iter_mut() {
                if !mess.claimed {
                    mess.claimed = true;
                    worker.is_busy = true;
                    movement.target = Some(Vec2::new(mess_pos.x, mess_pos.y));
                    commands
                        .entity(worker_ent)
                        .insert(Cleaning { mess: mess_ent });
                    break;
                }
            }
        }
    }
}

pub fn worker_take_out_system(
    mut commands: Commands,
    time: Res<Time>,
    window_query: Query<&Window>,
    mut trash_level: ResMut<crate::trash_can::TrashLevel>,
    trash_can_query: Query<&Position, With<crate::trash_can::TrashCan>>,
    mut worker_query: Query<(
        Entity,
        &mut Worker,
        &mut Movement,
        &Position,
        Option<&Delivery>,
        Option<&Serving>,
        Option<&Cleaning>,
        Option<&Placing>,
        Option<&Cutting>,
        Option<&Cooking>,
        Option<&mut crate::trash_can::TakingOut>,
    )>,
) {
    let Some(can_pos) = trash_can_query.iter().next().map(|p| Vec2::new(p.x, p.y)) else {
        return;
    };
    let half_width = window_query
        .iter()
        .next()
        .map(|w| w.width() / 2.0)
        .unwrap_or(640.0);

    // One take-out at a time: skip assignment if one is already in flight.
    let any_taking_out = worker_query
        .iter()
        .any(|(_, _, _, _, _, _, _, _, _, _, taking_out)| taking_out.is_some());

    for (
        worker_ent,
        mut worker,
        mut movement,
        worker_pos,
        delivery,
        serving,
        cleaning,
        placing,
        cutting,
        cooking,
        taking_out,
    ) in worker_query.iter_mut()
    {
        if let Some(mut taking_out) = taking_out {
            match taking_out.phase {
                crate::trash_can::TakingOutPhase::ToCan => {
                    if Vec2::new(worker_pos.x, worker_pos.y).distance(can_pos) <= 1.0 {
                        // Adjacent: take the trash out, then walk offscreen.
                        trash_level.0 = 0;
                        taking_out.phase = crate::trash_can::TakingOutPhase::Offscreen;
                        movement.target = Some(Vec2::new(half_width + 100.0, worker_pos.y));
                    }
                }
                crate::trash_can::TakingOutPhase::Offscreen => {
                    // Wait offscreen, then head home. The timer only ticks
                    // once the worker is past the despawn threshold.
                    if worker_pos.x > half_width + 32.0 {
                        taking_out.wait.tick(time.delta());
                        if taking_out.wait.is_finished() {
                            taking_out.phase = crate::trash_can::TakingOutPhase::ReturningHome;
                            movement.target = Some(worker.home);
                        }
                    }
                }
                crate::trash_can::TakingOutPhase::ReturningHome => {
                    if Vec2::new(worker_pos.x, worker_pos.y).distance(worker.home) <= 1.0 {
                        movement.target = None;
                        worker.is_busy = false;
                        commands
                            .entity(worker_ent)
                            .remove::<crate::trash_can::TakingOut>();
                    }
                }
            }
            continue;
        }

        if !any_taking_out
            && trash_level.0 > 80
            && !worker.is_busy
            && delivery.is_none()
            && serving.is_none()
            && cleaning.is_none()
            && placing.is_none()
            && cutting.is_none()
            && cooking.is_none()
        {
            let mut rng = rand::thread_rng();
            worker.is_busy = true;
            movement.target = Some(can_pos);
            commands
                .entity(worker_ent)
                .insert(crate::trash_can::TakingOut {
                    phase: crate::trash_can::TakingOutPhase::ToCan,
                    wait: Timer::from_seconds(
                        rng.gen_range(2.0..=5.0),
                        bevy::prelude::TimerMode::Once,
                    ),
                });
            // Only one assignment per frame.
            break;
        }
    }
}

/// Assigns an idle worker (no task, no target, no `Path`) to the
/// farthest useful station — register, cutting board, cooler, food
/// or ingredient spawner, or home — so they walk to a place that
/// matters instead of a random destination. Real task systems
/// (delivery, cleaning, take-out, serving) overwrite the target
/// when assigned; the worker stands at the station until then.
///
/// Stations are standing spots in *front* of the station's facing
/// side (spec 043: the scene's stations face south, toward the bottom
/// of the screen), not on top of it, so workers do not overlap the
/// Shared-queue task assignment (spec 052): waiting hamburger
/// patrons get a `PullBun` task enqueued once, then any free
/// worker claims the first queued task — one ingredient task
/// per worker, not a whole order end-to-end. Completing a task
/// enqueues the next ingredient task for the same patron (see
/// the station systems), so different workers can build the
/// same hamburger in parallel.
pub fn worker_task_assignment_system(
    mut commands: Commands,
    mut worker_query: Query<(
        Entity,
        &mut Worker,
        &mut Movement,
        Option<&Delivery>,
        Option<&Serving>,
        Option<&Cleaning>,
        Option<&crate::trash_can::TakingOut>,
        Option<&Carrying>,
        Option<&Placing>,
        Option<&Cutting>,
        Option<&Cooking>,
        Option<&CurrentTask>,
    )>,
    mut task_queue: ResMut<HamburgerTaskQueue>,
    cooler_query: Query<(&crate::common::Position, &crate::common::Dimensions, &WorkStation), With<crate::cooler::Cooler>>,
    plate_query: Query<(&crate::common::Position, &crate::common::Dimensions, &WorkStation, &Plate)>,
    register_query: Query<&WaitingQueue>,
    patron_query: Query<(Entity, &crate::patron::Patron, Option<&FoodRequest>)>,
) {
    let cooler_front = cooler_query.iter().next().map(|(pos, dims, ws)| {
        station_front_spot(Vec2::new(pos.x, pos.y), dims, ws.side)
    });
    let plate_front = plate_query
        .iter()
        .next()
        .map(|(pos, dims, ws, _)| station_front_spot(Vec2::new(pos.x, pos.y), dims, ws.side));
    // Patrons already being worked on (claimed) or already queued.
    let active_patrons: std::collections::HashSet<Entity> = worker_query
        .iter()
        .filter_map(|(_, _, _, _, _, _, _, _, _, _, _, task)| task.map(|t| t.patron))
        .collect();
    // The plate is a single shared assembly surface: only one
    // patron's assembly may be in progress at a time. Enqueueing
    // a second patron's PullBun while the first patron's plate
    // is still being built strands both workers at the plate
    // carrying duplicate ingredients, and the queued PullTomato
    // task can never be claimed (both workers are stuck).
    // Wait until the plate is clear and no ingredient task is
    // claimed or queued before enqueueing a new PullBun.
    let plate_has_contents = plate_query
        .iter()
        .any(|(_, _, _, plate)| !plate.contents.is_empty());
    let ingredient_task_claimed = worker_query
        .iter()
        .any(|(_, _, _, _, _, _, _, _, _, _, _, task)| {
            task.as_ref().map(|t| t.step != crate::worker::OrderStep::Deliver).unwrap_or(false)
        });
    let ingredient_task_queued = task_queue
        .tasks
        .iter()
        .any(|t| t.kind != crate::worker::TaskKind::Deliver);
    let mut plate_free = !plate_has_contents && !ingredient_task_claimed && !ingredient_task_queued;
    for waiting_queue in register_query.iter() {
        for &patron_ent in &waiting_queue.queue {
            let Ok((_, _, request)) = patron_query.get(patron_ent) else {
                continue;
            };
            let Some(request) = request else {
                continue;
            };
            if request.craving != crate::patron::Craving::Hamburger {
                continue;
            }
            if active_patrons.contains(&patron_ent)
                || task_queue
                    .tasks
                    .iter()
                    .any(|t| t.patron == patron_ent)
                || !plate_free
            {
                continue;
            }
            // Only one PullBun per pass: the plate is reserved for
            // that patron now, so stop enqueuing for others.
            crate::worker::enqueue_task(&mut task_queue, patron_ent, TaskKind::PullBun);
            plate_free = false;
            break;
        }
    }
    if task_queue.tasks.is_empty() {
        return;
    }
    for (
        worker_ent,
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
        task,
    ) in worker_query.iter_mut()
    {
        if worker.is_busy
            || movement.target.is_some()
            || delivery.is_some()
            || serving.is_some()
            || cleaning.is_some()
            || taking_out.is_some()
            || carrying.is_some()
            || placing.is_some()
            || cutting.is_some()
            || cooking.is_some()
            || task.is_some()
        {
            continue;
        }
        let Some(front_task) = task_queue.tasks.first() else {
            return;
        };
        let (patron, kind) = (front_task.patron, front_task.kind);
        task_queue.tasks.remove(0);
        worker.is_busy = true;
        movement.target = match kind {
            TaskKind::PullBun | TaskKind::PullPatty | TaskKind::PullTomato => cooler_front,
            TaskKind::Deliver => plate_front,
        };
        commands.entity(worker_ent).insert(CurrentTask {
            patron,
            step: match kind {
                TaskKind::PullBun => crate::worker::OrderStep::PullBun,
                TaskKind::PullPatty => crate::worker::OrderStep::PullPatty,
                TaskKind::PullTomato => crate::worker::OrderStep::PullTomato,
                TaskKind::Deliver => crate::worker::OrderStep::Deliver,
            },
        });
    }
}

/// Idle workers stay at / return to home (spec 052): they no
/// longer wander to work stations. Workers with a task, an
/// order, a path, or a target are left alone.
pub fn worker_idle_system(
    mut worker_query: Query<
        (
            Entity,
            &mut Worker,
            &mut Movement,
            &Position,
            Option<&crate::common::nav::Path>,
            Option<&Delivery>,
            Option<&Serving>,
            Option<&Cleaning>,
            Option<&crate::trash_can::TakingOut>,
            Option<&Carrying>,
            Option<&Placing>,
            Option<&Cutting>,
            Option<&Cooking>,
            Option<&CurrentTask>,
        ),
        With<Worker>,
    >,
) {
    for (
        entity,
        worker,
        mut movement,
        pos,
        path,
        delivery,
        serving,
        cleaning,
        taking_out,
        carrying,
        placing,
        cutting,
        cooking,
        task,
    ) in worker_query.iter_mut()
    {
        if worker.is_busy
            || movement.target.is_some()
            || path.is_some()
            || delivery.is_some()
            || serving.is_some()
            || cleaning.is_some()
            || taking_out.is_some()
            || carrying.is_some()
            || placing.is_some()
            || cutting.is_some()
            || cooking.is_some()
            || task.is_some()
        {
            continue;
        }
        let here = Vec2::new(pos.x, pos.y);
        if here.distance(worker.home) > 1.0 {
            movement.target = Some(worker.home);
        }
        let _ = entity;
    }
}

pub fn worker_movement_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(
        Entity,
        &mut Position,
        &mut Transform,
        &Movement,
        Option<&mut crate::common::nav::Path>,
    )>,
) {
    let dt = time.delta_secs();
    for (entity, mut pos, mut transform, movement, mut path) in query.iter_mut() {
        let Some(_target) = movement.target else {
            continue;
        };
        // Walk the stored waypoints in order; clear the path on
        // arrival (the consuming systems clear `Movement.target`).
        if let Some(path) = path.as_mut() {
            if path.waypoints.is_empty() {
                commands.entity(entity).remove::<crate::common::nav::Path>();
            } else if let Some(waypoint) = path.waypoints.first() {
                let diff = *waypoint - Vec2::new(pos.x, pos.y);
                if diff.length() <= 1.0 {
                    path.waypoints.remove(0);
                    if path.waypoints.is_empty() {
                        commands.entity(entity).remove::<crate::common::nav::Path>();
                    }
                } else {
                    let dir = diff.normalize();
                    pos.x += dir.x * movement.speed * dt;
                    pos.y += dir.y * movement.speed * dt;
                }
            }
        } else {
            // No `Path` yet (compute_path has not run this frame):
            // wait rather than walk a direct line through the
            // wall or other obstacles.
        }
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
    }
}

/// Syncs carried entities to their carrier's position: delivered
/// food (`Delivery.carried`) and pulled cooler ingredients
/// (`Carrying`, spec 042) follow their worker frame-for-frame.
pub fn worker_carry_sync_system(
    mut set: ParamSet<(
        Query<(&Position, &Delivery), With<Worker>>,
        Query<(&mut Position, &mut Transform), With<Food>>,
        Query<(&Position, &Carrying), With<Worker>>,
        Query<(&mut Position, &mut Transform), With<Ingredient>>,
    )>,
) {
    let carried: Vec<(Vec2, Entity)> = set
        .p0()
        .iter()
        .filter_map(|(worker_pos, delivery)| {
            delivery
                .carried
                .then_some((Vec2::new(worker_pos.x, worker_pos.y), delivery.food))
        })
        .collect();

    for (worker_pos, food_ent) in carried {
        if let Ok((mut food_pos, mut food_transform)) = set.p1().get_mut(food_ent) {
            food_pos.x = worker_pos.x;
            food_pos.y = worker_pos.y;
            food_transform.translation.x = worker_pos.x;
            food_transform.translation.y = worker_pos.y;
        }
    }

    let carrying: Vec<(Vec2, Entity)> = set
        .p2()
        .iter()
        .map(|(worker_pos, carrying)| (Vec2::new(worker_pos.x, worker_pos.y), carrying.ingredient))
        .collect();

    for (worker_pos, ingredient_ent) in carrying {
        if let Ok((mut ing_pos, mut ing_transform)) = set.p3().get_mut(ingredient_ent) {
            ing_pos.x = worker_pos.x;
            ing_pos.y = worker_pos.y;
            ing_transform.translation.x = worker_pos.x;
            ing_transform.translation.y = worker_pos.y;
        }
    }
}

/// Registers the worker domain. `worker_idle_system` sits between
/// `build_nav_grid` and `compute_path` (anchored in `NavPlugin`);
/// the remaining systems run after the patron systems.
pub struct WorkerPlugin;

impl Plugin for WorkerPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Worker>()
            .register_type::<CurrentTask>()
        .init_resource::<HamburgerTaskQueue>()
            .register_type::<Delivery>()
            .register_type::<Placing>()
            .register_type::<Cutting>()
            .register_type::<Cooking>()
            .register_type::<Carrying>()
            .add_systems(
                Update,
                worker_idle_system
                    .run_if(in_state(crate::game_state::GameStates::Gameplay))
                    .run_if(resource_equals::<crate::day::DayPhase>(
                        crate::day::DayPhase::Open,
                    )),
            )
            .add_systems(
                Update,
                (
                    worker_task_assignment_system
                        .run_if(in_state(crate::game_state::GameStates::Gameplay))
                        .run_if(resource_equals::<crate::day::DayPhase>(
                            crate::day::DayPhase::Open,
                        )),
                    worker_movement_system
                        .run_if(in_state(crate::game_state::GameStates::Gameplay)),
                    worker_serving_system.run_if(in_state(crate::game_state::GameStates::Gameplay)),
                    worker_delivery_system
                        .run_if(in_state(crate::game_state::GameStates::Gameplay)),
                    worker_cleaning_system
                        .run_if(in_state(crate::game_state::GameStates::Gameplay))
                        .run_if(resource_equals::<crate::day::DayPhase>(
                            crate::day::DayPhase::Open,
                        )),
                    worker_take_out_system
                        .run_if(in_state(crate::game_state::GameStates::Gameplay))
                        .run_if(resource_equals::<crate::day::DayPhase>(
                            crate::day::DayPhase::Open,
                        )),
                    worker_carry_sync_system
                        .run_if(in_state(crate::game_state::GameStates::Gameplay)),
                )
                    .chain()
                    .after(crate::patron::systems::patron_movement_system),
            );
    }
}
