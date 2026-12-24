use crate::ids::PRIMOC_ESCAPEE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Primoc Escapee: Flying
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMOC_ESCAPEE,
        "Primoc Escapee",
        "{6}{U}",
        &["Bird", "Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cycling("{2}"))
}
