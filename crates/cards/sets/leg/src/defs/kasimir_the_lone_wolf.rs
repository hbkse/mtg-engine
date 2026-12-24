use crate::ids::KASIMIR_THE_LONE_WOLF;
use mtg_engine_core::card::CardDefinition;

// Kasimir the Lone Wolf
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KASIMIR_THE_LONE_WOLF,
        "Kasimir the Lone Wolf",
        "{4}{W}{U}",
        &["Human", "Warrior"],
        5,
        3,
    )
    .legendary()
}
