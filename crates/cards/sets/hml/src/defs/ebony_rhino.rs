use crate::ids::EBONY_RHINO;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Ebony Rhino: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(EBONY_RHINO, "Ebony Rhino", "{7}", &["Rhino"], 4, 5)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
}
