use crate::helpers::*;
use crate::ids::ROUGHSHOD_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Roughshod Mentor: Green creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROUGHSHOD_MENTOR,
        "Roughshod Mentor",
        "{5}{G}",
        &["Giant", "Warrior"],
        5,
        4,
    )
    .with_ability(Ability::grant(
        creatures_you_control().color(Color::Green),
        Keyword::Trample,
    ))
}
