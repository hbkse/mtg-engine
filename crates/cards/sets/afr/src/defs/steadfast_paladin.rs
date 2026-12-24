use crate::ids::STEADFAST_PALADIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Steadfast Paladin: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEADFAST_PALADIN,
        "Steadfast Paladin",
        "{1}{W}",
        &["Dwarf", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
}
