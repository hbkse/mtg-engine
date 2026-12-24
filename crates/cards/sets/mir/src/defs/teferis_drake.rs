use crate::ids::TEFERIS_DRAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Teferi's Drake: Flying
// Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEFERIS_DRAKE, "Teferi's Drake", "{2}{U}", &["Drake"], 3, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Phasing])
}
