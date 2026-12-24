use crate::helpers::*;
use crate::ids::BROODWARDEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Broodwarden: Eldrazi Spawn creatures you control get +2/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROODWARDEN,
        "Broodwarden",
        "{3}{G}{G}",
        &["Eldrazi", "Drone"],
        4,
        4,
    )
    .with_ability(Ability::anthem(
        creatures_you_control()
            .subtype("Eldrazi")
            .with(Predicate::Subtype(vec!["Spawn".to_string()])),
        2,
        1,
    ))
}
