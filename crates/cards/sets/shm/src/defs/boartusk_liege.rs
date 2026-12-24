use crate::helpers::*;
use crate::ids::BOARTUSK_LIEGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Boartusk Liege: Trample
// Other red creatures you control get +1/+1.
// Other green creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOARTUSK_LIEGE,
        "Boartusk Liege",
        "{1}{R/G}{R/G}{R/G}",
        &["Goblin", "Knight"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::Red).other(),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::Green).other(),
        1,
        1,
    ))
}
