use crate::ids::DESERT_SANDSTORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Desert Sandstorm: Desert Sandstorm deals 1 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESERT_SANDSTORM, "Desert Sandstorm", "{2}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Fixed(1),
        },
    )
}
