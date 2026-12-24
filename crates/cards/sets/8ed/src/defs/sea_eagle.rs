use crate::ids::SEA_EAGLE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Sea Eagle: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEA_EAGLE, "Sea Eagle", "{1}{U}", &["Bird"], 1, 1)
        .with_keywords(&[Flying])
}
