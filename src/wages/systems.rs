use crate::common::EntityName;
use crate::common::name_pool::NamePool;
use crate::game_state::Money;
use crate::trash_can::TakingOut;
use crate::wages::{Paid, WageLedger};
use crate::worker::{Cleaning, Delivery, Serving, Worker};
use bevy::prelude::*;

/// Runs the payday on a day advance: pay workers in entity order while
/// funds allow a full wage; the first unaffordable worker (and every
/// worker after them) quits and is despawned. Always advances
/// `next_payday` so a payday never fires twice for the same day.
pub fn run_payday(
    commands: &mut Commands,
    money: &mut Money,
    ledger: &mut WageLedger,
    worker_entities: Vec<Entity>,
) {
    let mut shortfall = false;
    for entity in worker_entities {
        if !shortfall && money.0 >= ledger.wage {
            money.0 -= ledger.wage;
            commands.entity(entity).insert(Paid);
        } else {
            shortfall = true;
            commands.entity(entity).remove::<Delivery>();
            commands.entity(entity).remove::<Serving>();
            commands.entity(entity).remove::<Cleaning>();
            commands.entity(entity).remove::<TakingOut>();
            commands.entity(entity).remove::<Paid>();
            // Mark `Despawning` so `name_cleanup_system` returns the
            // worker's name to the pool, then despawn immediately.
            commands.entity(entity).insert(crate::common::Despawning);
            commands.entity(entity).despawn();
        }
    }
    ledger.next_payday += crate::wages::PAY_PERIOD_DAYS;
}
