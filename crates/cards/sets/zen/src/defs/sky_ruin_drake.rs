use crate::ids::SKY_RUIN_DRAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Sky Ruin Drake: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKY_RUIN_DRAKE, "Sky Ruin Drake", "{4}{U}", &["Drake"], 2, 5)
        .with_keywords(&[Keyword::Flying])
}
