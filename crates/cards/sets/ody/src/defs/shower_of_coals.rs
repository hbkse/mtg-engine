use crate::helpers::*;
use crate::ids::SHOWER_OF_COALS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shower of Coals: Shower of Coals deals 2 damage to each of up to three targets.
// Threshold — Shower of Coals deals 4 damage to each of those permanents and/or players instead if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHOWER_OF_COALS, "Shower of Coals", "{3}{R}{R}").spell(
        vec![TargetSpec::any_target().up_to(Amount::Fixed(3))],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::IfElse {
                condition: Box::new(threshold()),
                then: Box::new(Amount::Fixed(4)),
                otherwise: Box::new(Amount::Fixed(2)),
            },
        },
    )
}
