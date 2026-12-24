use crate::ids::DUSKDALE_WURM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Duskdale Wurm: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUSKDALE_WURM, "Duskdale Wurm", "{5}{G}{G}", &["Wurm"], 7, 7)
        .with_keywords(&[Keyword::Trample])
}
