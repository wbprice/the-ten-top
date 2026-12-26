use crate::common::{Despawning, Movement, Position};
use crate::day::{
    DAY_LENGTH, DayClock, DayPhase, FADE_DURATION, FadeOverlay, INTERMISSION_DURATION,
    format_clock, format_time, intermission_banner_text,
};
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
use bevy::ui::{AlignItems, Display, FlexDirection, JustifyContent, Node, UiRect, Val};
use rand::Rng;

/// Marker for the HUD clock text entity.
#[derive(Component)]
pub struct DayClockText;

/// Resets the day clock on `LevelOne` entry, starting on the black
/// screen: the day opens after the intermission hold (see
/// `day_banner_system`).
pub fn init_day_clock(mut commands: Commands) {
    commands.insert_resource(DayClock::default());
    commands.insert_resource(DayPhase::Intermission);
    commands.insert_resource(IntermissionTimer(Timer::from_seconds(
        INTERMISSION_DURATION,
        TimerMode::Once,
    )));
}

/// Spawns the HUD clock text, the full-screen fade overlay, and the
/// intermission banner on `LevelOne` entry.
pub fn setup_day_clock(mut commands: Commands) {
    commands
        .spawn((Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::FlexStart,
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            margin: UiRect::all(Val::Px(16.0)),
            ..Default::default()
        },))
        .with_children(|parent| {
            parent.spawn((
                DayClockText,
                Text::new(format_clock(1, 0.0)),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));
        });
    // Full-screen black fade overlay, above all other UI. Starts
    // fully black (alpha 1.0) so the first day opens behind the
    // black screen; `fade_overlay_system` drives it from 1.0
    // (Intermission) to 0.0 (Open) and back to 1.0 (Closing).
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..Default::default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 1.0)),
        ZIndex(999),
        FadeOverlay,
    ));
    // Intermission banner: centered vertically and horizontally
    // on the black screen at the start of each day (with the rent
    // countdown), above the overlay (z 1000 > 999) so the text is
    // visible on the black screen, and hidden once the fade-in
    // completes. The text is a child of the flex container so
    // `AlignItems`/`JustifyContent` actually center it.
    let banner_id = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                ..Default::default()
            },
            ZIndex(1000),
            // Visible at spawn: the screen starts black and the text
            // appears at the same time as the black.
            Visibility::Visible,
            crate::day::DayBanner,
        ))
        .id();
    commands.entity(banner_id).with_children(|parent| {
        parent.spawn((
            Text::new("Day 1"),
            TextFont {
                font_size: FontSize::Px(48.0),
                ..Default::default()
            },
            TextColor(Color::WHITE),
        ));
    });
}

/// Advances the day while `Open`; when the day runs out, freezes the clock
/// and switches to `Closing`. When `Closing` and everyone has gone home,
/// resets the scene behind the black screen and enters `Intermission`
/// for `INTERMISSION_DURATION` seconds, then opens the next day.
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
                // Hold on the black screen: `reset_scene_system`
                // runs on the next frame (day advanced), the
                // overlay stays at 1.0, and the banner shows
                // "Day N" behind it. `Intermission` is timed by
                // the `IntermissionTimer` resource below.
                *phase = DayPhase::Intermission;
                commands.insert_resource(IntermissionTimer(Timer::from_seconds(
                    INTERMISSION_DURATION,
                    TimerMode::Once,
                )));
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
        DayPhase::Intermission => {
            // The black-screen hold is timed by
            // `intermission_system` (a separate system so this
            // signature stays under Bevy's param limit).
        }
    }
}

/// Counts down the black-screen hold between days. Inserted when
/// the day advances to `Intermission` (and at startup for Day 1).
#[derive(Resource, Reflect, Clone, Debug)]
pub struct IntermissionTimer(pub Timer);

/// Holds the black screen for `INTERMISSION_DURATION` seconds,
/// then opens the day. Runs only while `Intermission`. A missing
/// timer (e.g. Intermission set by a test without the resource)
/// is re-inserted and the hold restarts.
pub fn intermission_system(
    mut commands: Commands,
    time: Res<Time>,
    mut phase: ResMut<DayPhase>,
    mut timer: Option<ResMut<IntermissionTimer>>,
) {
    if *phase != DayPhase::Intermission {
        return;
    }
    match timer.as_mut() {
        Some(timer) => {
            timer.0.tick(time.delta());
            if timer.0.is_finished() {
                *phase = DayPhase::Open;
            }
        }
        None => {
            commands.insert_resource(IntermissionTimer(Timer::from_seconds(
                INTERMISSION_DURATION,
                TimerMode::Once,
            )));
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
/// rises toward 1.0 over `FADE_DURATION`; while `Intermission`, alpha
/// holds at 1.0 for the black-screen gap; while `Open`, alpha falls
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
                if (1.0 - n).abs() < 1e-6 || n >= 1.0 {
                    1.0
                } else {
                    n
                }
            }
            DayPhase::Intermission => 1.0,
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

/// Shows the intermission banner ("Day N" plus the rent countdown)
/// as soon as the screen starts going black (`Closing`, so the
/// text appears at the same time as the fade) and through the
/// black-screen hold (`Intermission`). The banner sits above the
/// overlay (z 1000 > 999), centered on the black screen, and fades
/// out at the same time as the black screen: its text color is
/// driven from the overlay's alpha, so it is fully opaque on
/// black and invisible once the fade-in completes. Runs after
/// `fade_overlay_system` so the alpha read reflects the current
/// frame. The text is rebuilt every frame while the banner is
/// up, so a rent payment (which moves `next_rent_due`) shows the
/// new countdown without waiting for another day advance.
pub fn day_banner_system(
    clock: Res<DayClock>,
    phase: Res<DayPhase>,
    rent_ledger: Option<Res<crate::rent::RentLedger>>,
    overlay_query: Query<&bevy::ui::BackgroundColor, With<FadeOverlay>>,
    mut banner_query: Query<(&Children, &mut Visibility), With<crate::day::DayBanner>>,
    mut text_query: Query<(&mut Text, &mut TextColor)>,
) {
    let next_rent_due = rent_ledger.map(|l| l.next_rent_due).unwrap_or(u32::MAX);
    let alpha = overlay_query.single().map(|bg| bg.0.alpha()).unwrap_or(1.0);
    if matches!(*phase, DayPhase::Closing | DayPhase::Intermission) {
        for (children, mut visibility) in banner_query.iter_mut() {
            // The text is a child of the centered flex container.
            for child in children.iter() {
                if let Ok((mut text, mut color)) = text_query.get_mut(child) {
                    text.0 = intermission_banner_text(clock.day, next_rent_due);
                    // Fade with the black screen: fully opaque
                    // while the overlay is black, transparent
                    // as the overlay lifts.
                    *color = TextColor(Color::srgba(1.0, 1.0, 1.0, alpha));
                }
            }
            *visibility = Visibility::Visible;
        }
        return;
    }
    // Fade out with the black screen once the day opens.
    for (children, mut visibility) in banner_query.iter_mut() {
        for child in children.iter() {
            if let Ok((_, mut color)) = text_query.get_mut(child) {
                *color = TextColor(Color::srgba(1.0, 1.0, 1.0, alpha));
            }
        }
        if alpha <= 0.0 {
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
/// Shows only the time of day (`format_clock`), not the day number
/// or days remaining — those belong on the intermission banner.
pub fn day_clock_ui_system(clock: Res<DayClock>, mut query: Query<&mut Text, With<DayClockText>>) {
    let expected = format_time(clock.elapsed);
    for mut text in query.iter_mut() {
        if text.0 != expected {
            text.0 = expected.clone();
        }
    }
}

/// Registers the day domain: clock, phase, intermission hold,
/// fade, and closing. The chain runs after the worker systems.
pub struct DayPlugin;

impl Plugin for DayPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<DayClock>()
            .register_type::<DayPhase>()
            .register_type::<IntermissionTimer>()
            .init_resource::<DayPhase>()
            .add_systems(
                OnEnter(crate::game_state::GameStates::LevelOne),
                (init_day_clock, setup_day_clock),
            )
            .add_systems(
                Update,
                (
                    day_clock_system.run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    intermission_system.run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    reset_scene_system.run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    day_close_patrons_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    day_close_workers_system
                        .run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    day_clock_ui_system.run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    fade_overlay_system.run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    day_banner_system.run_if(in_state(crate::game_state::GameStates::LevelOne)),
                )
                    .chain()
                    .after(crate::worker::systems::worker_movement_system),
            );
    }
}
