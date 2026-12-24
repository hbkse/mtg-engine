use crate::ids::WIND_DRAKE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Wind Drake: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(WIND_DRAKE, "Wind Drake", "{2}{U}", &["Drake"], 2, 2)
        .with_keywords(&[Flying])
}
