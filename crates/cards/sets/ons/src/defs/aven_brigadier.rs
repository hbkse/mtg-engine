use crate::helpers::*;
use crate::ids::AVEN_BRIGADIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Aven Brigadier: Flying
// Other Bird creatures get +1/+1.
// Other Soldier creatures get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_BRIGADIER,
        "Aven Brigadier",
        "{3}{W}{W}{W}",
        &["Bird", "Soldier"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(creatures_of_type("Bird").other(), 1, 1))
    .with_ability(Ability::anthem(creatures_of_type("Soldier").other(), 1, 1))
}
