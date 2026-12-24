use crate::helpers::*;
use crate::ids::MYSTIC_FAMILIAR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Mystic Familiar: Flying
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has protection from black.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTIC_FAMILIAR,
        "Mystic Familiar",
        "{1}{W}",
        &["Bird"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(threshold_pump(1, 1))
    .with_ability(threshold_has(protection_from(Color::Black)))
}
