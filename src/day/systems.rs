use crate::common::{Despawning, Movement, Position};
use crate::day::{DAY_LENGTH, FADE_DURATION, DayClock, DayPhase, FadeOverlay, format_clock};
use crate::game_state::{MessSpawnChance, PatronSpawnerTimer};
use crate::patron::{
    DiningTimer, FoodRequest, MealChoice, MealChoiceKind, OrderTimer, Patron, PatronState,
    QueuePosition, QueueVariance,
};
use crate::register::{RegisterQueue, WaitingQueue};
use crate::table::Seated;
use crate::trash_can::{TakingOut, TrashLevel};
use crate::worker::{Cleaning, Delivery, Serving, Worker};
use bevy::prelude::*;
use rand::Rng;

/// Marker for the HUD clock text entity.
#[derive(Component)]
pub struct DayClockText;

/// Advances the day while `Open`; when the day runs out, freezes the clock
/// and switches to `Closing`. When `Closing` and everyone has gone home,
/// starts the next day.
pub fn day_clock_system(
    mut commands: Commands,
    mut next_state: ResMut<NextState<crate::game_state::GameStates>>,
    time: Res<Time>,
    mut clock: ResMut<DayClock>,
    mut phase: ResMut<DayPhase>,
    patrons: Query<&Patron, Without<Despawning>>,
    workers: Query<Entity, With<Worker>>,
    worker_state: Query<(&Worker, &Movement, &Position)>,
    mut spawner_timer: Option<ResMut<PatronSpawnerTimer>>,
    mut food_timer: Option<ResMut<crate::food::FoodSpawnerTimer>>,
    mut ingredient_timer: Option<ResMut<crate::ingredient::IngredientSpawnerTimer>>,
    mut trash_level: ResMut<TrashLevel>,
    mut money: ResMut<crate::game_state::Money>,
    mut ledger: Option<ResMut<crate::wages::WageLedger>>,
    mut rent_ledger: Option<ResMut<crate::rent::RentLedger>>,
    mut name_pool: ResMut<crate::common::name_pool::NamePool>,
) {
    match *phase {
        DayPhase::Open => {
            clock.elapsed += time.delta_secs();
            if clock.elapsed >= DAY_LENGTH {
                clock.elapsed = DAY_LENGTH;
                *phase = DayPhase::Closing;
            }
        }
        DayPhase::Closing => {
            let no_patrons = patrons.iter().count() == 0;
            let all_workers_home = worker_state.iter().all(|(w, m, pos)| {
                !w.is_busy && m.target.is_none() && Vec2::new(pos.x, pos.y).distance(w.home) <= 1.0
            });
            if no_patrons && all_workers_home {
                clock.day += 1;
                clock.elapsed = 0.0;
                *phase = DayPhase::Open;
                if let Some(timer) = spawner_timer.as_mut() {
                    **timer = PatronSpawnerTimer::default();
                }
                if let Some(timer) = food_timer.as_mut() {
                    **timer = crate::food::FoodSpawnerTimer::default();
                }
                if let Some(timer) = ingredient_timer.as_mut() {
                    **timer = crate::ingredient::IngredientSpawnerTimer::default();
                }
                trash_level.0 = 0;
                // Rent first: if the bank seizes the restaurant, no
                // payday runs on the same day.
                let mut seized = false;
                if let Some(mut rent_ledger) = rent_ledger.as_mut()
                    && clock.day >= rent_ledger.next_rent_due
                {
                    seized = !crate::rent::systems::pay_rent(
                        &mut commands,
                        &mut next_state,
                        &mut money,
                        &mut rent_ledger,
                    );
                }
                if !seized
                    && let Some(mut ledger) = ledger.as_mut()
                    && clock.day >= ledger.next_payday
                {
                    crate::wages::systems::run_payday(
                        &mut commands,
                        &mut money,
                        &mut ledger,
                        workers.iter().collect(),
                    );
                }
            }
        }
    }
}

/// Resets transient scene state for the next day, behind the black
/// screen: despawn food/ingredients/messes, clear queues, remove
/// `Path`/`Hatch`. Stations, workers, `Money`, and ledgers are kept.
/// Runs once per day advance, guarded by `last_reset_day`: it fires
/// on the first frame after `day_clock_system` increments the day,
/// never on ordinary `Open` frames. Spawner timers are reset by
/// `day_clock_system` itself.
pub fn reset_scene_system(
    mut commands: Commands,
    clock: Res<DayClock>,
    mut last_reset_day: Local<u32>,
    mut set: ParamSet<(
        Query<Entity, With<crate::food::Food>>,
        Query<Entity, With<crate::ingredient::Ingredient>>,
        Query<Entity, With<crate::mess::Mess>>,
        Query<&mut RegisterQueue>,
        Query<&mut WaitingQueue>,
        Query<(Entity, &crate::common::nav::Path)>,
        Query<(Entity, &crate::common::nav::Hatch)>,
    )>,
) {
    // Run only on the frame the day advanced (day > last seen).
    // `Local` persists across frames, so this fires once per day
    // and never on ordinary `Open` frames.
    if clock.day <= *last_reset_day {
        return;
    }
    *last_reset_day = clock.day;

    for entity in set.p0().iter() {
        commands.entity(entity).despawn();
    }
    for entity in set.p1().iter() {
        commands.entity(entity).despawn();
    }
    for entity in set.p2().iter() {
        commands.entity(entity).despawn();
    }
    for mut queue in set.p3().iter_mut() {
        queue.queue.clear();
    }
    for mut queue in set.p4().iter_mut() {
        queue.queue.clear();
    }
    for (entity, _) in set.p5().iter() {
        commands.entity(entity).remove::<crate::common::nav::Path>();
    }
    for (entity, _) in set.p6().iter() {
        commands.entity(entity).despawn();
    }
}

/// Drives the full-screen black fade overlay: while `Closing`, alpha
/// rises toward 1.0 over `FADE_DURATION`; while `Open`, alpha falls
/// toward 0.0. Clamps at both ends; a no-op when the overlay is
/// already at its target.
pub fn fade_overlay_system(
    time: Res<Time>,
    phase: Res<DayPhase>,
    mut query: Query<&mut bevy::ui::BackgroundColor, With<FadeOverlay>>,
) {
    let dt = time.delta_secs();
    for mut bg in query.iter_mut() {
        let current = bg.0.alpha();
        let step = dt / FADE_DURATION;
        // Snap to the endpoint when within epsilon, so repeated
        // accumulation lands exactly on 0.0 / 1.0.
        let next = match *phase {
            DayPhase::Closing => {
                let n = current + step;
                if (1.0 - n).abs() < 1e-6 || n >= 1.0 { 1.0 } else { n }
            }
            DayPhase::Open => {
                let n = current - step;
                if n.abs() < 1e-6 || n <= 0.0 { 0.0 } else { n }
            }
        };
        if next != current {
            bg.0 = Color::srgba(0.0, 0.0, 0.0, next);
        }
    }
}

/// Shows the "Day N" banner when the next day begins, and hides it
/// once the fade-in completes (overlay alpha reaches 0.0). The
/// banner sits between the world and the fade overlay (z 900 < 999),
/// so it is visible behind the black screen and revealed as the
/// fade lifts. Runs after `fade_overlay_system` so the alpha read
/// reflects the current frame.
pub fn day_banner_system(
    clock: Res<DayClock>,
    mut last_banner_day: Local<Option<u32>>,
    overlay_query: Query<&bevy::ui::BackgroundColor, With<FadeOverlay>>,
    mut banner_query: Query<(&mut Text, &mut Visibility), With<crate::day::DayBanner>>,
) {
    // First run records the current day; a later day advance
    // (clock.day greater than the recorded day) shows the banner.
    if last_banner_day.is_none() {
        *last_banner_day = Some(clock.day);
        return;
    }
    if clock.day > last_banner_day.unwrap() {
        *last_banner_day = Some(clock.day);
        for (mut text, mut visibility) in banner_query.iter_mut() {
            text.0 = format!("Day {}", clock.day);
            *visibility = Visibility::Visible;
        }
    }
    // Hide once the fade-in has completed.
    if let Ok(bg) = overlay_query.single()
        && bg.0.alpha() <= 0.0
    {
        for (_, mut visibility) in banner_query.iter_mut() {
            *visibility = Visibility::Hidden;
        }
    }
}

/// Sends patrons offscreen when the day closes. Runs only while
/// `Closing`; idempotent so it can run every frame.
pub fn day_close_patrons_system(
    mut commands: Commands,
    phase: Res<DayPhase>,
    window_query: Query<&Window>,
    mut patron_query: Query<(Entity, &mut Patron, &mut Movement, &Position)>,
    mut register_query: Query<(&mut RegisterQueue, &mut WaitingQueue)>,
    seated_query: Query<&Seated>,
    table_query: Query<(&crate::table::Table, &Position)>,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    mess_chance: Res<MessSpawnChance>,
    meal_choice_query: Query<&MealChoice>,
) {
    if *phase != DayPhase::Closing {
        return;
    }
    let half_width = window_query
        .iter()
        .next()
        .map(|w| w.width() / 2.0)
        .unwrap_or(640.0);

    for (entity, mut patron, mut movement, pos) in patron_query.iter_mut() {
        if patron.state == PatronState::Leaving {
            continue;
        }
        // Seated EatIn diners still leave the usual mess/carry split.
        let seated = seated_query.get(entity).ok().cloned();
        if let Some(seated) = seated {
            let is_eat_in = meal_choice_query
                .get(entity)
                .is_ok_and(|c| c.0 == MealChoiceKind::EatIn);
            if is_eat_in && rand::thread_rng().gen_bool(mess_chance.0 as f64) {
                if let Ok((_, table_pos)) = table_query.get(seated.table) {
                    commands.spawn((
                        crate::mess::Mess::default(),
                        Position {
                            x: table_pos.x,
                            y: table_pos.y,
                        },
                        crate::common::Dimensions {
                            width: 16.0,
                            height: 16.0,
                        },
                        Mesh2d(mesh_assets.add(Rectangle::new(16.0, 16.0))),
                        MeshMaterial2d(material_assets.add(Color::srgb(0.95, 0.8, 0.2))),
                        Transform::from_xyz(table_pos.x, table_pos.y, 1.0),
                    ));
                }
            }
        }
        patron.state = PatronState::Leaving;
        commands.entity(entity).remove::<QueuePosition>();
        commands.entity(entity).remove::<QueueVariance>();
        commands.entity(entity).remove::<FoodRequest>();
        commands.entity(entity).remove::<OrderTimer>();
        commands.entity(entity).remove::<DiningTimer>();
        commands.entity(entity).remove::<Seated>();
        movement.target = Some(Vec2::new(half_width + 100.0, pos.y));
    }

    // Clear queue membership so register systems don't resurrect them.
    for (mut order_queue, mut waiting_queue) in register_query.iter_mut() {
        order_queue.queue.clear();
        waiting_queue.queue.clear();
    }
}

/// Sends workers home when the day closes. Runs only while `Closing`;
/// idempotent so it can run every frame.
pub fn day_close_workers_system(
    mut commands: Commands,
    phase: Res<DayPhase>,
    mut worker_query: Query<(
        Entity,
        &mut Worker,
        &mut Movement,
        &Position,
        Option<&Delivery>,
        Option<&Serving>,
        Option<&Cleaning>,
        Option<&TakingOut>,
    )>,
) {
    if *phase != DayPhase::Closing {
        return;
    }
    for (entity, worker, mut movement, pos, delivery, serving, cleaning, taking_out) in
        worker_query.iter_mut()
    {
        if delivery.is_some() {
            commands.entity(entity).remove::<Delivery>();
        }
        if serving.is_some() {
            commands.entity(entity).remove::<Serving>();
        }
        if cleaning.is_some() {
            commands.entity(entity).remove::<Cleaning>();
        }
        if taking_out.is_some() {
            commands.entity(entity).remove::<TakingOut>();
        }
        // Only assign a home target while the worker is still
        // travelling there. Assigning every frame would undo the
        // arrival `worker_delivery_system` performs (target = None,
        // is_busy = false) and block the next-day transition.
        let at_home = Vec2::new(pos.x, pos.y).distance(worker.home) <= 1.0;
        if !at_home && movement.target != Some(worker.home) {
            movement.target = Some(worker.home);
        }
    }
}

/// Updates the HUD clock text only when the formatted string changes.
/// Adds "Payday in N days" when the next payday is within 2 days.
pub fn day_clock_ui_system(
    clock: Res<DayClock>,
    ledger: Option<Res<crate::wages::WageLedger>>,
    rent_ledger: Option<Res<crate::rent::RentLedger>>,
    mut query: Query<&mut Text, With<DayClockText>>,
) {
    let mut expected = format_clock(clock.day, clock.elapsed);
    if let Some(ledger) = ledger
        && ledger.next_payday >= clock.day
        && ledger.next_payday - clock.day <= 2
    {
        expected = format!(
            "{} — Payday in {} day{}",
            expected,
            ledger.next_payday - clock.day,
            if ledger.next_payday - clock.day == 1 {
                ""
            } else {
                "s"
            }
        );
    }
    if let Some(rent_ledger) = rent_ledger && rent_ledger.next_rent_due >= clock.day {
        expected = format!(
            "{} — Rent due in {} day{}",
            expected,
            rent_ledger.next_rent_due - clock.day,
            if rent_ledger.next_rent_due - clock.day == 1 {
                ""
            } else {
                "s"
            }
        );
    }
    for mut text in query.iter_mut() {
        if text.0 != expected {
            text.0 = expected.clone();
        }
    }
}
