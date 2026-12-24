use crate::ids::SANDSTORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sandstorm: Sandstorm deals 1 damage to each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SANDSTORM, "Sandstorm", "{G}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().attacking()),
            amount: Amount::Fixed(1),
        },
    )
}
