use crate::ids::FLYING_MEN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Flying Men: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLYING_MEN, "Flying Men", "{U}", &["Human"], 1, 1)
        .with_keywords(&[Keyword::Flying])
}
