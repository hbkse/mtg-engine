use crate::ids::WARTHOG;
use mtg_engine_core::ability::Keyword::Swampwalk;
use mtg_engine_core::card::CardDefinition;

// Warthog: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARTHOG, "Warthog", "{1}{G}{G}", &["Boar"], 3, 2)
        .with_keywords(&[Swampwalk])
}
