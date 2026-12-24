use crate::ids::NIMBLE_BIRDSTICKER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Nimble Birdsticker: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMBLE_BIRDSTICKER,
        "Nimble Birdsticker",
        "{2}{R}",
        &["Goblin"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach])
}
