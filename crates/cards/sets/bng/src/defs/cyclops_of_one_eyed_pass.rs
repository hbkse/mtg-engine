use crate::ids::CYCLOPS_OF_ONE_EYED_PASS;
use mtg_engine_core::card::CardDefinition;

// Cyclops of One-Eyed Pass:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYCLOPS_OF_ONE_EYED_PASS,
        "Cyclops of One-Eyed Pass",
        "{2}{R}{R}",
        &["Cyclops"],
        5,
        2,
    )
}
