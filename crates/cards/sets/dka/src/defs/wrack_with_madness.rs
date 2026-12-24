use crate::ids::WRACK_WITH_MADNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Wrack with Madness: Target creature deals damage to itself equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WRACK_WITH_MADNESS, "Wrack with Madness", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Itself,
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
