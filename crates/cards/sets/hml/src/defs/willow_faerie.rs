use crate::ids::WILLOW_FAERIE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Willow Faerie: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILLOW_FAERIE, "Willow Faerie", "{1}{G}", &["Faerie"], 1, 2)
        .with_keywords(&[Keyword::Flying])
}
