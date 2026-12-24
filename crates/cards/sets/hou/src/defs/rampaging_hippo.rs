use crate::ids::RAMPAGING_HIPPO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Rampaging Hippo: Trample
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_HIPPO,
        "Rampaging Hippo",
        "{4}{G}{G}",
        &["Hippo"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::cycling("{2}"))
}
