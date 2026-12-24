use crate::ids::ANACONDA;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Anaconda: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANACONDA, "Anaconda", "{3}{G}", &["Snake"], 3, 3)
        .with_keywords(&[Keyword::Swampwalk])
}
