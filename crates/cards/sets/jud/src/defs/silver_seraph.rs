use crate::helpers::*;
use crate::ids::SILVER_SERAPH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Silver Seraph: Flying
// Threshold — Other creatures you control get +2/+2 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVER_SERAPH,
        "Silver Seraph",
        "{5}{W}{W}{W}",
        &["Angel"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().other(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
