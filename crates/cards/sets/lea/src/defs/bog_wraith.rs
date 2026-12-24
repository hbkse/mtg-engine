use crate::ids::BOG_WRAITH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bog Wraith: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOG_WRAITH, "Bog Wraith", "{3}{B}", &["Wraith"], 3, 3)
        .with_keywords(&[Keyword::Swampwalk])
}
