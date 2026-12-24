use crate::ids::BETRAYAL_AT_THE_VAULT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Betrayal at the Vault: Target creature you control deals damage equal to its power to each of two other target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BETRAYAL_AT_THE_VAULT, "Betrayal at the Vault", "{4}{G}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        // Rule 120.4d: one instruction, so both creatures are dealt damage
        // at the same time.
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Several(vec![DamageTo::Target(1), DamageTo::Target(2)]),
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
