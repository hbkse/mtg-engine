use crate::ids::WAVE_OF_RECKONING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Wave of Reckoning: Each creature deals damage to itself equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAVE_OF_RECKONING, "Wave of Reckoning", "{4}{W}").spell(
        vec![],
        // Rules 120.1 / 120.4a: all at once, each to itself.
        Effect::DealDamage {
            from: Objects::Matching(ObjectFilter::creature()),
            to: DamageTo::Itself,
            amount: Amount::Quantity {
                of: Objects::DamageSource,
                what: Quantity::Power,
            },
        },
    )
}
