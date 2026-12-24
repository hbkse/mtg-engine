use crate::ids::GRANITIC_TITAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Granitic Titan: Menace
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRANITIC_TITAN,
        "Granitic Titan",
        "{4}{R}{R}",
        &["Elemental"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::cycling("{2}"))
}
