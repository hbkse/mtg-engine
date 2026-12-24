use crate::ids::INNER_STRUGGLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Inner Struggle: Target creature deals damage to itself equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INNER_STRUGGLE, "Inner Struggle", "{3}{R}").spell(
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
