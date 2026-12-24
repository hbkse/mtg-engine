use crate::ids::SWELTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Swelter: Swelter deals 2 damage to each of two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWELTER, "Swelter", "{3}{R}").spell(
        vec![TargetSpec::creature().exactly(Amount::Fixed(2))],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Fixed(2),
        },
    )
}
