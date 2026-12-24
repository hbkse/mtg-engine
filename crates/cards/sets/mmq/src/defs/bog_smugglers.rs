use crate::ids::BOG_SMUGGLERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bog Smugglers: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOG_SMUGGLERS,
        "Bog Smugglers",
        "{1}{B}{B}",
        &["Human", "Mercenary"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Swampwalk])
}
