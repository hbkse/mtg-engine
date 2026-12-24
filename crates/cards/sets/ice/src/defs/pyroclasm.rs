use crate::ids::PYROCLASM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Pyroclasm: Pyroclasm deals 2 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PYROCLASM, "Pyroclasm", "{1}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Fixed(2),
        },
    )
}
