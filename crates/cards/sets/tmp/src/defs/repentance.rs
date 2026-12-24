use crate::ids::REPENTANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Repentance: Target creature deals damage to itself equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REPENTANCE, "Repentance", "{2}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Target(0),
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
