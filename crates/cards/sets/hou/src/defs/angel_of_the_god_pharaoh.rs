use crate::ids::ANGEL_OF_THE_GOD_PHARAOH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Angel of the God-Pharaoh: Flying
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_THE_GOD_PHARAOH,
        "Angel of the God-Pharaoh",
        "{4}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cycling("{2}"))
}
