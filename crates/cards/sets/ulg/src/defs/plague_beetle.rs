use crate::ids::PLAGUE_BEETLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Plague Beetle: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLAGUE_BEETLE, "Plague Beetle", "{B}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Swampwalk])
}
