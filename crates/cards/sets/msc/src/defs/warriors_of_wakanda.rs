use crate::ids::WARRIORS_OF_WAKANDA;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Warriors of Wakanda: Trample (This creature can deal excess combat damage to the player it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARRIORS_OF_WAKANDA,
        "Warriors of Wakanda",
        "{3}{G}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
}
