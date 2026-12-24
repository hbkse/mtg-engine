use crate::ids::MANTIS_RIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mantis Rider: Flying, vigilance, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANTIS_RIDER,
        "Mantis Rider",
        "{U}{R}{W}",
        &["Human", "Monk"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Haste])
}
