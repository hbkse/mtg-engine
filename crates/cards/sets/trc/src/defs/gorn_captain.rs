use crate::ids::GORN_CAPTAIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Gorn Captain: Trample (This creature can deal excess combat damage to the player it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORN_CAPTAIN,
        "Gorn Captain",
        "{3}{G}",
        &["Gorn", "Soldier"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Trample])
}
