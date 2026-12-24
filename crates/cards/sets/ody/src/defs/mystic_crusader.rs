use crate::helpers::*;
use crate::ids::MYSTIC_CRUSADER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Mystic Crusader: Protection from black and from red
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTIC_CRUSADER,
        "Mystic Crusader",
        "{1}{W}{W}",
        &["Human", "Nomad", "Mystic"],
        2,
        1,
    )
    .with_ability(protection_from(Color::Black))
    .with_ability(protection_from(Color::Red))
    .with_ability(threshold_pump(1, 1))
    .with_ability(threshold_keyword(Keyword::Flying))
}
