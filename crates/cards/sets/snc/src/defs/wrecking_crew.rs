use crate::ids::WRECKING_CREW;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wrecking Crew: Reach (This creature can block creatures with flying.)
// Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRECKING_CREW,
        "Wrecking Crew",
        "{4}{R}",
        &["Human", "Warrior"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
}
