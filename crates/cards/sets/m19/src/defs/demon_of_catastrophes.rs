use crate::helpers::*;
use crate::ids::DEMON_OF_CATASTROPHES;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Demon of Catastrophes: As an additional cost to cast this spell, sacrifice a creature.
// Flying, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMON_OF_CATASTROPHES,
        "Demon of Catastrophes",
        "{2}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
        creatures_you_control(),
    )))
    .with_keywords(&[Flying, Trample])
}
