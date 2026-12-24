use crate::ids::ROTTING_LEGION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Rotting Legion: This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTTING_LEGION,
        "Rotting Legion",
        "{4}{B}",
        &["Zombie"],
        4,
        5,
    )
    .with_ability(Ability::enters_tapped())
}
