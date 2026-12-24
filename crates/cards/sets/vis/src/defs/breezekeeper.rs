use crate::ids::BREEZEKEEPER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Breezekeeper: Flying
// Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BREEZEKEEPER, "Breezekeeper", "{3}{U}", &["Djinn"], 4, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Phasing])
}
