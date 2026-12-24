use crate::helpers::*;
use crate::ids::BOLDWYR_AGGRESSOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Boldwyr Aggressor: Double strike
// Other Giants you control have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOLDWYR_AGGRESSOR,
        "Boldwyr Aggressor",
        "{3}{R}{R}",
        &["Giant", "Warrior"],
        2,
        5,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::grant(
        creatures_you_control().subtype("Giant").other(),
        Keyword::DoubleStrike,
    ))
}
