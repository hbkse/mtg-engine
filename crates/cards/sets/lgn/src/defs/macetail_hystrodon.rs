use crate::ids::MACETAIL_HYSTRODON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Macetail Hystrodon: First strike, haste
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MACETAIL_HYSTRODON,
        "Macetail Hystrodon",
        "{6}{R}",
        &["Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
    .with_ability(Ability::cycling("{3}"))
}
