use crate::ids::GIGANTOSAURUS;
use mtg_engine_core::card::CardDefinition;

// Gigantosaurus: vanilla 10/10.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIGANTOSAURUS,
        "Gigantosaurus",
        "{G}{G}{G}{G}{G}",
        &["Dinosaur"],
        10,
        10,
    )
}
