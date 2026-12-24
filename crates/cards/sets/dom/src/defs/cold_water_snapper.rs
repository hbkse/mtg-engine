use crate::ids::COLD_WATER_SNAPPER;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;

// Cold-Water Snapper: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLD_WATER_SNAPPER,
        "Cold-Water Snapper",
        "{5}{U}",
        &["Turtle"],
        4,
        5,
    )
    .with_keywords(&[Hexproof])
}
