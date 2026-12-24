use crate::ids::CHAPEL_GEIST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Chapel Geist: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAPEL_GEIST, "Chapel Geist", "{1}{W}{W}", &["Spirit"], 2, 3)
        .with_keywords(&[Keyword::Flying])
}
