use crate::ids::DAKMOR_BAT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Dakmor Bat: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAKMOR_BAT, "Dakmor Bat", "{1}{B}", &["Bat"], 1, 1)
        .with_keywords(&[Keyword::Flying])
}
