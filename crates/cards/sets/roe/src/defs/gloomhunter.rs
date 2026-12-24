use crate::ids::GLOOMHUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Gloomhunter: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLOOMHUNTER, "Gloomhunter", "{2}{B}", &["Bat"], 2, 1)
        .with_keywords(&[Keyword::Flying])
}
