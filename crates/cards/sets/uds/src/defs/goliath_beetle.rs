use crate::ids::GOLIATH_BEETLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Goliath Beetle: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLIATH_BEETLE,
        "Goliath Beetle",
        "{2}{G}",
        &["Insect"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Trample])
}
