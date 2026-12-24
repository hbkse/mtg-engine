use crate::ids::DRAKEWING_KRASIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Drakewing Krasis: Flying, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAKEWING_KRASIS,
        "Drakewing Krasis",
        "{1}{G}{U}",
        &["Lizard", "Drake"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
}
