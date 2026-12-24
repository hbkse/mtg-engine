use crate::ids::HAVOC_DEVILS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Havoc Devils: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAVOC_DEVILS, "Havoc Devils", "{2}{R}{R}", &["Devil"], 4, 3)
        .with_keywords(&[Keyword::Trample])
}
