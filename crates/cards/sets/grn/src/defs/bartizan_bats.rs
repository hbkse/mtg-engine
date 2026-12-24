use crate::ids::BARTIZAN_BATS;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Bartizan Bats: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARTIZAN_BATS, "Bartizan Bats", "{3}{B}", &["Bat"], 3, 1)
        .with_keywords(&[Flying])
}
