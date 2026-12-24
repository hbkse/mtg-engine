use crate::ids::SAVAGE_TWISTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Savage Twister: Savage Twister deals X damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAVAGE_TWISTER, "Savage Twister", "{X}{R}{G}").spell(
        vec![],
        // Rule 120.4a: all of it at the same time.
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::X,
        },
    )
}
