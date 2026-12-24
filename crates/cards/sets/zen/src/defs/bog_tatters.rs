use crate::ids::BOG_TATTERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bog Tatters: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOG_TATTERS, "Bog Tatters", "{4}{B}", &["Wraith"], 4, 2)
        .with_keywords(&[Keyword::Swampwalk])
}
