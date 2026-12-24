use crate::ids::SPIKED_BALOTH;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;

// Spiked Baloth: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIKED_BALOTH, "Spiked Baloth", "{3}{G}", &["Beast"], 4, 2)
        .with_keywords(&[Trample])
}
