use crate::ids::YAVIMAYA_WURM;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;

// Yavimaya Wurm: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(YAVIMAYA_WURM, "Yavimaya Wurm", "{4}{G}{G}", &["Wurm"], 6, 4)
        .with_keywords(&[Trample])
}
