use crate::helpers::*;
use crate::ids::STROMKIRK_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Stromkirk Captain: First strike
// Other Vampire creatures you control get +1/+1 and have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STROMKIRK_CAPTAIN,
        "Stromkirk Captain",
        "{1}{B}{R}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::anthem(
        creatures_you_control().other().subtype("Vampire"),
        1,
        1,
    ))
    .with_ability(Ability::grant(
        creatures_you_control().other().subtype("Vampire"),
        Keyword::FirstStrike,
    ))
}
