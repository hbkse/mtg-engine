use crate::ids::SIZZLING_BARRAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Sizzling Barrage: Sizzling Barrage deals 4 damage to target creature that blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIZZLING_BARRAGE, "Sizzling Barrage", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .events_this_turn(EventFilter::new(EventKind::Blocks), EventRole::Object),
        )],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(4),
        },
    )
}
