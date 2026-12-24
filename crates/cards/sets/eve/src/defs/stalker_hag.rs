use crate::ids::STALKER_HAG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Stalker Hag: Swampwalk, forestwalk (This creature can't be blocked as long as defending player controls a Swamp or a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALKER_HAG,
        "Stalker Hag",
        "{B/G}{B/G}{B/G}",
        &["Hag"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Swampwalk, Keyword::Forestwalk])
}
