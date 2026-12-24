use crate::ids::HIGHSPIRE_MANTIS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Highspire Mantis: Flying, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGHSPIRE_MANTIS,
        "Highspire Mantis",
        "{2}{R}{W}",
        &["Insect"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
}
