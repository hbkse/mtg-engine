use crate::helpers::*;
use crate::ids::SPOREBACK_WOLF;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Sporeback Wolf: During your turn, this creature gets +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPOREBACK_WOLF, "Sporeback Wolf", "{1}{G}", &["Wolf"], 2, 2)
        .with_ability(self_static(
            Condition::YourTurn,
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(2),
            },
        ))
}
