use crate::helpers::*;
use crate::ids::FRENETIC_RAPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Frenetic Raptor: Beasts can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENETIC_RAPTOR,
        "Frenetic Raptor",
        "{5}{R}",
        &["Dinosaur", "Beast"],
        6,
        6,
    )
    .with_ability(restricted(of_type("Beast"), Restriction::CantBlock))
}
