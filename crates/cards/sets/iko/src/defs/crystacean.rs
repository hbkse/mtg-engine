use crate::ids::CRYSTACEAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Crystacean: Flash
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYSTACEAN, "Crystacean", "{3}{U}", &["Crab"], 1, 6)
        .with_keywords(&[Keyword::Flash])
}
