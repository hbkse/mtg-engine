use crate::ids::ALPHA_TYRRANAX;
use mtg_engine_core::card::CardDefinition;

// Alpha Tyrranax:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALPHA_TYRRANAX,
        "Alpha Tyrranax",
        "{4}{G}{G}",
        &["Dinosaur", "Beast"],
        6,
        5,
    )
}
