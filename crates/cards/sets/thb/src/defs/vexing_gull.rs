use crate::ids::VEXING_GULL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Vexing Gull: Flash
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEXING_GULL, "Vexing Gull", "{2}{U}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
}
