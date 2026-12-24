use crate::ids::KELINORE_BAT;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Kelinore Bat: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(KELINORE_BAT, "Kelinore Bat", "{2}{B}", &["Bat"], 2, 1)
        .with_keywords(&[Flying])
}
