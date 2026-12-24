use crate::ids::IRON_TUSK_ELEPHANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Iron Tusk Elephant: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_TUSK_ELEPHANT,
        "Iron Tusk Elephant",
        "{4}{W}",
        &["Elephant"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
}
