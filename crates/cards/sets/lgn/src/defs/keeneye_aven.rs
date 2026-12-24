use crate::ids::KEENEYE_AVEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Keeneye Aven: Flying
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEENEYE_AVEN,
        "Keeneye Aven",
        "{3}{U}",
        &["Bird", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cycling("{2}"))
}
