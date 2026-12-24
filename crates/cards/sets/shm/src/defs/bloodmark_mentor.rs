use crate::helpers::*;
use crate::ids::BLOODMARK_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Bloodmark Mentor: Red creatures you control have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODMARK_MENTOR,
        "Bloodmark Mentor",
        "{1}{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::grant(
        creatures_you_control().color(Color::Red),
        Keyword::FirstStrike,
    ))
}
