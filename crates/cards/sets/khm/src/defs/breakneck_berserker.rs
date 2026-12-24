use crate::ids::BREAKNECK_BERSERKER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Breakneck Berserker: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREAKNECK_BERSERKER,
        "Breakneck Berserker",
        "{2}{R}",
        &["Dwarf", "Berserker"],
        3,
        2,
    )
    .with_keywords(&[Haste])
}
