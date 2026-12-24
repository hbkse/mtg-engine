use crate::helpers::*;
use crate::ids::FALLEN_CLERIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Fallen Cleric: Protection from Clerics
// Morph {4}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALLEN_CLERIC,
        "Fallen Cleric",
        "{4}{B}",
        &["Zombie", "Cleric"],
        4,
        2,
    )
    .with_ability(Ability::ProtectionFrom(any_of_type("Cleric")))
    .with_ability(Ability::morph("{4}{B}"))
}
