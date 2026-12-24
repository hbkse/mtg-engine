use crate::ids::DESERT_DRAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Desert Drake: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(DESERT_DRAKE, "Desert Drake", "{3}{R}", &["Drake"], 2, 2)
        .with_keywords(&[Keyword::Flying])
}
