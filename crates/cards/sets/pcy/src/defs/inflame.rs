use crate::ids::INFLAME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Inflame: Inflame deals 2 damage to each creature dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INFLAME, "Inflame", "{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(
                ObjectFilter::creature()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            ),
            amount: Amount::Fixed(2),
        },
    )
}
