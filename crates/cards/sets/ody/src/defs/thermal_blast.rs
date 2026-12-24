use crate::helpers::*;
use crate::ids::THERMAL_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thermal Blast: Thermal Blast deals 3 damage to target creature.
// Threshold — Thermal Blast deals 5 damage instead if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THERMAL_BLAST, "Thermal Blast", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::IfElse {
                condition: Box::new(threshold()),
                then: Box::new(Amount::Fixed(5)),
                otherwise: Box::new(Amount::Fixed(3)),
            },
        },
    )
}
