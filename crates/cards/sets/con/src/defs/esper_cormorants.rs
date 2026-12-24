use crate::ids::ESPER_CORMORANTS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Esper Cormorants: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESPER_CORMORANTS,
        "Esper Cormorants",
        "{2}{W}{U}",
        &["Bird"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
}
