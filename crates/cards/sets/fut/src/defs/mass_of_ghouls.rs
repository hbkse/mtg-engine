use crate::ids::MASS_OF_GHOULS;
use mtg_engine_core::card::CardDefinition;

// Mass of Ghouls: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASS_OF_GHOULS,
        "Mass of Ghouls",
        "{3}{B}{B}",
        &["Zombie", "Warrior"],
        5,
        3,
    )
}
