use crate::helpers::*;
use crate::ids::SUDDEN_IMPACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sudden Impact: Sudden Impact deals damage to target player equal to the number of cards in that player's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_IMPACT, "Sudden Impact", "{3}{R}").spell(
        vec![TargetSpec::player()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(ObjectFilter::card_in_hand().controlled_by_target(0)),
        },
    )
}
