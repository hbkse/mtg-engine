use crate::ids::BOG_RAIDERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bog Raiders: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOG_RAIDERS, "Bog Raiders", "{2}{B}", &["Zombie"], 2, 2)
        .with_keywords(&[Keyword::Swampwalk])
}
