use crate::ids::TOLARIAN_DRAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Tolarian Drake: Flying
// Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOLARIAN_DRAKE, "Tolarian Drake", "{2}{U}", &["Drake"], 2, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Phasing])
}
