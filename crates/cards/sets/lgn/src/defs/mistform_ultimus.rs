use crate::ids::MISTFORM_ULTIMUS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mistform Ultimus: Mistform Ultimus is every creature type (even if this card isn't on the battlefield).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORM_ULTIMUS,
        "Mistform Ultimus",
        "{3}{U}",
        &["Illusion"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Changeling])
}
