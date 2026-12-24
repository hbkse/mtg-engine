use crate::ids::ADAPTIVE_SNAPJAW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Adaptive Snapjaw: Evolve
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADAPTIVE_SNAPJAW,
        "Adaptive Snapjaw",
        "{4}{G}",
        &["Lizard", "Beast"],
        6,
        2,
    )
    .with_ability(Ability::evolve())
}
