use crate::ids::STRIPED_RIVERWINDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Striped Riverwinder: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Cycling {U} ({U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRIPED_RIVERWINDER,
        "Striped Riverwinder",
        "{6}{U}",
        &["Serpent"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(Ability::cycling("{U}"))
}
