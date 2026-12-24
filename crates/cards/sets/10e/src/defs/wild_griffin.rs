use crate::ids::WILD_GRIFFIN;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Wild Griffin: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILD_GRIFFIN, "Wild Griffin", "{2}{W}", &["Griffin"], 2, 2)
        .with_keywords(&[Flying])
}
