use crate::ids::MOANING_WALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Moaning Wall: Defender
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOANING_WALL,
        "Moaning Wall",
        "{2}{B}",
        &["Zombie", "Wall"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::cycling("{2}"))
}
