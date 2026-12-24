use crate::ids::MERFOLK_RAIDERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Merfolk Raiders: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_RAIDERS,
        "Merfolk Raiders",
        "{1}{U}",
        &["Merfolk", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Islandwalk, Keyword::Phasing])
}
